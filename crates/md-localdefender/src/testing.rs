//! Test doubles shared with the acceptance suite: an in-memory mailbox
//! ([`FakeMailbox`]) with a "down" switch, helpers for temp data dirs and
//! short-cadence configs, and — for the R116 migration journey — a box
//! started in-process on ephemeral ports ([`start_box`],
//! [`start_awaiting_import_box`]) with HTTP helpers to export a bundle from
//! one box and import it into another ([`export_over_http`],
//! [`import_over_http`]). Compiled into the library so `md-acceptance` can
//! drive the box in-process (R29, R30, R84).

use crate::config::{Config, EgressDefault, SqliteSync};
use crate::mailbox::{BoxFuture, DropReceipt, MailboxClient, MailboxError, PickedMessage, ReauthRequest, RotateResponse, SetupResponse};
use crate::state::AppState;
use md_core::identity::Layer1Keys;
use md_core::pq::{KemPublicKey, VerifyingKey};
use md_core::reauth;
use md_core::{Envelope, MessageType, Sender};
use serde_json::Value;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// A temp directory under `$S/tmp/md-localdefender-tests` (never `/tmp`),
/// unique per call, removed when the guard drops (F5: no leftovers).
/// Derefs to [`Path`], so it goes wherever a `&Path` goes.
#[derive(Debug)]
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// The directory.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl std::ops::Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Create a fresh [`TempDir`].
pub fn temp_data_dir() -> TempDir {
    let base = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tmp/md-localdefender-tests"));
    let path = base.join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
    TempDir { path }
}

/// Write a fresh identity into `data_dir/identity.json` without an fsync
/// (`BoxIdentity::load_or_create` syncs the file, which costs seconds on
/// some hosts). Tests call this before `build_state`; the box then loads it.
pub fn seed_identity(data_dir: &std::path::Path) -> md_core::identity::BoxIdentity {
    let id = md_core::identity::BoxIdentity::generate().unwrap_or_else(|e| panic!("identity: {e}"));
    let path = data_dir.join("identity.json");
    let json = serde_json::to_vec_pretty(&id).unwrap_or_else(|e| panic!("identity json: {e}"));
    std::fs::write(&path, json).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
    id
}

/// A config with short cadences for tests: egress deny, anchor every 3
/// events or 2 s, telemetry every 1 s, retry every 200 ms, CIDRs
/// `127.0.0.0/8`, token `test-token`, SQLite `synchronous = OFF` (an fsync
/// costs seconds on some hosts; nothing in a test needs durability).
pub fn test_config(data_dir: &std::path::Path) -> Config {
    Config {
        proxy_bind: "127.0.0.1:0".into(),
        mgmt_bind: "127.0.0.1:0".into(),
        mgmt_token: "test-token".into(),
        mgmt_allowed_cidrs: Config::parse_cidrs("127.0.0.0/8").unwrap_or_default(),
        data_dir: data_dir.to_path_buf(),
        mailbox_url: "http://127.0.0.1:1".into(),
        setup_code: "test-setup-code".into(),
        inference_url: "http://127.0.0.1:1".into(),
        egress_default: EgressDefault::Deny,
        catalogue_path: None,
        lessons_path: None,
        anchor_every_events: 3,
        anchor_max_interval_secs: 2,
        local_anchor_path: None,
        telemetry_interval_secs: 1,
        token_rotate_secs: 3600,
        retry_interval_ms: 200,
        sqlite_synchronous: SqliteSync::Off,
        proxy_auth: None,
        await_import: false,
    }
}

/// [`test_config`] for a fresh LocalDefender that waits for a migration
/// bundle (R81, R116): no setup code, `MD_AWAIT_IMPORT=true`. The box boots
/// without an identity; `POST /v1/account/import` brings everything.
pub fn awaiting_import_config(data_dir: &std::path::Path) -> Config {
    Config { setup_code: String::new(), await_import: true, ..test_config(data_dir) }
}

