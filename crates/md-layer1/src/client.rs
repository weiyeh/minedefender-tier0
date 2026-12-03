//! The mailbox-side client of Layer-1 (I19, `md-mailbox` layer1 operations).
//!
//! Layer-1 talks to the mailbox through the small [`MailboxClient`] trait so
//! that the service logic and the tests can run against an in-memory fake
//! ([`InMemoryMailboxClient`]) instead of HTTP; [`HttpMailboxClient`] is the
//! real one (`reqwest`). Every call carries `Authorization: Bearer
//! $MD_LAYER1_TOKEN` (R67: the layer1 side of the mailbox is a service token).
//!
//! R105: the `mailbox_id` never leaves this module and the store; the
//! Layer-2 side ([`crate::http`]) never sees it.

use md_core::pq::{KemPublicKey, PqError, VerifyingKey};
use md_core::Envelope;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

/// A boxed, sendable future: the trait is object-safe so the service holds
/// `Arc<dyn MailboxClient>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Typed errors of the mailbox client.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// Could not reach the mailbox (connection, timeout, DNS).
    #[error("mailbox transport: {0}")]
    Transport(String),
    /// The mailbox answered with an unexpected status.
    #[error("mailbox returned {status}: {body}")]
    Status {
        /// HTTP status.
        status: u16,
        /// Response body (truncated).
        body: String,
    },
    /// The mailbox does not know this mailbox_id (keys → 404).
    #[error("unknown mailbox")]
    UnknownMailbox,
    /// The mailbox's JSON did not have the agreed shape.
    #[error("mailbox response is not the expected JSON: {0}")]
    Decode(String),
    /// A registered box key does not decode.
    #[error("box key is malformed: {0}")]
    Key(#[from] PqError),
}

impl ClientError {
    /// True when retrying later may succeed (the mailbox is down or failing),
    /// as opposed to a permanent answer about this message or mailbox.
    pub fn is_transient(&self) -> bool {
        match self {
            ClientError::Transport(_) => true,
            ClientError::Status { status, .. } => *status >= 500 || *status == 429,
            ClientError::UnknownMailbox | ClientError::Decode(_) | ClientError::Key(_) => false,
        }
    }

    /// A fixed description that carries no URL, no `mailbox_id` and no
    /// response body: what goes into the `refused` table and into logs
    /// (R24 / R105: the mailbox URL embeds the mailbox_id, so the raw error
    /// text must never be stored or shown outside this module).
    pub fn safe_reason(&self) -> String {
        match self {
            ClientError::Transport(_) => "mailbox transport error".to_owned(),
            ClientError::Status { status, .. } => format!("mailbox returned status {status}"),
            ClientError::UnknownMailbox => "unknown mailbox".to_owned(),
            ClientError::Decode(_) => "mailbox response is not the expected JSON".to_owned(),
            ClientError::Key(_) => "box key is malformed".to_owned(),
        }
    }
}

/// One item of `GET /v1/layer1/pickup`: the mailbox's receipt and the envelope
/// as the box dropped it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickedUp {
    /// Receipt to acknowledge with `POST /v1/layer1/ack`.
    pub receipt_id: String,
    /// The box's envelope, unverified at this point.
    pub envelope: Envelope,
}

/// The keys a box registered at setup (`GET /v1/layer1/mailboxes/{id}/keys`).
#[derive(Clone, Debug, PartialEq)]
pub struct BoxKeys {
    /// Verifies the box's envelope and chain-head signatures (R27, R46).
    pub sig: VerifyingKey,
    /// Seals replies to the box (R106).
    pub kem: KemPublicKey,
}

/// Wire shape of the keys endpoint (base64 per BRIEF I19).
#[derive(Debug, Serialize, Deserialize)]
struct KeysWire {
    box_sig_pubkey: String,
    box_kem_pubkey: String,
}

impl TryFrom<KeysWire> for BoxKeys {
    type Error = ClientError;

    fn try_from(w: KeysWire) -> Result<Self, Self::Error> {
        Ok(BoxKeys {
            sig: VerifyingKey::from_base64(&w.box_sig_pubkey)?,
            kem: KemPublicKey::from_base64(&w.box_kem_pubkey)?,
        })
    }
}

#[derive(Debug, Deserialize)]
struct PickupWire {
    messages: Vec<PickedUp>,
}

#[derive(Debug, Serialize)]
struct AckWire<'a> {
    receipt_ids: &'a [String],
}

