//! Setup-code allocation at the mailbox (BRIEF2 §1 / §4): before a customer
//! container starts, the hosting controller asks the mailbox's admin side
//! for a one-time setup code (`POST /v1/admin/setup-codes`, bearer
//! `MD_ADMIN_TOKEN` on the mailbox = `MD_MAILBOX_ADMIN_TOKEN` here) and
//! hands it to the container as `MD_SETUP_CODE` (A-4: one-time setup codes
//! stand in for factory-pressed keys, R68, Q105).
//!
//! The code is a secret for exactly as long as it is unused: it is never
//! logged and never stored in `hosting.db` (hard rule 4; the `customers`
//! row keeps only the fact that one was used).

use crate::runtime::BoxFuture;
use serde::Deserialize;
use std::sync::Mutex;

/// Typed errors of the admin client.
#[derive(Debug, thiserror::Error)]
pub enum AdminError {
    /// No `MD_MAILBOX_ADMIN_TOKEN`: the admin side is closed by configuration.
    #[error("mailbox admin token is not configured")]
    Closed,
    /// Could not reach the mailbox (connection, timeout, DNS).
    #[error("mailbox transport: {0}")]
    Transport(String),
    /// The mailbox answered with an unexpected status.
    #[error("mailbox returned status {0}")]
    Status(u16),
    /// The mailbox's JSON did not have the agreed shape.
    #[error("mailbox response is not the expected JSON")]
    Decode,
}

impl AdminError {
    /// A fixed description with no URL, token or code (what goes into logs
    /// and error bodies).
    pub fn safe_reason(&self) -> String {
        match self {
            AdminError::Closed => "mailbox admin token is not configured".to_owned(),
            AdminError::Transport(_) => "mailbox transport error".to_owned(),
            AdminError::Status(s) => format!("mailbox returned status {s}"),
            AdminError::Decode => "mailbox response is not the expected JSON".to_owned(),
        }
    }
}

/// What the hosting controller needs from the mailbox's admin side.
pub trait MailboxAdmin: Send + Sync + 'static {
    /// `POST /v1/admin/setup-codes` → a fresh one-time setup code.
    fn allocate_setup_code(&self) -> BoxFuture<'_, Result<String, AdminError>>;
}

#[derive(Debug, Deserialize)]
struct SetupCodeWire {
    setup_code: String,
}

/// The real client over HTTP (`reqwest`, rustls). Internal calls never use
/// an environment proxy: the mailbox is on the compose network.
#[derive(Clone, Debug)]
pub struct HttpMailboxAdmin {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl HttpMailboxAdmin {
    /// Build a client for `mailbox_url` (e.g. `http://mailbox:8100`) with
    /// the admin token.
    pub fn new(mailbox_url: &str, admin_token: &str) -> Result<Self, AdminError> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .no_proxy()
            .build()
            .map_err(|e| AdminError::Transport(e.without_url().to_string()))?;
        Ok(Self {
            http,
            base: mailbox_url.trim_end_matches('/').to_owned(),
            token: admin_token.to_owned(),
        })
    }
}

impl MailboxAdmin for HttpMailboxAdmin {
    fn allocate_setup_code(&self) -> BoxFuture<'_, Result<String, AdminError>> {
        Box::pin(async move {
            if self.token.is_empty() {
                return Err(AdminError::Closed);
            }
            let resp = self
                .http
                .post(format!("{}/v1/admin/setup-codes", self.base))
                .bearer_auth(&self.token)
                .send()
                .await
                .map_err(|e| AdminError::Transport(e.without_url().to_string()))?;
            let status = resp.status().as_u16();
            if !(200..300).contains(&status) {
                return Err(AdminError::Status(status));
            }
            let wire: SetupCodeWire = resp.json().await.map_err(|_| AdminError::Decode)?;
            if wire.setup_code.is_empty() {
                return Err(AdminError::Decode);
            }
            Ok(wire.setup_code)
        })
    }
}

#[derive(Debug, Default)]
struct FakeAdminInner {
    issued: Vec<String>,
    next: u64,
    fail_next: Option<AdminError>,
}

/// An in-memory admin side for tests: issues `setup-code-<n>` in sequence
/// and remembers what it issued so a test can match the container's
/// `MD_SETUP_CODE`.
#[derive(Debug, Default)]
pub struct FakeMailboxAdmin {
    inner: Mutex<FakeAdminInner>,
}

impl FakeMailboxAdmin {
    /// An admin side that has issued nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeAdminInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Codes issued so far, in order.
    pub fn issued(&self) -> Vec<String> {
        self.lock().issued.clone()
    }

    /// Make the next allocation fail with `err`.
    pub fn fail_next_with(&self, err: AdminError) {
        self.lock().fail_next = Some(err);
    }
}

impl MailboxAdmin for FakeMailboxAdmin {
    fn allocate_setup_code(&self) -> BoxFuture<'_, Result<String, AdminError>> {
        Box::pin(async move {
            let mut g = self.lock();
            if let Some(err) = g.fail_next.take() {
                return Err(err);
            }
            g.next += 1;
            let code = format!("setup-code-{}", g.next);
            g.issued.push(code.clone());
            Ok(code)
        })
    }
}