/// A box running in-process: real `build_state`, background tasks, the
/// proxy and the management API on `127.0.0.1:0`. Tasks are aborted on
/// [`RunningBox::stop`] or drop.
pub struct RunningBox {
    /// The box state.
    pub state: AppState,
    /// The configuration it runs with.
    pub cfg: Config,
    /// The proxy listener.
    pub proxy_addr: SocketAddr,
    /// The management listener.
    pub mgmt_addr: SocketAddr,
    /// `http://127.0.0.1:<mgmt port>`.
    pub mgmt_base: String,
    tasks: Vec<JoinHandle<()>>,
}

impl RunningBox {
    /// Abort every task of the box.
    pub fn stop(&self) {
        for t in &self.tasks {
            t.abort();
        }
    }
}

impl Drop for RunningBox {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Start a box with `cfg` (`proxy_bind` / `mgmt_bind` are ignored: both
/// listeners bind `127.0.0.1:0`) and `client`, background tasks included.
pub async fn start_box(cfg: Config, client: Arc<dyn MailboxClient>) -> anyhow::Result<RunningBox> {
    let state = crate::build_state(cfg.clone(), client).await?;
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy_addr = proxy_listener.local_addr()?;
    let mgmt_listener = TcpListener::bind("127.0.0.1:0").await?;
    let mgmt_addr = mgmt_listener.local_addr()?;
    let mut tasks = crate::spawn_background(state.clone());
    let proxy_state = state.clone();
    tasks.push(tokio::spawn(async move {
        if let Err(e) = crate::run_proxy(proxy_state, proxy_listener).await {
            tracing::warn!(error = %e, "proxy ended with an error");
        }
    }));
    let mgmt_state = state.clone();
    tasks.push(tokio::spawn(async move {
        if let Err(e) = crate::mgmt::run_mgmt(mgmt_state, mgmt_listener).await {
            tracing::warn!(error = %e, "management API ended with an error");
        }
    }));
    Ok(RunningBox { state, cfg, proxy_addr, mgmt_addr, mgmt_base: format!("http://{mgmt_addr}"), tasks })
}

/// Start a fresh awaiting-import box in `data_dir` (R81, R116) against
/// `client` — the customer's new LocalDefender before its bundle arrives.
/// Pass the exporting box's `FakeMailbox` (or the real mailbox client) so
/// the imported session keeps working: same identity, same mailbox.
pub async fn start_awaiting_import_box(data_dir: &Path, client: Arc<dyn MailboxClient>) -> anyhow::Result<RunningBox> {
    start_box(awaiting_import_config(data_dir), client).await
}

fn http_client() -> anyhow::Result<reqwest::Client> {
    Ok(reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(60)).build()?)
}

async fn finish(resp: reqwest::Response) -> anyhow::Result<(u16, Value)> {
    let status = resp.status().as_u16();
    let text = resp.text().await?;
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::String(text))))
}

/// `POST /v1/account/export` on `mgmt_base` with the management token:
/// `(status, body)`; on 200 the body is `{ bundle_id, migration_key, bundle, size_bytes }`.
pub async fn export_over_http(mgmt_base: &str, mgmt_token: &str) -> anyhow::Result<(u16, Value)> {
    let resp = http_client()?.post(format!("{}/v1/account/export", mgmt_base.trim_end_matches('/'))).bearer_auth(mgmt_token).send().await?;
    finish(resp).await
}

/// `POST /v1/account/import` on `mgmt_base` with `{ migration_key, bundle }`.
pub async fn import_over_http(mgmt_base: &str, mgmt_token: &str, migration_key: &str, bundle: &Value) -> anyhow::Result<(u16, Value)> {
    let body = serde_json::json!({ "migration_key": migration_key, "bundle": bundle });
    let resp = http_client()?
        .post(format!("{}/v1/account/import", mgmt_base.trim_end_matches('/')))
        .bearer_auth(mgmt_token)
        .json(&body)
        .send()
        .await?;
    finish(resp).await
}

