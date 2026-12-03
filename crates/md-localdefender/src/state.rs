//! Shared state of the Tier 0 box: identity, switchboard, notices, OreCart,
//! audit chain, outbox, mailbox session, counters.
//!
//! Lock order (never hold a later one while taking an earlier one):
//! `import_lock` → `board` → `audit` → `orecart` → `outbox` → `telemetry` →
//! `anchor` → `session`. No lock is held across an `.await`.
//!
//! R116 / R81 (increment 2): a fresh LocalDefender may boot without an
//! identity (`MD_AWAIT_IMPORT=true`, no setup code) and receive everything —
//! identity, session, switchboard, the three stores — from a migration
//! bundle through `POST /v1/account/import`. The identity is therefore a
//! write-once cell: [`AppState::identity`] and [`AppState::pseudonym`]
//! answer [`AppError::AwaitingImport`] until it is set.

use crate::config::Config;
use crate::mailbox::{MailboxClient, MailboxError};
use crate::outbox::{Outbox, OutboxError};
use crate::session::{MailboxSession, SessionError};
use md_core::audit::{AuditChain, AuditError, Event, EventType};
use md_core::consent::{ClassState, ConsentError, ConsentUpdateBuilder};
use md_core::classify::Catalogue;
use md_core::envelope::EnvelopeError;
use md_core::identity::{BoxIdentity, IdentityError};
use md_core::messages::ConsentUpdate;
use md_core::orecart::{ConnectionMetadata, OreCart, OreCartError};
use md_core::pq::PqError;
use md_core::time::now_rfc3339;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Instant;
use tokio::sync::Notify;

/// Name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-localdefender";