/// What Layer-1 needs from the mailbox (BRIEF I19, layer1 operations).
pub trait MailboxClient: Send + Sync + 'static {
    /// `GET /v1/layer1/pickup?limit=N`: box-sent envelopes not yet acked by
    /// Layer-1, across all mailboxes. Unacked messages are listed again on the
    /// next call.
    fn pickup(&self, limit: usize) -> BoxFuture<'_, Result<Vec<PickedUp>, ClientError>>;
    /// `POST /v1/layer1/ack`.
    fn ack(&self, receipt_ids: Vec<String>) -> BoxFuture<'_, Result<(), ClientError>>;
    /// `POST /v1/layer1/drop/{mailbox_id}` with an envelope signed by Layer-1
    /// (`sender: layer1`) → 202.
    fn drop_to_box(
        &self,
        mailbox_id: String,
        envelope: Envelope,
    ) -> BoxFuture<'_, Result<(), ClientError>>;
    /// `GET /v1/layer1/mailboxes/{mailbox_id}/keys`.
    fn keys(&self, mailbox_id: String) -> BoxFuture<'_, Result<BoxKeys, ClientError>>;
}

/// The real client over HTTP (`reqwest`, rustls).
#[derive(Clone, Debug)]
pub struct HttpMailboxClient {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl HttpMailboxClient {
    /// Build a client for `base_url` (e.g. `http://mailbox:8100`) using the
    /// Layer-1 service token.
    pub fn new(base_url: &str, layer1_token: &str) -> Result<Self, ClientError> {
        // `no_proxy()`: the mailbox is a compose-network peer; an `HTTP(S)_PROXY` in the
        // container's environment (daemon-injected) must never carry Layer-1 traffic.
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        Ok(Self {
            http,
            base: base_url.trim_end_matches('/').to_owned(),
            token: layer1_token.to_owned(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn check(resp: reqwest::Response) -> Result<reqwest::Response, ClientError> {
        let status = resp.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(resp);
        }
        let body = resp.text().await.unwrap_or_default();
        let body: String = body.chars().take(256).collect();
        Err(ClientError::Status { status, body })
    }

    /// R105: reqwest's `Display` appends ` for url (…)`, and the Layer-1
    /// URLs embed the `mailbox_id`; the URL is stripped before the text
    /// enters a `ClientError` at all (defence in depth: callers use
    /// [`ClientError::safe_reason`] anyway).
    fn transport(e: reqwest::Error) -> ClientError {
        ClientError::Transport(e.without_url().to_string())
    }
}

impl MailboxClient for HttpMailboxClient {
    fn pickup(&self, limit: usize) -> BoxFuture<'_, Result<Vec<PickedUp>, ClientError>> {
        Box::pin(async move {
            let resp = self
                .http
                .get(self.url(&format!("/v1/layer1/pickup?limit={limit}")))
                .bearer_auth(&self.token)
                .send()
                .await
                .map_err(Self::transport)?;
            let resp = Self::check(resp).await?;
            let wire: PickupWire = resp
                .json()
                .await
                .map_err(|e| ClientError::Decode(e.to_string()))?;
            Ok(wire.messages)
        })
    }

    fn ack(&self, receipt_ids: Vec<String>) -> BoxFuture<'_, Result<(), ClientError>> {
        Box::pin(async move {
            if receipt_ids.is_empty() {
                return Ok(());
            }
            let resp = self
                .http
                .post(self.url("/v1/layer1/ack"))
                .bearer_auth(&self.token)
                .json(&AckWire {
                    receipt_ids: &receipt_ids,
                })
                .send()
                .await
                .map_err(Self::transport)?;
            Self::check(resp).await.map(|_| ())
        })
    }

    fn drop_to_box(
        &self,
        mailbox_id: String,
        envelope: Envelope,
    ) -> BoxFuture<'_, Result<(), ClientError>> {
        Box::pin(async move {
            let resp = self
                .http
                .post(self.url(&format!("/v1/layer1/drop/{mailbox_id}")))
                .bearer_auth(&self.token)
                .json(&envelope)
                .send()
                .await
                .map_err(Self::transport)?;
            Self::check(resp).await.map(|_| ())
        })
    }

    fn keys(&self, mailbox_id: String) -> BoxFuture<'_, Result<BoxKeys, ClientError>> {
        Box::pin(async move {
            let resp = self
                .http
                .get(self.url(&format!("/v1/layer1/mailboxes/{mailbox_id}/keys")))
                .bearer_auth(&self.token)
                .send()
                .await
                .map_err(Self::transport)?;
            if resp.status().as_u16() == 404 {
                return Err(ClientError::UnknownMailbox);
            }
            let resp = Self::check(resp).await?;
            let wire: KeysWire = resp
                .json()
                .await
                .map_err(|e| ClientError::Decode(e.to_string()))?;
            BoxKeys::try_from(wire)
        })
    }
}