struct FakeInner {
    down: bool,
    mailbox_id: String,
    token: String,
    previous_token: Option<String>,
    /// The current token is refused (as an expired one would be) until a
    /// re-authentication issues a new one.
    expired: bool,
    box_sig_pubkey: Option<VerifyingKey>,
    setup_calls: u32,
    rotations: u32,
    reauths: u32,
    used_nonces: Vec<String>,
    dropped: Vec<Envelope>,
    receipts: HashMap<String, String>,
    inbox: Vec<(String, Envelope)>,
    acked: Vec<String>,
}

/// An in-memory I19 mailbox for one box. Records every dropped envelope,
/// can be switched "down" (every call fails as unreachable), hands out
/// tokens, can expire the current one on demand, verifies box signatures
/// and re-authentication claims like the real service.
pub struct FakeMailbox {
    layer1: Layer1Keys,
    inner: Mutex<FakeInner>,
}

impl Default for FakeMailbox {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeMailbox {
    /// A fresh fake with its own Layer-1 keypair.
    pub fn new() -> Self {
        let layer1 = Layer1Keys::generate().unwrap_or_else(|e| panic!("layer1 keys: {e}"));
        Self {
            layer1,
            inner: Mutex::new(FakeInner {
                down: false,
                mailbox_id: format!("mbx_{}", uuid::Uuid::new_v4()),
                token: format!("tok-{}", uuid::Uuid::new_v4()),
                previous_token: None,
                expired: false,
                box_sig_pubkey: None,
                setup_calls: 0,
                rotations: 0,
                reauths: 0,
                used_nonces: Vec::new(),
                dropped: Vec::new(),
                receipts: HashMap::new(),
                inbox: Vec::new(),
                acked: Vec::new(),
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Make every call fail as unreachable (`true`) or restore service.
    pub fn set_down(&self, down: bool) {
        self.lock().down = down;
    }

    /// Whether the fake is down.
    pub fn is_down(&self) -> bool {
        self.lock().down
    }

    /// Layer-1's keys (open payloads sealed to Layer-1; sign replies).
    pub fn layer1_keys(&self) -> &Layer1Keys {
        &self.layer1
    }

    /// The mailbox id this fake assigns at setup.
    pub fn mailbox_id(&self) -> String {
        self.lock().mailbox_id.clone()
    }

    /// The token currently valid.
    pub fn current_token(&self) -> String {
        self.lock().token.clone()
    }

    /// Number of setup calls received.
    pub fn setup_calls(&self) -> u32 {
        self.lock().setup_calls
    }

    /// Number of rotations served.
    pub fn rotations(&self) -> u32 {
        self.lock().rotations
    }

    /// Number of re-authentications served (R67, R68).
    pub fn reauths(&self) -> u32 {
        self.lock().reauths
    }

    /// Expire the current token: every bearer call (rotation included)
    /// answers 401 until the box re-authenticates with its key.
    pub fn expire_token(&self) {
        let mut inner = self.lock();
        inner.expired = true;
        inner.previous_token = None;
    }

    /// Every envelope dropped so far, in order.
    pub fn dropped(&self) -> Vec<Envelope> {
        self.lock().dropped.clone()
    }

    /// Envelopes of one type, in order.
    pub fn dropped_of_type(&self, t: MessageType) -> Vec<Envelope> {
        self.lock().dropped.iter().filter(|e| e.message_type == t).cloned().collect()
    }

    /// Forget the recorded drops.
    pub fn clear_dropped(&self) {
        self.lock().dropped.clear();
    }

    /// Open a dropped envelope's payload with Layer-1's KEM key and validate
    /// it against its type's schema.
    pub fn open(&self, env: &Envelope) -> Result<Value, md_core::envelope::EnvelopeError> {
        env.open_payload(&self.layer1.kem)
    }

    /// Verify a dropped envelope against the registered box key.
    pub fn verify(&self, env: &Envelope) -> Result<(), MailboxError> {
        let key = self.lock().box_sig_pubkey.clone().ok_or(MailboxError::Refused { status: 404, body: "no box registered".into() })?;
        env.verify(&key).map_err(|e| MailboxError::Refused { status: 401, body: e.to_string() })
    }

    /// Build a Layer-1-signed `service.reply` sealed to the box's KEM key.
    pub fn reply_envelope(&self, mailbox_id: &str, payload: &Value, box_kem: &KemPublicKey) -> Result<Envelope, md_core::envelope::EnvelopeError> {
        Envelope::build(mailbox_id, MessageType::ServiceReply, Sender::Layer1, payload, box_kem, &self.layer1.sig)
    }

    /// Queue an envelope for the box to pick up; returns its receipt id.
    pub fn push_inbox(&self, env: Envelope) -> String {
        let receipt = uuid::Uuid::new_v4().to_string();
        self.lock().inbox.push((receipt.clone(), env));
        receipt
    }

    /// Receipt ids the box acknowledged.
    pub fn acked(&self) -> Vec<String> {
        self.lock().acked.clone()
    }

    fn check_token(inner: &FakeInner, token: &str) -> Result<(), MailboxError> {
        if !inner.expired && (inner.token == token || inner.previous_token.as_deref() == Some(token)) {
            Ok(())
        } else {
            Err(MailboxError::Unauthorized)
        }
    }

    fn check_up(inner: &FakeInner) -> Result<(), MailboxError> {
        if inner.down {
            Err(MailboxError::Unreachable("fake mailbox is down".into()))
        } else {
            Ok(())
        }
    }
}

impl MailboxClient for FakeMailbox {
    fn setup<'a>(
        &'a self,
        setup_code: &'a str,
        box_sig_pubkey: &'a str,
        box_kem_pubkey: &'a str,
    ) -> BoxFuture<'a, Result<SetupResponse, MailboxError>> {
        Box::pin(async move {
            let mut inner = self.lock();
            Self::check_up(&inner)?;
            inner.setup_calls += 1;
            if setup_code.is_empty() {
                return Err(MailboxError::Refused { status: 400, body: "setup_code required".into() });
            }
            if inner.box_sig_pubkey.is_some() {
                return Err(MailboxError::Refused { status: 409, body: "setup code already used".into() });
            }
            let key = VerifyingKey::from_base64(box_sig_pubkey).map_err(|e| MailboxError::Refused { status: 400, body: e.to_string() })?;
            KemPublicKey::from_base64(box_kem_pubkey).map_err(|e| MailboxError::Refused { status: 400, body: e.to_string() })?;
            inner.box_sig_pubkey = Some(key);
            Ok(SetupResponse {
                mailbox_id: inner.mailbox_id.clone(),
                token: inner.token.clone(),
                token_expires_at: "2099-01-01T00:00:00.000Z".into(),
                layer1_sig_pubkey: self.layer1.verifying_key().to_base64(),
                layer1_kem_pubkey: self.layer1.kem_public_key().to_base64(),
            })
        })
    }

    fn rotate<'a>(&'a self, token: &'a str) -> BoxFuture<'a, Result<RotateResponse, MailboxError>> {
        Box::pin(async move {
            let mut inner = self.lock();
            Self::check_up(&inner)?;
            Self::check_token(&inner, token)?;
            let fresh = format!("tok-{}", uuid::Uuid::new_v4());
            inner.previous_token = Some(std::mem::replace(&mut inner.token, fresh.clone()));
            inner.rotations += 1;
            Ok(RotateResponse { token: fresh, token_expires_at: "2099-01-01T00:00:00.000Z".into() })
        })
    }

    /// The real service's checks, each answered 401: fresh `signed_at`,
    /// well-formed and unseen nonce, signature by the registered key over
    /// the canonical claim for this mailbox. Success supersedes every token.
    fn reauth<'a>(&'a self, mailbox_id: &'a str, request: &'a ReauthRequest) -> BoxFuture<'a, Result<RotateResponse, MailboxError>> {
        Box::pin(async move {
            let mut inner = self.lock();
            Self::check_up(&inner)?;
            if mailbox_id != inner.mailbox_id
                || !reauth::signed_at_is_fresh(&request.signed_at, md_core::time::now())
                || !reauth::nonce_is_well_formed(&request.nonce)
                || inner.used_nonces.contains(&request.nonce)
            {
                return Err(MailboxError::Unauthorized);
            }
            let key = inner.box_sig_pubkey.clone().ok_or(MailboxError::Unauthorized)?;
            request
                .signature
                .verify(&key, &reauth::signing_bytes(mailbox_id, &request.nonce, &request.signed_at))
                .map_err(|_| MailboxError::Unauthorized)?;
            inner.used_nonces.push(request.nonce.clone());
            inner.token = format!("tok-{}", uuid::Uuid::new_v4());
            inner.previous_token = None;
            inner.expired = false;
            inner.reauths += 1;
            Ok(RotateResponse { token: inner.token.clone(), token_expires_at: "2099-01-01T00:00:00.000Z".into() })
        })
    }