/// Typed errors of the device software.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Audit chain failure.
    #[error(transparent)]
    Audit(#[from] AuditError),
    /// OreCart failure.
    #[error(transparent)]
    OreCart(#[from] OreCartError),
    /// Outbox failure.
    #[error(transparent)]
    Outbox(#[from] OutboxError),
    /// Consent builder refused (R1 or malformed pseudonym).
    #[error(transparent)]
    Consent(#[from] ConsentError),
    /// Envelope construction failed.
    #[error(transparent)]
    Envelope(#[from] EnvelopeError),
    /// Cryptographic failure.
    #[error(transparent)]
    Pq(#[from] PqError),
    /// Mailbox call failed.
    #[error(transparent)]
    Mailbox(#[from] MailboxError),
    /// Identity file failure.
    #[error(transparent)]
    Identity(#[from] IdentityError),
    /// Session file failure.
    #[error(transparent)]
    Session(#[from] SessionError),
    /// Filesystem failure.
    #[error("{path}: {source}")]
    Io {
        /// The path.
        path: String,
        /// The error.
        #[source]
        source: std::io::Error,
    },
    /// Serialisation failure.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// The box has not completed mailbox setup yet.
    #[error("not registered with a mailbox yet (setup pending)")]
    NoSession,
    /// R81 / R116: the box has no identity yet; it waits for the migration
    /// bundle (`MD_AWAIT_IMPORT=true`, `POST /v1/account/import`).
    #[error("awaiting_import: this box has no identity yet; import the migration bundle first (R81)")]
    AwaitingImport,
    /// Anything else.
    #[error("{0}")]
    Other(String),
}

impl AppError {
    /// An I/O error tagged with its path.
    pub fn io(path: &Path, source: std::io::Error) -> Self {
        AppError::Io { path: path.display().to_string(), source }
    }
}

/// Lock a mutex, recovering from poisoning (the data is plain state; a
/// panicked holder cannot leave it half-written in a way we care about).
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The two actions a notice offers (R40: enable from the notice itself).
pub const NOTICE_ACTIONS: [&str; 2] = ["enable_egress", "enable_capture"];

/// A pending notice (`GET /v1/notices`): R41 — a class seen for the first
/// time is announced, never a modal; R40 — it carries the enable actions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notice {
    /// UUID v4.
    pub id: String,
    /// The class.
    pub class: String,
    /// Catalogue category or `unknown`.
    pub category: String,
    /// RFC 3339 UTC.
    pub raised_at: String,
    /// Always [`NOTICE_ACTIONS`].
    pub actions: Vec<String>,
}

impl Notice {
    /// A fresh notice for `class`.
    pub fn new(class: &str, category: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            class: class.to_string(),
            category: category.to_string(),
            raised_at: now_rfc3339(),
            actions: NOTICE_ACTIONS.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// The persisted switchboard (`$MD_DATA_DIR/switchboard.json`): classes
/// with their switches (R7), pending notices (R40) and the monotonic
/// `consent_seq` (R25). Assumption: this file is not named in the brief; it
/// exists so the box's switches survive a restart (the box is the source of
/// truth, R25).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchboardFile {
    /// Last `consent_seq` used (R25 monotonic per pseudonym).
    #[serde(default)]
    pub consent_seq: u64,
    /// Per class state.
    #[serde(default)]
    pub classes: BTreeMap<String, ClassState>,
    /// Pending notices (resolved ones are removed; the audit chain keeps the
    /// `notice.raised` event).
    #[serde(default)]
    pub notices: Vec<Notice>,
}

/// Counters of the current telemetry window (I8). Only per-class counts
/// and an aggregate byte total — never a destination host (R43).
#[derive(Clone, Debug, Default)]
pub struct TelemetryCounters {
    /// RFC 3339 start of the window (set on the first event after a send).
    pub window_start: Option<String>,
    /// Captured connections per class.
    pub connections: BTreeMap<String, u64>,
    /// Bytes (up + down) of captured connections.
    pub bytes: u64,
    /// Egress refusals per class.
    pub refused: BTreeMap<String, u64>,
}

/// Anchoring bookkeeping (R46).
#[derive(Clone, Debug)]
pub struct AnchorState {
    /// Chain length right after the last anchor (sent or local).
    pub last_anchored_len: u64,
    /// When the last anchor (sent or local) happened.
    pub last_anchor_at: Instant,
    /// Chain length right after the last local anchor record.
    pub last_local_len: u64,
    /// A local anchor is waiting to be re-sent to the mailbox.
    pub retry_pending: bool,
    /// Anchors sent to the mailbox since boot.
    pub sent_count: u64,
    /// Anchors written locally since boot.
    pub local_count: u64,
}

impl Default for AnchorState {
    fn default() -> Self {
        Self {
            last_anchored_len: 0,
            last_anchor_at: Instant::now(),
            last_local_len: 0,
            retry_pending: false,
            sent_count: 0,
            local_count: 0,
        }
    }
}

/// The shared, cheaply clonable application state.
#[derive(Clone)]
pub struct AppState {
    inner: Arc<Inner>,
}

/// Everything behind [`AppState`].
pub struct Inner {
    /// Configuration.
    pub cfg: Config,
    /// Box identity: pseudonym + ML-DSA-65 + ML-KEM-768 (R27, A-4/R68).
    /// Empty while a fresh box awaits its migration bundle (R81, R116);
    /// set exactly once, at boot or by the import.
    pub identity: OnceLock<BoxIdentity>,
    /// Serialises `POST /v1/account/import` (outermost lock).
    pub import_lock: Mutex<()>,
    /// Static class catalogue (R70 stand-in, A-5).
    pub catalogue: Catalogue,
    /// Static lessons (`assets/lessons.json`, R5/R21).
    pub lessons: Value,
    /// Switchboard, notices, consent_seq.
    pub board: Mutex<SwitchboardFile>,
    /// C02 audit chain (not Sync: behind a mutex).
    pub audit: Mutex<AuditChain>,
    /// C01 OreCart.
    pub orecart: Mutex<OreCart>,
    /// Retry queue for consent updates.
    pub outbox: Mutex<Outbox>,
    /// Telemetry window counters.
    pub telemetry: Mutex<TelemetryCounters>,
    /// Anchoring bookkeeping.
    pub anchor: Mutex<AnchorState>,
    /// Mailbox session (None until setup succeeds).
    pub session: Mutex<Option<MailboxSession>>,
    /// Set when the mailbox refused the setup code for good (4xx).
    pub setup_refused: AtomicBool,
    /// Replies picked up from the mailbox (`service.reply`, R106), newest last.
    pub inbox: Mutex<Vec<Value>>,
    /// The mailbox client (real or fake).
    pub client: Arc<dyn MailboxClient>,
    /// HTTP client for the I4 inference service.
    pub http: reqwest::Client,
    /// Signalled after every audit append (wakes the anchor task).
    pub audit_notify: Notify,
    /// Boot time.
    pub started_at: Instant,
    /// Acceptance hook (assumption, not in the brief; added for md-acceptance):
    /// `host:port` as a client names it → the `ip:port` the proxy dials
    /// instead. Empty in production. See [`AppState::add_dial_override`].
    pub dial_overrides: Mutex<BTreeMap<String, String>>,
}

impl AppState {
    /// Wrap the parts.
    pub fn new(inner: Inner) -> Self {
        Self { inner: Arc::new(inner) }
    }

    /// The parts.
    pub fn inner(&self) -> &Inner {
        &self.inner
    }

    /// Configuration.
    pub fn cfg(&self) -> &Config {
        &self.inner.cfg
    }

    /// The box identity, or [`AppError::AwaitingImport`] while a fresh box
    /// waits for its migration bundle (R81, R116).
    pub fn identity(&self) -> Result<&BoxIdentity, AppError> {
        self.inner.identity.get().ok_or(AppError::AwaitingImport)
    }

    /// The pseudonym (lowercase hex, 64 chars), or [`AppError::AwaitingImport`].
    pub fn pseudonym(&self) -> Result<&str, AppError> {
        Ok(&self.identity()?.pseudonym_hex)
    }

    /// True while the box has no identity (R81: `MD_AWAIT_IMPORT` boot,
    /// nothing imported yet): the proxy answers 503, the management API
    /// serves only `/healthz`, `/v1/identity` and `/v1/account/import`.
    pub fn awaiting_import(&self) -> bool {
        self.inner.identity.get().is_none()
    }

    /// Set the identity exactly once (the import, R81). A second call is
    /// refused: an identity is never replaced.
    pub fn set_identity(&self, identity: BoxIdentity) -> Result<(), AppError> {
        self.inner.identity.set(identity).map_err(|_| AppError::Other("the box already has an identity".into()))
    }

    /// The mailbox client.
    pub fn client(&self) -> &Arc<dyn MailboxClient> {
        &self.inner.client
    }

    /// A clone of the current session, if registered.
    pub fn session(&self) -> Option<MailboxSession> {
        lock(&self.inner.session).clone()
    }

    /// Replace the session in memory and on disk.
    pub fn set_session(&self, session: MailboxSession) -> Result<(), AppError> {
        session.save(&self.inner.cfg.session_path())?;
        *lock(&self.inner.session) = Some(session);
        Ok(())
    }

    /// Append an audit event (C02) and wake the anchor task (R46).
    pub fn append_audit(&self, event_type: EventType, payload: Value) -> Result<Event, AppError> {
        let ev = lock(&self.inner.audit).append(event_type, payload)?;
        self.inner.audit_notify.notify_one();
        Ok(ev)
    }

    /// Number of audit events.
    pub fn audit_len(&self) -> Result<u64, AppError> {
        Ok(lock(&self.inner.audit).len()?)
    }

    /// Persist the switchboard file (atomic: temp + rename).
    pub(crate) fn save_board(&self, board: &SwitchboardFile) -> Result<(), AppError> {
        let path = self.inner.cfg.switchboard_path();
        let json = serde_json::to_vec_pretty(board)?;
        let tmp = path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
        std::fs::write(&tmp, json).map_err(|e| AppError::io(&tmp, e))?;
        std::fs::rename(&tmp, &path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            AppError::io(&path, e)
        })
    }

    /// Load the switchboard file, or an empty one when absent.
    pub(crate) fn load_board(path: &Path) -> Result<SwitchboardFile, AppError> {
        match std::fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(SwitchboardFile::default()),
            Err(e) => Err(AppError::io(path, e)),
        }
    }

    /// Snapshot of the switchboard classes (`GET /v1/switchboard`, R40).
    pub fn switchboard(&self) -> BTreeMap<String, ClassState> {
        lock(&self.inner.board).classes.clone()
    }

    /// Pending notices (`GET /v1/notices`, R40/R41).
    pub fn notices(&self) -> Vec<Notice> {
        lock(&self.inner.board).notices.clone()
    }

    /// The last consent_seq handed out.
    pub fn consent_seq(&self) -> u64 {
        lock(&self.inner.board).consent_seq
    }

    /// Take the next `consent_seq` and build the I15 `consent.update` from
    /// the whole switchboard (R25: monotonic, the box wins; R7: three gates
    /// per class; R1: refine_and_sell never true).
    pub fn build_consent_update(&self) -> Result<(u64, ConsentUpdate), AppError> {
        let pseudonym = self.pseudonym()?;
        let mut board = lock(&self.inner.board);
        board.consent_seq += 1;
        let seq = board.consent_seq;
        let update = ConsentUpdateBuilder::new(pseudonym, seq).switchboard(board.classes.iter()).build()?;
        self.save_board(&board)?;
        Ok((seq, update))
    }

    /// Write one OreCart row (only called when `capture` is on, R41) and
    /// count it for telemetry (per class and aggregate bytes only, R43).
    pub fn record_connection(&self, row: &ConnectionMetadata) -> Result<(), AppError> {
        lock(&self.inner.orecart).insert(row)?;
        let mut t = lock(&self.inner.telemetry);
        if t.window_start.is_none() {
            t.window_start = Some(now_rfc3339());
        }
        *t.connections.entry(row.class.clone()).or_insert(0) += 1;
        t.bytes = t.bytes.saturating_add(row.bytes_up).saturating_add(row.bytes_down);
        Ok(())
    }

    /// Count an egress refusal for telemetry (R8).
    pub fn record_refusal(&self, class: &str) {
        let mut t = lock(&self.inner.telemetry);
        if t.window_start.is_none() {
            t.window_start = Some(now_rfc3339());
        }
        *t.refused.entry(class.to_string()).or_insert(0) += 1;
    }

    /// The OreCart row count.
    pub fn orecart_count(&self) -> Result<u64, AppError> {
        Ok(lock(&self.inner.orecart).count()?)
    }

    /// Number of queued outbox messages, optionally of one type.
    pub fn outbox_count(&self, message_type: Option<md_core::MessageType>) -> Result<u64, AppError> {
        Ok(lock(&self.inner.outbox).count(message_type)?)
    }

    /// Mark the setup code as permanently refused.
    pub fn mark_setup_refused(&self) {
        self.inner.setup_refused.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// True when a 4xx answered the setup call.
    pub fn setup_refused(&self) -> bool {
        self.inner.setup_refused.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Replies received from Layer-1 (R106), oldest first; at most 100 kept.
    pub fn inbox(&self) -> Vec<Value> {
        lock(&self.inner.inbox).clone()
    }

    /// Keep a received reply.
    pub fn push_inbox(&self, reply: Value) {
        let mut inbox = lock(&self.inner.inbox);
        inbox.push(reply);
        let overflow = inbox.len().saturating_sub(100);
        if overflow > 0 {
            inbox.drain(0..overflow);
        }
    }

    /// Acceptance hook (assumption, not in the brief): make the proxy dial
    /// `target` (an `ip:port`) whenever a client names `host_port`. Only the
    /// socket dialled changes — the OreCart row still records the host and
    /// port the client named (R21) and nothing new is logged (R4). The
    /// in-process acceptance suite (R84) uses it so a feature can name a
    /// stable destination such as `echo.test:9000` while the local origin
    /// listens on an ephemeral loopback port; production never calls it.
    pub fn add_dial_override(&self, host_port: &str, target: &str) {
        lock(&self.inner.dial_overrides).insert(host_port.to_ascii_lowercase(), target.to_string());
    }

    /// The address the proxy dials for `host:port`: the override registered
    /// with [`AppState::add_dial_override`], else `host:port` itself.
    pub fn dial_target(&self, host: &str, port: u16) -> String {
        let named = format!("{host}:{port}");
        lock(&self.inner.dial_overrides).get(&named).cloned().unwrap_or(named)
    }
}

impl std::fmt::Debug for AppState {
    /// R24: no identifier — only whether the box has an identity yet.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("awaiting_import", &self.awaiting_import()).finish_non_exhaustive()
    }
}