#[derive(Default)]
struct FakeInner {
    queue: VecDeque<PickedUp>,
    acked: Vec<String>,
    to_box: BTreeMap<String, Vec<Envelope>>,
    keys: BTreeMap<String, BoxKeys>,
    next_receipt: u64,
    keys_requests: u64,
    fail_next_keys: Option<ClientError>,
    fail_next_drop: Option<ClientError>,
    fail_next_pickup: bool,
}

/// An in-memory mailbox for tests and the in-process acceptance suite: boxes
/// register their keys, envelopes are enqueued with a receipt, unacked
/// envelopes are picked up again, and replies dropped by Layer-1 are kept per
/// mailbox so a test can verify the Layer-1 signature and open them.
#[derive(Default)]
pub struct InMemoryMailboxClient {
    inner: Mutex<FakeInner>,
}

impl InMemoryMailboxClient {
    /// An empty mailbox.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Register a box's keys under `mailbox_id` (what setup does).
    pub fn register_box(&self, mailbox_id: &str, sig: VerifyingKey, kem: KemPublicKey) {
        self.lock()
            .keys
            .insert(mailbox_id.to_owned(), BoxKeys { sig, kem });
    }

    /// Enqueue a box-dropped envelope; returns its receipt id.
    pub fn enqueue(&self, envelope: Envelope) -> String {
        let mut g = self.lock();
        g.next_receipt += 1;
        let receipt_id = format!("rcpt_{}", g.next_receipt);
        g.queue.push_back(PickedUp {
            receipt_id: receipt_id.clone(),
            envelope,
        });
        receipt_id
    }

    /// Receipts acked so far, in order.
    pub fn acked(&self) -> Vec<String> {
        self.lock().acked.clone()
    }

    /// Envelopes still waiting to be acked.
    pub fn pending(&self) -> usize {
        self.lock().queue.len()
    }

    /// Envelopes Layer-1 dropped for `mailbox_id` (the box's pickup view).
    pub fn to_box(&self, mailbox_id: &str) -> Vec<Envelope> {
        self.lock()
            .to_box
            .get(mailbox_id)
            .cloned()
            .unwrap_or_default()
    }

    /// How many times `keys` was called (to test the per-mailbox cache).
    pub fn keys_requests(&self) -> u64 {
        self.lock().keys_requests
    }

    /// Make the next `keys` call fail with a transport error.
    pub fn fail_next_keys(&self) {
        self.fail_next_keys_with(ClientError::Transport("simulated outage".into()));
    }

    /// Make the next `keys` call fail with exactly `err` (to test what a
    /// client error's text may and may not leak into).
    pub fn fail_next_keys_with(&self, err: ClientError) {
        self.lock().fail_next_keys = Some(err);
    }

    /// Make the next `drop_to_box` call fail with exactly `err`.
    pub fn fail_next_drop_with(&self, err: ClientError) {
        self.lock().fail_next_drop = Some(err);
    }

    /// Make the next `pickup` call fail with a transport error.
    pub fn fail_next_pickup(&self) {
        self.lock().fail_next_pickup = true;
    }
}

impl MailboxClient for InMemoryMailboxClient {
    fn pickup(&self, limit: usize) -> BoxFuture<'_, Result<Vec<PickedUp>, ClientError>> {
        Box::pin(async move {
            let mut g = self.lock();
            if std::mem::take(&mut g.fail_next_pickup) {
                return Err(ClientError::Transport("simulated outage".into()));
            }
            Ok(g.queue.iter().take(limit).cloned().collect())
        })
    }

    fn ack(&self, receipt_ids: Vec<String>) -> BoxFuture<'_, Result<(), ClientError>> {
        Box::pin(async move {
            let mut g = self.lock();
            g.queue.retain(|p| !receipt_ids.contains(&p.receipt_id));
            g.acked.extend(receipt_ids);
            Ok(())
        })
    }

    fn drop_to_box(
        &self,
        mailbox_id: String,
        envelope: Envelope,
    ) -> BoxFuture<'_, Result<(), ClientError>> {
        Box::pin(async move {
            let mut g = self.lock();
            if let Some(err) = g.fail_next_drop.take() {
                return Err(err);
            }
            if !g.keys.contains_key(&mailbox_id) {
                return Err(ClientError::UnknownMailbox);
            }
            g.to_box.entry(mailbox_id).or_default().push(envelope);
            Ok(())
        })
    }

    fn keys(&self, mailbox_id: String) -> BoxFuture<'_, Result<BoxKeys, ClientError>> {
        Box::pin(async move {
            let mut g = self.lock();
            g.keys_requests += 1;
            if let Some(err) = g.fail_next_keys.take() {
                return Err(err);
            }
            g.keys
                .get(&mailbox_id)
                .cloned()
                .ok_or(ClientError::UnknownMailbox)
        })
    }
}