    fn drop_envelope<'a>(
        &'a self,
        mailbox_id: &'a str,
        token: &'a str,
        envelope: &'a Envelope,
    ) -> BoxFuture<'a, Result<DropReceipt, MailboxError>> {
        Box::pin(async move {
            let mut inner = self.lock();
            Self::check_up(&inner)?;
            Self::check_token(&inner, token)?;
            if mailbox_id != inner.mailbox_id {
                return Err(MailboxError::Refused { status: 403, body: "token not bound to this mailbox".into() });
            }
            envelope.check_size().map_err(|e| MailboxError::Refused { status: 413, body: e.to_string() })?;
            if envelope.mailbox_id != mailbox_id {
                return Err(MailboxError::Refused { status: 400, body: "mailbox_id mismatch".into() });
            }
            let key = inner.box_sig_pubkey.clone().ok_or(MailboxError::Refused { status: 404, body: "no box registered".into() })?;
            envelope.verify(&key).map_err(|e| MailboxError::Refused { status: 401, body: e.to_string() })?;
            if let Some(r) = inner.receipts.get(&envelope.idempotency_key) {
                return Ok(DropReceipt { receipt_id: r.clone(), replayed: true });
            }
            let receipt = uuid::Uuid::new_v4().to_string();
            inner.receipts.insert(envelope.idempotency_key.clone(), receipt.clone());
            inner.dropped.push(envelope.clone());
            Ok(DropReceipt { receipt_id: receipt, replayed: false })
        })
    }

    fn pickup<'a>(&'a self, mailbox_id: &'a str, token: &'a str) -> BoxFuture<'a, Result<Vec<PickedMessage>, MailboxError>> {
        Box::pin(async move {
            let inner = self.lock();
            Self::check_up(&inner)?;
            Self::check_token(&inner, token)?;
            if mailbox_id != inner.mailbox_id {
                return Err(MailboxError::Refused { status: 403, body: "token not bound to this mailbox".into() });
            }
            Ok(inner
                .inbox
                .iter()
                .filter(|(r, _)| !inner.acked.contains(r))
                .map(|(r, e)| PickedMessage { receipt_id: Some(r.clone()), envelope: e.clone() })
                .collect())
        })
    }

    fn ack<'a>(&'a self, mailbox_id: &'a str, token: &'a str, receipt_ids: &'a [String]) -> BoxFuture<'a, Result<(), MailboxError>> {
        Box::pin(async move {
            let mut inner = self.lock();
            Self::check_up(&inner)?;
            Self::check_token(&inner, token)?;
            if mailbox_id != inner.mailbox_id {
                return Err(MailboxError::Refused { status: 403, body: "token not bound to this mailbox".into() });
            }
            for r in receipt_ids {
                if !inner.acked.contains(r) {
                    inner.acked.push(r.clone());
                }
            }
            Ok(())
        })
    }
}
