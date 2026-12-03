//! The two adapters the portal talks through (BRIEF2 §5 "Adapters"): [`Hosting`] to the
//! hosting controller (`md-hosting`, BRIEF2 §4 API) and [`Processor`] to the payment
//! processor (A-11: a Stripe-Checkout-shaped simulator, `md-payments-sim`, BRIEF2 §3).
//!
//! Production: [`HttpHosting`] (reqwest, bearer `MD_HOSTING_TOKEN`) and [`SimProcessor`]
//! (reqwest, bearer `MD_PAYMENTS_API_KEY`). Tests and the acceptance suite:
//! [`FakeHosting`] (in memory, with a tiny box behind the management passthrough) and
//! [`FakeProcessor`].
//!
//! R24 / hard rule 4: the browser never talks to hosting and never receives the hosting
//! token, a management token, a mailbox id or a pseudonym. The portal receives the proxy
//! password from hosting exactly where it shows it once (activation, the audited "show
//! again") and stores it nowhere.

use axum::body::Bytes;
use axum::http::Method;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64URL;
use base64::Engine as _;
use md_core::time::now_rfc3339;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// A boxed, sendable future (the house style for object-safe async traits).
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// ---------------------------------------------------------------------------
// Hosting
// ---------------------------------------------------------------------------

/// Typed hosting errors. Never carry an identifier, a token or a message that could.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HostingError {
    /// The controller did not answer.
    #[error("hosting unreachable")]
    Transport,
    /// The controller refused: HTTP status and its stable `error` code.
    #[error("hosting answered {status} ({code})")]
    Status {
        /// HTTP status.
        status: u16,
        /// The `error` code of the body, or `unknown`.
        code: String,
    },
    /// The answer did not have the documented shape.
    #[error("hosting answer had an unexpected shape")]
    Shape,
}

/// Proxy settings of a customer's container (A-14: per-customer credentials).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxySettings {
    /// What the customer puts in the device's proxy settings (`MD_PUBLIC_HOST`).
    pub host: String,
    /// Published proxy port.
    pub port: u16,
    /// `md-<8 hex>`.
    pub username: String,
    /// Present only on provision and `?reveal=true`; shown once, never stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

impl fmt::Debug for ProxySettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProxySettings")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

/// The `site` object of a hosting status answer (`contracts/hosting`): the state of the
/// customer's second container. An older hosting says nothing, which reads as `absent`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SiteInfo {
    /// `starting | healthy | unhealthy | absent`.
    #[serde(default = "SiteInfo::absent_word")]
    pub status: String,
}

impl SiteInfo {
    fn absent_word() -> String {
        "absent".to_owned()
    }

    /// Whether the customer has a private site (anything but `absent`).
    pub fn exists(&self) -> bool {
        self.status != "absent"
    }
}

impl Default for SiteInfo {
    fn default() -> Self {
        Self { status: Self::absent_word() }
    }
}

/// A hosting customer record (`POST /v1/customers`, `GET /v1/customers/{id}`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CustomerRecord {
    /// Hosting's id for the customer (filled from the request when the answer omits it).
    #[serde(default)]
    pub customer_id: String,
    /// `provisioning | running | healthy | purging | purged | error`.
    pub status: String,
    /// Proxy settings.
    pub proxy: ProxySettings,
    /// RFC 3339 UTC.
    #[serde(default)]
    pub created_at: Option<String>,
    /// Hosting's runtime word (`docker` | `fake`), informational.
    #[serde(default)]
    pub runtime: Option<String>,
    /// RFC 3339 UTC once purged.
    #[serde(default)]
    pub purged_at: Option<String>,
    /// The customer's private site (`site.status`); `absent` when hosting does not say.
    #[serde(default)]
    pub site: SiteInfo,
}

/// What hosting's site relay answered: status, `Content-Type` and body. Every other
/// response header is dropped by the adapter (`contracts/site/README.md` section 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteResponse {
    /// HTTP status.
    pub status: u16,
    /// The `Content-Type` header, if any.
    pub content_type: Option<String>,
    /// The body (at most [`SITE_BODY_CAP`] bytes).
    pub body: Bytes,
}

/// The most body bytes the adapter reads from the site relay: hosting's own 2 MiB cap plus a
/// small margin; beyond it the read stops and the call fails.
pub const SITE_BODY_CAP: usize = 2 * 1024 * 1024 + 4096;

/// A passthrough answer from the box's management API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MgmtResponse {
    /// The box's HTTP status.
    pub status: u16,
    /// The box's JSON body (`Null` when not JSON).
    pub body: Value,
}

impl MgmtResponse {
    /// 2xx.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// The answer of `POST /v1/customers/{id}/purge`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PurgeOutcome {
    /// `purged`.
    pub status: String,
    /// RFC 3339 UTC.
    pub purged_at: String,
}

/// The hosting controller as the portal sees it (BRIEF2 §4 routes).
pub trait Hosting: Send + Sync + 'static {
    /// `POST /v1/customers { customer_ref }` → the record **with** the proxy password
    /// (201 new, 200 existing: idempotent on `customer_ref`).
    fn provision<'a>(&'a self, customer_ref: &'a str) -> BoxFuture<'a, Result<CustomerRecord, HostingError>>;

    /// `GET /v1/customers/{id}` (`?reveal=true` adds the password; the caller audits it).
    fn status<'a>(&'a self, customer_id: &'a str, reveal: bool) -> BoxFuture<'a, Result<CustomerRecord, HostingError>>;

    /// `ANY /v1/customers/{id}/mgmt/{path}`: the box's management API through hosting,
    /// which adds the management token. `path` is relative (`v1/switchboard`, …); the
    /// box's status and JSON body come back unchanged.
    fn mgmt<'a>(&'a self, customer_id: &'a str, method: Method, path: &'a str, body: Option<Value>) -> BoxFuture<'a, Result<MgmtResponse, HostingError>>;

    /// `POST /v1/customers/{id}/export` → the box's export JSON unchanged
    /// (`{ bundle_id, migration_key, bundle: { alg, nonce, ct }, size_bytes, verification }`).
    fn export<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<Value, HostingError>>;

    /// `POST /v1/customers/{id}/purge` → `{ status: "purged", purged_at }` after the box
    /// recorded `hosting.purge` (R5) and the container and volume were removed.
    fn purge<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<PurgeOutcome, HostingError>>;

    /// `ANY /v1/customers/{id}/site[/{path}]`: the customer's private site through hosting.
    /// `path` is exactly what the browser sent after `/md/{username}` (raw, undecoded; empty
    /// or starting with one `/`), `query` the raw query string. Only the method, path, query,
    /// `Content-Type` and body go out; only status, `Content-Type` and body come back.
    fn site<'a>(
        &'a self,
        customer_id: &'a str,
        method: Method,
        path: &'a str,
        query: Option<&'a str>,
        content_type: Option<&'a str>,
        body: Bytes,
    ) -> BoxFuture<'a, Result<SiteResponse, HostingError>>;

    /// The status word of the customer's site (`starting | healthy | unhealthy | absent`).
    /// The default reads it from [`Hosting::status`].
    fn site_status<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<String, HostingError>> {
        Box::pin(async move { Ok(self.status(customer_id, false).await?.site.status) })
    }
}

/// The production adapter: reqwest to `MD_HOSTING_URL` with bearer `MD_HOSTING_TOKEN`.
pub struct HttpHosting {
    base_url: String,
    token: String,
    client: reqwest::Client,
    /// For the site relay: no environment proxy, no redirects.
    site_client: reqwest::Client,
}

impl fmt::Debug for HttpHosting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpHosting").field("base_url", &self.base_url).finish()
    }
}

/// The HTTP client of both production adapters. `no_proxy()` (QA2 F3): the hosting bearer
/// and the payments API key never travel through an `HTTP(S)_PROXY` of the deployment.
fn http_client() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(30)).build().unwrap_or_else(|_| reqwest::Client::new())
}

fn error_code(body: &Value) -> String {
    body.get("error").and_then(Value::as_str).unwrap_or("unknown").to_owned()
}

impl HttpHosting {
    /// New adapter for `base_url` (trailing slash stripped) and `token`.
    pub fn new(base_url: &str, token: &str) -> Self {
        let site_client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { base_url: base_url.trim_end_matches('/').to_owned(), token: token.to_owned(), client: http_client(), site_client }
    }

    /// One site relay call. Reads at most [`SITE_BODY_CAP`] bytes; neither the token nor the
    /// body is ever logged.
    async fn site_call(&self, customer_id: &str, method: Method, path: &str, query: Option<&str>, content_type: Option<&str>, body: Bytes) -> Result<SiteResponse, HostingError> {
        if url_would_rewrite(path) {
            // The `url` crate would collapse a dot segment or turn a backslash into `/` before
            // the request left; hosting refuses all of those spellings, so answer as it would.
            return Ok(SiteResponse {
                status: 403,
                content_type: Some("application/json".to_owned()),
                body: Bytes::from_static(br#"{"error":"not_relayed","message":"that path is not relayed"}"#),
            });
        }
        // A bare `/` is the root document: hosting's `site` route without a path.
        let path = if path == "/" { "" } else { path };
        let mut url = format!("{}/v1/customers/{customer_id}/site{path}", self.base_url);
        if let Some(q) = query.filter(|q| !q.is_empty()) {
            url.push('?');
            url.push_str(q);
        }
        let mut req = self.site_client.request(method, url).bearer_auth(&self.token);
        if let Some(ct) = content_type {
            req = req.header(axum::http::header::CONTENT_TYPE, ct);
        }
        if !body.is_empty() {
            req = req.body(body);
        }
        let mut resp = req.send().await.map_err(|_| HostingError::Transport)?;
        let status = resp.status().as_u16();
        let content_type = resp.headers().get(axum::http::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
        if resp.content_length().is_some_and(|n| n > SITE_BODY_CAP as u64) {
            return Err(HostingError::Shape);
        }
        let mut buf: Vec<u8> = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(|_| HostingError::Transport)? {
            if buf.len() + chunk.len() > SITE_BODY_CAP {
                return Err(HostingError::Shape);
            }
            buf.extend_from_slice(&chunk);
        }
        Ok(SiteResponse { status, content_type, body: Bytes::from(buf) })
    }

    async fn call(&self, method: Method, url: String, body: Option<Value>) -> Result<(u16, Value), HostingError> {
        let mut req = self.client.request(method, url).bearer_auth(&self.token);
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.map_err(|_| HostingError::Transport)?;
        let status = resp.status().as_u16();
        let bytes = resp.bytes().await.map_err(|_| HostingError::Transport)?;
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Ok((status, body))
    }

    async fn call_expect_2xx(&self, method: Method, url: String, body: Option<Value>) -> Result<Value, HostingError> {
        let (status, body) = self.call(method, url, body).await?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            tracing::warn!(status, code = %error_code(&body), "hosting refused");
            Err(HostingError::Status { status, code: error_code(&body) })
        }
    }
}

/// Whether the `url` crate would rewrite this path before sending: a backslash becomes `/`,
/// and a `.` or `..` segment (also spelt `%2e`) is collapsed.
fn url_would_rewrite(path: &str) -> bool {
    path.contains('\\')
        || path.split('/').any(|seg| {
            let lower = seg.to_ascii_lowercase().replace("%2e", ".");
            lower == "." || lower == ".."
        })
}

impl Hosting for HttpHosting {
    fn provision<'a>(&'a self, customer_ref: &'a str) -> BoxFuture<'a, Result<CustomerRecord, HostingError>> {
        Box::pin(async move {
            let body = self.call_expect_2xx(Method::POST, format!("{}/v1/customers", self.base_url), Some(json!({ "customer_ref": customer_ref }))).await?;
            serde_json::from_value(body).map_err(|_| HostingError::Shape)
        })
    }

    fn status<'a>(&'a self, customer_id: &'a str, reveal: bool) -> BoxFuture<'a, Result<CustomerRecord, HostingError>> {
        Box::pin(async move {
            let q = if reveal { "?reveal=true" } else { "" };
            let body = self.call_expect_2xx(Method::GET, format!("{}/v1/customers/{customer_id}{q}", self.base_url), None).await?;
            let mut rec: CustomerRecord = serde_json::from_value(body).map_err(|_| HostingError::Shape)?;
            if rec.customer_id.is_empty() {
                rec.customer_id = customer_id.to_owned();
            }
            Ok(rec)
        })
    }

    fn mgmt<'a>(&'a self, customer_id: &'a str, method: Method, path: &'a str, body: Option<Value>) -> BoxFuture<'a, Result<MgmtResponse, HostingError>> {
        Box::pin(async move {
            let path = path.trim_start_matches('/');
            let (status, body) = self.call(method, format!("{}/v1/customers/{customer_id}/mgmt/{path}", self.base_url), body).await?;
            Ok(MgmtResponse { status, body })
        })
    }

    fn export<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<Value, HostingError>> {
        Box::pin(async move { self.call_expect_2xx(Method::POST, format!("{}/v1/customers/{customer_id}/export", self.base_url), None).await })
    }

    fn purge<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<PurgeOutcome, HostingError>> {
        Box::pin(async move {
            let body = self.call_expect_2xx(Method::POST, format!("{}/v1/customers/{customer_id}/purge", self.base_url), None).await?;
            serde_json::from_value(body).map_err(|_| HostingError::Shape)
        })
    }

    fn site<'a>(
        &'a self,
        customer_id: &'a str,
        method: Method,
        path: &'a str,
        query: Option<&'a str>,
        content_type: Option<&'a str>,
        body: Bytes,
    ) -> BoxFuture<'a, Result<SiteResponse, HostingError>> {
        Box::pin(async move { self.site_call(customer_id, method, path, query, content_type, body).await })
    }
}

// ---------------------------------------------------------------------------
// Processor
// ---------------------------------------------------------------------------

/// Typed processor errors.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProcessorError {
    /// The processor did not answer.
    #[error("payment processor unreachable")]
    Transport,
    /// The processor refused.
    #[error("payment processor answered {status} ({code})")]
    Status {
        /// HTTP status.
        status: u16,
        /// Stable error code.
        code: String,
    },
    /// Unexpected shape.
    #[error("payment processor answer had an unexpected shape")]
    Shape,
}

/// What the portal asks the processor to collect (`POST /v1/checkout/sessions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutRequest {
    pub amount_cents: u64,
    pub currency: String,
    pub plan_code: u32,
    /// The portal user id (opaque to the processor).
    pub customer_ref: String,
    pub success_url: String,
    pub cancel_url: String,
}

/// A created checkout session: where to send the browser.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CheckoutSession {
    pub id: String,
    pub url: String,
    pub status: String,
}

/// A retrieved checkout session (`GET /v1/checkout/sessions/{id}`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutSessionState {
    pub id: String,
    /// `open | paid | cancelled`.
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_ref: Option<String>,
    pub amount_cents: u64,
    pub currency: String,
    pub plan_code: u32,
    pub customer_ref: String,
}

/// The payment processor as the portal sees it (A-11).
pub trait Processor: Send + Sync + 'static {
    /// Create a checkout session → `{ id, url, status }`.
    fn create_checkout_session<'a>(&'a self, req: CheckoutRequest) -> BoxFuture<'a, Result<CheckoutSession, ProcessorError>>;

    /// Retrieve a session's state.
    fn retrieve<'a>(&'a self, session_id: &'a str) -> BoxFuture<'a, Result<CheckoutSessionState, ProcessorError>>;

    /// Called once by [`crate::AppState::new`] with the portal's store. Only the database-backed
    /// test-payment stub uses it; every other processor ignores it.
    fn bind(&self, _store: &crate::store::Store) {}
}

/// The production adapter: reqwest to `MD_PAYMENTS_URL` with bearer `MD_PAYMENTS_API_KEY`.
pub struct SimProcessor {
    base_url: String,
    api_key: String,
    client: reqwest::Client,
}

impl fmt::Debug for SimProcessor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SimProcessor").field("base_url", &self.base_url).finish()
    }
}

impl SimProcessor {
    /// New adapter.
    pub fn new(base_url: &str, api_key: &str) -> Self {
        Self { base_url: base_url.trim_end_matches('/').to_owned(), api_key: api_key.to_owned(), client: http_client() }
    }

    async fn call(&self, method: Method, url: String, body: Option<Value>) -> Result<Value, ProcessorError> {
        let mut req = self.client.request(method, url).bearer_auth(&self.api_key);
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.map_err(|_| ProcessorError::Transport)?;
        let status = resp.status().as_u16();
        let bytes = resp.bytes().await.map_err(|_| ProcessorError::Transport)?;
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            tracing::warn!(status, code = %error_code(&body), "payment processor refused");
            Err(ProcessorError::Status { status, code: error_code(&body) })
        }
    }
}

impl Processor for SimProcessor {
    fn create_checkout_session<'a>(&'a self, req: CheckoutRequest) -> BoxFuture<'a, Result<CheckoutSession, ProcessorError>> {
        Box::pin(async move {
            let body = serde_json::to_value(&req).map_err(|_| ProcessorError::Shape)?;
            let v = self.call(Method::POST, format!("{}/v1/checkout/sessions", self.base_url), Some(body)).await?;
            serde_json::from_value(v).map_err(|_| ProcessorError::Shape)
        })
    }

    fn retrieve<'a>(&'a self, session_id: &'a str) -> BoxFuture<'a, Result<CheckoutSessionState, ProcessorError>> {
        Box::pin(async move {
            let v = self.call(Method::GET, format!("{}/v1/checkout/sessions/{session_id}", self.base_url), None).await?;
            serde_json::from_value(v).map_err(|_| ProcessorError::Shape)
        })
    }
}

// ---------------------------------------------------------------------------
// FakeHosting — in memory, with a tiny box behind the management passthrough
// ---------------------------------------------------------------------------

/// One management call the portal made through the fake (tests assert on these).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedMgmtCall {
    pub customer_id: String,
    pub method: String,
    pub path: String,
    pub body: Option<Value>,
}

/// One call the portal made to the fake site relay (tests assert on these).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedSiteCall {
    pub customer_id: String,
    pub method: String,
    /// Exactly the path the portal passed (raw, undecoded).
    pub path: String,
    pub query: Option<String>,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

/// An answer the fake site gives to the next relayed call, whatever it was. `headers` are
/// what a real site might add (`Set-Cookie`, `Location`, ...): the adapter contract drops
/// them, so they never reach the portal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CannedSiteResponse {
    pub status: u16,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
}

/// How the fake site behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FakeSiteMode {
    /// Answers.
    Up,
    /// Hosting runs without sites: `404 site_disabled`.
    Disabled,
    /// The site container does not answer: `502 site_unavailable`.
    Down,
    /// Hosting itself does not answer: a transport failure.
    Unreachable,
}

#[derive(Clone, Debug)]
struct FakeSite {
    mode: FakeSiteMode,
    status: String,
    prefs: Value,
    devices: Vec<Value>,
    next_device: u64,
    canned: VecDeque<CannedSiteResponse>,
    calls: Vec<RecordedSiteCall>,
}

impl FakeSite {
    fn new() -> Self {
        Self {
            mode: FakeSiteMode::Up,
            status: "healthy".to_owned(),
            prefs: json!({ "display_name": "", "default_device": "", "notify_new_class": true }),
            devices: Vec::new(),
            next_device: 1,
            canned: VecDeque::new(),
            calls: Vec::new(),
        }
    }
}

fn site_json(status: u16, v: Value) -> SiteResponse {
    SiteResponse { status, content_type: Some("application/json".to_owned()), body: Bytes::from(v.to_string()) }
}

fn site_err(status: u16, code: &str) -> SiteResponse {
    site_json(status, json!({ "error": code, "message": "refused" }))
}

fn site_body(status: u16, content_type: &str, body: &str) -> SiteResponse {
    SiteResponse { status, content_type: Some(content_type.to_owned()), body: Bytes::from(body.to_owned()) }
}

/// Percent-decode once; `None` on a bad escape or non-UTF-8 result.
fn decode_once(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The hosting relay's normalisation: decode once, then refuse any leftover `%`, `\`, `?`,
/// `#`, non-printable or non-ASCII character, empty segment, `.` or `..`.
fn site_segments(path: &str) -> Option<Vec<String>> {
    if path.is_empty() || path == "/" {
        return Some(Vec::new());
    }
    let decoded = decode_once(path)?;
    if !decoded.starts_with('/') || !decoded.bytes().all(|b| (0x21..0x7f).contains(&b) && !matches!(b, b'%' | b'\\' | b'?' | b'#')) {
        return None;
    }
    let segs: Vec<String> = decoded[1..].split('/').map(str::to_owned).collect();
    if segs.iter().any(|s| s.is_empty() || s == "." || s == "..") {
        return None;
    }
    Some(segs)
}

fn no_control(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

#[derive(Clone, Debug)]
struct FakeClass {
    category: String,
    egress: bool,
    capture: bool,
    first_seen: String,
    last_seen: String,
    connections: u64,
}

#[derive(Clone, Debug)]
struct FakeNotice {
    id: String,
    class: String,
    category: String,
    raised_at: String,
}

#[derive(Clone, Debug)]
struct FakeEvent {
    seq: u64,
    ts: String,
    event_type: String,
    payload: Value,
}

#[derive(Clone, Debug)]
struct FakeCustomer {
    customer_id: String,
    customer_ref: String,
    proxy: ProxySettings,
    created_at: String,
    status_calls: usize,
    purged_at: Option<String>,
    /// Secrets that live inside the container and must never reach a page.
    mgmt_token: String,
    mailbox_id: String,
    pseudonym: String,
    classes: BTreeMap<String, FakeClass>,
    notices: Vec<FakeNotice>,
    events: Vec<FakeEvent>,
    migration_keys: Vec<String>,
    /// The check code of each export, oldest first (what the importing box would show).
    verification_codes: Vec<String>,
    /// OreCart rows, oldest first, as the box serialises them.
    rows: Vec<Value>,
    /// The most rows one `?rows=true` call returns (the real box: 10 000).
    rows_cap: usize,
    site: FakeSite,
}

impl FakeCustomer {
    fn status_word(&self, sequence: &[String]) -> String {
        if self.purged_at.is_some() {
            return "purged".to_owned();
        }
        let i = self.status_calls.saturating_sub(1).min(sequence.len().saturating_sub(1));
        sequence.get(i).cloned().unwrap_or_else(|| "healthy".to_owned())
    }

    fn record(&self, reveal: bool, sequence: &[String]) -> CustomerRecord {
        let mut proxy = self.proxy.clone();
        if !reveal {
            proxy.password = None;
        }
        CustomerRecord {
            customer_id: self.customer_id.clone(),
            status: self.status_word(sequence),
            proxy,
            created_at: Some(self.created_at.clone()),
            runtime: Some("fake".to_owned()),
            purged_at: self.purged_at.clone(),
            site: SiteInfo { status: self.site.status.clone() },
        }
    }

    fn switchboard_fragment(&self) -> String {
        let mut out = String::from("<div id=\"md-switchboard\">");
        for (name, c) in &self.classes {
            let word = |b: bool| if b { "on" } else { "off" };
            out.push_str(&format!("<p data-class=\"{name}\" data-egress=\"{}\" data-capture=\"{}\">{name}</p>", word(c.egress), word(c.capture)));
        }
        out.push_str("</div>");
        out
    }

    /// The fake site: enough of `contracts/site/README.md` sections 4 and 6 to test the portal.
    fn site_call(&mut self, method: &Method, path: &str, query: Option<&str>, content_type: Option<&str>, body: &[u8]) -> SiteResponse {
        self.site.calls.push(RecordedSiteCall {
            customer_id: self.customer_id.clone(),
            method: method.to_string(),
            path: path.to_owned(),
            query: query.map(str::to_owned),
            content_type: content_type.map(str::to_owned),
            body: body.to_vec(),
        });
        if self.site.mode == FakeSiteMode::Unreachable {
            return SiteResponse { status: 0, content_type: None, body: Bytes::new() };
        }
        if let Some(c) = self.site.canned.pop_front() {
            return SiteResponse { status: c.status, content_type: c.content_type, body: Bytes::from(c.body) };
        }
        if self.purged_at.is_some() {
            return site_err(409, "customer_purged");
        }
        match self.site.mode {
            FakeSiteMode::Disabled => return site_err(404, "site_disabled"),
            FakeSiteMode::Down => return site_err(502, "site_unavailable"),
            FakeSiteMode::Up | FakeSiteMode::Unreachable => {}
        }
        let Some(segs) = site_segments(path) else { return site_err(403, "not_relayed") };
        if let Some(q) = query.filter(|q| !q.is_empty()) {
            if method != Method::GET || q.len() > 512 || !q.bytes().all(|b| b.is_ascii_alphanumeric() || b"_=&.,:%-".contains(&b)) {
                return site_err(403, "not_relayed");
            }
        }
        if body.len() > 64 * 1024 {
            return site_body(413, "text/plain; charset=utf-8", "request body too large");
        }
        let segs: Vec<&str> = segs.iter().map(String::as_str).collect();
        let parsed: Option<Value> = serde_json::from_slice(body).ok();
        match (method.as_str(), segs.as_slice()) {
            ("GET", []) => site_body(
                200,
                "text/html; charset=utf-8",
                "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"md-csrf\" content=\"__MD_CSRF__\"><title>Private site</title><script src=\"assets/site.js\"></script></head><body><main data-token=\"__MD_CSRF__\">Your private site</main></body></html>",
            ),
            ("GET", ["assets", f]) => match *f {
                "site.js" | "htmx.min.js" => site_body(200, "application/javascript", "/* fake site script */\nvar t = '__MD_CSRF__';\n"),
                "site.css" => site_body(200, "text/css", "body{margin:0}"),
                _ => site_err(404, "not_found"),
            },
            ("GET", ["api", "md", "status"]) => site_json(
                200,
                json!({ "box_reachable": true, "audit": { "ok": true, "length": self.events.len() }, "classes": self.classes.len(), "pending_notices": self.notices.len() }),
            ),
            ("GET", ["api", "md", "preferences"]) => site_json(200, self.site.prefs.clone()),
            ("PUT", ["api", "md", "preferences"]) => {
                let Some(Value::Object(patch)) = parsed else { return site_err(422, "invalid_preferences") };
                let mut next = self.site.prefs.clone();
                for (k, v) in &patch {
                    let ok = match (k.as_str(), v) {
                        ("display_name", Value::String(s)) => s.chars().count() <= 64 && no_control(s),
                        ("default_device", Value::String(s)) => matches!(s.as_str(), "iphone" | "android" | "windows" | "mac" | ""),
                        ("notify_new_class", Value::Bool(_)) => true,
                        _ => false,
                    };
                    if !ok {
                        return site_err(422, "invalid_preferences");
                    }
                    next[k] = v.clone();
                }
                self.site.prefs = next.clone();
                site_json(200, next)
            }
            ("GET", ["api", "md", "devices"]) => site_json(200, json!({ "devices": self.site.devices })),
            ("POST", ["api", "md", "devices"]) => {
                let name = parsed.as_ref().and_then(|b| b.get("name")).and_then(Value::as_str).unwrap_or("");
                let kind = parsed.as_ref().and_then(|b| b.get("kind")).and_then(Value::as_str).unwrap_or("");
                if name.is_empty() || name.chars().count() > 64 || !no_control(name) || !matches!(kind, "phone" | "tablet" | "computer" | "tv" | "other") {
                    return site_err(422, "invalid_device");
                }
                if self.site.devices.len() >= 50 {
                    return site_err(409, "too_many_devices");
                }
                let d = json!({ "id": format!("dev{}", self.site.next_device), "name": name, "kind": kind, "added_at": now_rfc3339() });
                self.site.next_device += 1;
                self.site.devices.push(d.clone());
                site_json(201, d)
            }
            ("DELETE", ["api", "md", "devices", id]) => {
                if id.is_empty() || id.len() > 32 || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
                    return site_err(422, "invalid_device_id");
                }
                let before = self.site.devices.len();
                self.site.devices.retain(|d| d["id"] != *id);
                if self.site.devices.len() == before {
                    return site_err(404, "not_found");
                }
                SiteResponse { status: 204, content_type: None, body: Bytes::new() }
            }
            ("GET", ["api", "md", "export"]) => site_json(200, json!({ "preferences": self.site.prefs, "devices": self.site.devices })),
            ("PUT", ["api", "md", "switchboard", class]) => {
                let class_ok = !class.is_empty() && class.len() <= 253 && !class.contains("..") && class.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._:-".contains(&b));
                let Some(Value::Object(patch)) = parsed else { return site_err(422, "invalid_switch") };
                if !class_ok || patch.is_empty() {
                    return site_err(422, "invalid_class");
                }
                if patch.keys().any(|k| k != "egress" && k != "capture") {
                    return site_err(422, "not_available_on_hosted");
                }
                let (status, v) = self.mgmt(&Method::PUT, &format!("v1/switchboard/{class}"), Some(Value::Object(patch)));
                site_json(status, v)
            }
            ("GET", ["ui", "switchboard"]) => site_body(200, "text/html; charset=utf-8", &self.switchboard_fragment()),
            ("PUT", ["ui", "switchboard", class]) => {
                let form = String::from_utf8_lossy(body).into_owned();
                let field = |k: &str| form.split('&').find_map(|kv| kv.strip_prefix(&format!("{k}=")).map(str::to_owned)).unwrap_or_default();
                let (switch, value) = (field("switch"), field("value"));
                if matches!(switch.as_str(), "egress" | "capture") && matches!(value.as_str(), "on" | "off") {
                    let _ = self.mgmt(&Method::PUT, &format!("v1/switchboard/{class}"), Some(json!({ switch: value == "on" })));
                }
                site_body(200, "text/html; charset=utf-8", &self.switchboard_fragment())
            }
            _ => site_err(403, "not_relayed"),
        }
    }

    fn append(&mut self, event_type: &str, payload: Value) -> u64 {
        let seq = self.events.len() as u64 + 1;
        self.events.push(FakeEvent { seq, ts: now_rfc3339(), event_type: event_type.to_owned(), payload });
        seq
    }

    fn row(class: &str, host: &str, port: u16, up: u64, down: u64) -> Value {
        let now = now_rfc3339();
        json!({ "ts_start": now, "ts_end": now, "dst_host": host, "dst_port": port, "bytes_up": up, "bytes_down": down, "protocol": "connect", "class": class, "schema_version": 1 })
    }

    /// The audit chain as the box serves it: ascending, each hash over the previous one.
    fn chain(&self) -> Vec<Value> {
        let mut prev = "0".repeat(64);
        let mut out = Vec::new();
        for e in &self.events {
            let hash = md_core::pq::sha3_256_hex(format!("{prev}{}{}{}{}", e.seq, e.ts, e.event_type, e.payload).as_bytes());
            out.push(json!({ "seq": e.seq, "ts": e.ts, "event_type": e.event_type, "payload": e.payload, "prev_hash": prev, "hash": hash }));
            prev = hash;
        }
        out
    }

    fn class_json(name: &str, c: &FakeClass) -> Value {
        json!({
            "class": name,
            "category": c.category,
            "egress": c.egress,
            "capture": c.capture,
            "refine_and_sell": false,
            "first_seen": c.first_seen,
            "last_seen": c.last_seen,
        })
    }

    fn switches(c: &FakeClass) -> Value {
        json!({ "egress": c.egress, "capture": c.capture, "refine_and_sell": false })
    }

    fn apply(&mut self, class: &str, egress: Option<bool>, capture: Option<bool>, event_type: &str, extra: Value) -> Result<Value, (u16, &'static str)> {
        let Some(c) = self.classes.get(class).cloned() else { return Err((400, "unknown_class")) };
        let before = Self::switches(&c);
        let mut after = c.clone();
        if let Some(e) = egress {
            after.egress = e;
        }
        if let Some(cp) = capture {
            after.capture = cp;
        }
        let changed = after.egress != c.egress || after.capture != c.capture;
        let mut resolved = Vec::new();
        let mut audit_seq = None;
        if changed {
            self.classes.insert(class.to_owned(), after.clone());
            let turned_on = (after.egress && !c.egress) || (after.capture && !c.capture);
            if turned_on {
                self.notices.retain(|n| {
                    if n.class == class {
                        resolved.push(n.id.clone());
                        false
                    } else {
                        true
                    }
                });
            }
            let mut payload = json!({ "class": class, "before": before, "after": Self::switches(&after), "egress": after.egress, "capture": after.capture });
            if let Value::Object(extra) = extra {
                if let Value::Object(p) = &mut payload {
                    p.extend(extra);
                }
            }
            audit_seq = Some(self.append(event_type, payload));
        }
        let mut v = Self::class_json(class, &after);
        v["changed"] = json!(changed);
        v["audit_seq"] = json!(audit_seq);
        v["resolved_notices"] = json!(resolved);
        v["consent"] = Value::Null;
        Ok(v)
    }

    fn mgmt(&mut self, method: &Method, path: &str, body: Option<Value>) -> (u16, Value) {
        let path = path.trim_start_matches('/');
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let segs: Vec<&str> = path.split('/').collect();
        let err = |status: u16, code: &str| (status, json!({ "error": code, "message": "refused" }));
        match (method.as_str(), segs.as_slice()) {
            ("GET", ["healthz"]) => (200, json!({ "status": "ok", "service": "md-localdefender", "version": "fake" })),
            ("GET", ["v1", "identity"]) => (200, json!({ "pseudonym": self.pseudonym, "mailbox_id": self.mailbox_id })),
            ("GET", ["v1", "switchboard"]) => {
                let map: serde_json::Map<String, Value> = self
                    .classes
                    .iter()
                    .map(|(k, c)| {
                        let mut v = Self::class_json(k, c);
                        if let Value::Object(o) = &mut v {
                            o.remove("class");
                        }
                        (k.clone(), v)
                    })
                    .collect();
                (200, Value::Object(map))
            }
            ("PUT", ["v1", "switchboard", class]) => {
                let Some(b) = body else { return err(400, "empty_patch") };
                if b.get("refine_and_sell").and_then(Value::as_bool) == Some(true) {
                    return err(422, "tier0_never_sells");
                }
                let egress = b.get("egress").and_then(Value::as_bool);
                let capture = b.get("capture").and_then(Value::as_bool);
                if egress.is_none() && capture.is_none() {
                    return err(400, "empty_patch");
                }
                match self.apply(class, egress, capture, "switch.changed", json!({ "source": "switchboard" })) {
                    Ok(v) => (200, v),
                    Err((s, c)) => err(s, c),
                }
            }
            ("GET", ["v1", "notices"]) => {
                let v: Vec<Value> = self
                    .notices
                    .iter()
                    .map(|n| json!({ "id": n.id, "class": n.class, "category": n.category, "raised_at": n.raised_at, "actions": ["enable_egress", "enable_capture"] }))
                    .collect();
                (200, Value::Array(v))
            }
            ("POST", ["v1", "notices", id, action]) => {
                let Some(n) = self.notices.iter().find(|n| n.id == *id).cloned() else { return err(404, "unknown_notice") };
                let (egress, capture) = match *action {
                    "enable_egress" => (Some(true), None),
                    "enable_capture" => (None, Some(true)),
                    _ => return err(400, "unknown_action"),
                };
                match self.apply(&n.class, egress, capture, "switch.changed", json!({ "source": "notice" })) {
                    Ok(mut v) => {
                        v["notice_id"] = json!(id);
                        (200, v)
                    }
                    Err((s, c)) => err(s, c),
                }
            }
            ("GET", ["v1", "activity"]) => {
                let limit = query
                    .split('&')
                    .find_map(|kv| kv.strip_prefix("limit=").and_then(|n| n.parse::<usize>().ok()))
                    .unwrap_or(50);
                let v: Vec<Value> = self
                    .events
                    .iter()
                    .rev()
                    .take(limit)
                    .map(|e| json!({ "seq": e.seq, "ts": e.ts, "event_type": e.event_type, "payload": e.payload, "prev_hash": "0", "hash": "0" }))
                    .collect();
                (200, Value::Array(v))
            }
            ("GET", ["v1", "audit", "events"]) => {
                let num = |key: &str| query.split('&').find_map(|kv| kv.strip_prefix(key).and_then(|n| n.parse::<usize>().ok()));
                let from = num("from=").unwrap_or(1).max(1);
                let limit = num("limit=").unwrap_or(100).clamp(1, 1000);
                let v: Vec<Value> = self.chain().into_iter().filter(|e| e["seq"].as_u64().unwrap_or(0) as usize >= from).take(limit).collect();
                (200, Value::Array(v))
            }
            ("GET", ["v1", "audit", "verify"]) => (200, json!({ "ok": true, "length": self.events.len() })),
            ("POST", ["v1", "activity", seq, "undo"]) => {
                let Ok(seq) = seq.parse::<u64>() else { return err(400, "bad_seq") };
                let Some(ev) = self.events.iter().find(|e| e.seq == seq).cloned() else { return err(404, "unknown_event") };
                if ev.event_type != "switch.changed" {
                    return err(409, "not_undoable");
                }
                let class = ev.payload["class"].as_str().unwrap_or("").to_owned();
                let before = &ev.payload["before"];
                match self.apply(&class, before["egress"].as_bool(), before["capture"].as_bool(), "undo", json!({ "undone_seq": seq })) {
                    Ok(mut v) => {
                        v["undone_seq"] = json!(seq);
                        (200, v)
                    }
                    Err((s, c)) => err(s, c),
                }
            }
            ("GET", ["v1", "orecart", "summary"]) => {
                let map: serde_json::Map<String, Value> = self
                    .classes
                    .iter()
                    .filter(|(_, c)| c.connections > 0)
                    .map(|(k, c)| {
                        (k.clone(), json!({ "connections": c.connections, "bytes_up": 1200 * c.connections, "bytes_down": 8800 * c.connections, "first_seen": c.first_seen, "last_seen": c.last_seen }))
                    })
                    .collect();
                if query.split('&').any(|kv| kv == "rows=true") {
                    let limit = query.split('&').find_map(|kv| kv.strip_prefix("limit=").and_then(|n| n.parse::<usize>().ok())).unwrap_or(500).clamp(1, self.rows_cap);
                    let rows: Vec<Value> = self.rows.iter().rev().take(limit).cloned().collect();
                    return (200, json!({ "classes": Value::Object(map), "rows": rows }));
                }
                (200, Value::Object(map))
            }
            ("GET", ["v1", "education", "tracker-view"]) => {
                let map: serde_json::Map<String, Value> = self
                    .classes
                    .iter()
                    .filter(|(_, c)| c.connections > 0)
                    .map(|(k, c)| {
                        let mut hours = vec![0u64; 24];
                        hours[9] = c.connections;
                        (k.clone(), json!({ "category": c.category, "destinations": [format!("cdn.{k}")], "connection_count": c.connections, "bytes": { "up": 1200 * c.connections, "down": 8800 * c.connections }, "first_seen": c.first_seen, "last_seen": c.last_seen, "hours_of_day": hours }))
                    })
                    .collect();
                (200, Value::Object(map))
            }
            ("GET", ["v1", "education", "lessons"]) => (
                200,
                json!({
                    "lessons_version": 1,
                    "lessons": [
                        { "id": 1, "title": "Where your data sits decides who can ask for it", "body": "Data on a company's server can be obtained from that company; data on a device in your home generally needs a warrant. (Fake lesson text.)", "rulings": ["R5"], "counsel_review": "pending" },
                        { "id": 2, "title": "What connection metadata reveals", "body": "Which host, when, how long, how many bytes. (Fake lesson text.)", "rulings": ["R21"], "counsel_review": "pending" }
                    ]
                }),
            ),
            ("POST", ["v1", "education", "ask"]) => {
                let question = body.as_ref().and_then(|b| b.get("question")).and_then(Value::as_str).unwrap_or("").to_owned();
                if question.trim().is_empty() {
                    return err(400, "empty_question");
                }
                let classes: Vec<String> = self.classes.keys().cloned().collect();
                (200, json!({ "answer": format!("Canned answer (fake box) to: {question}"), "model": "md-canned-1", "classes_seen": classes }))
            }
            _ => err(404, "not_found"),
        }
    }
}

struct FakeHostingInner {
    customers: HashMap<String, FakeCustomer>,
    mgmt_calls: Vec<RecordedMgmtCall>,
    purged: Vec<String>,
    exports: usize,
    next_port: u16,
    /// Every management call fails as if the box did not answer.
    down: bool,
    /// New customers are refused with this status and code (`409 at_capacity`, `503 no_ports`).
    provision_refusal: Option<(u16, String)>,
}

/// In-memory stand-in for the hosting controller, with a tiny box per customer behind the
/// management passthrough (switchboard, notices, activity with undo, tracker view, lessons,
/// ask, orecart summary) and an export / purge that behave like the real ones.
pub struct FakeHosting {
    inner: Mutex<FakeHostingInner>,
    host: String,
    status_sequence: Vec<String>,
}

impl fmt::Debug for FakeHosting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FakeHosting").field("host", &self.host).finish()
    }
}

impl Default for FakeHosting {
    fn default() -> Self {
        Self::new()
    }
}

fn random_b64url(n: usize) -> String {
    let bytes = md_core::pq::random_bytes::<32>().unwrap_or([7u8; 32]);
    B64URL.encode(&bytes[..n.min(32)])
}

impl FakeHosting {
    /// A fake whose containers are `healthy` from the first status call.
    pub fn new() -> Self {
        Self::with_status_sequence(&["healthy"])
    }

    /// A fake whose status answers follow `sequence` on successive calls (the last repeats).
    pub fn with_status_sequence(sequence: &[&str]) -> Self {
        Self {
            inner: Mutex::new(FakeHostingInner { customers: HashMap::new(), mgmt_calls: Vec::new(), purged: Vec::new(), exports: 0, next_port: 20000, down: false, provision_refusal: None }),
            host: "localhost".to_owned(),
            status_sequence: sequence.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, FakeHostingInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Hosting's customer id for a `customer_ref` (the portal user id), if provisioned.
    pub fn customer_id_for_ref(&self, customer_ref: &str) -> Option<String> {
        self.lock().customers.values().find(|c| c.customer_ref == customer_ref).map(|c| c.customer_id.clone())
    }

    /// Every provisioned customer id, in provisioning order of the port.
    pub fn provisioned(&self) -> Vec<String> {
        let g = self.lock();
        let mut v: Vec<&FakeCustomer> = g.customers.values().collect();
        v.sort_by_key(|c| c.proxy.port);
        v.iter().map(|c| c.customer_id.clone()).collect()
    }

    /// The proxy password hosting generated for a customer (tests check it is shown once).
    pub fn password_of(&self, customer_id: &str) -> Option<String> {
        self.lock().customers.get(customer_id).and_then(|c| c.proxy.password.clone())
    }

    /// Strings that must never appear in a rendered page: every management token,
    /// mailbox id and pseudonym of every customer, and every migration key issued.
    pub fn secrets(&self) -> Vec<String> {
        let g = self.lock();
        let mut out = Vec::new();
        for c in g.customers.values() {
            out.push(c.mgmt_token.clone());
            out.push(c.mailbox_id.clone());
            out.push(c.pseudonym.clone());
            out.extend(c.migration_keys.iter().cloned());
        }
        out
    }

    /// Migration keys issued so far (tests: shown once, stored nowhere).
    pub fn migration_keys(&self) -> Vec<String> {
        self.lock().customers.values().flat_map(|c| c.migration_keys.iter().cloned()).collect()
    }

    /// Management calls made so far.
    /// The check code of every export so far, oldest first: what the customer's LocalDefender
    /// would show after importing that export.
    pub fn verification_codes(&self) -> Vec<String> {
        self.lock().customers.values().flat_map(|c| c.verification_codes.iter().cloned()).collect()
    }

    pub fn mgmt_calls(&self) -> Vec<RecordedMgmtCall> {
        self.lock().mgmt_calls.clone()
    }

    /// Customer ids purged so far, in order.
    pub fn purged(&self) -> Vec<String> {
        self.lock().purged.clone()
    }

    /// Number of exports served.
    pub fn exports(&self) -> usize {
        self.lock().exports
    }

    /// Make the customer's box see a class: a switchboard entry (all off), a notice, a
    /// `notice.raised` event and `connections` OreCart connections.
    pub fn seed_class(&self, customer_id: &str, class: &str, category: &str, connections: u64) {
        let mut g = self.lock();
        let Some(c) = g.customers.get_mut(customer_id) else { return };
        let now = now_rfc3339();
        c.classes.insert(
            class.to_owned(),
            FakeClass { category: category.to_owned(), egress: false, capture: false, first_seen: now.clone(), last_seen: now.clone(), connections },
        );
        let notice = FakeNotice { id: uuid::Uuid::new_v4().to_string(), class: class.to_owned(), category: category.to_owned(), raised_at: now };
        c.append(
            "notice.raised",
            json!({ "notice_id": notice.id, "class": class, "category": category, "actions": ["enable_egress", "enable_capture"], "switches": { "egress": false, "capture": false, "refine_and_sell": false } }),
        );
        c.notices.push(notice);
        for _ in 0..connections {
            let row = FakeCustomer::row(class, &format!("cdn.{class}"), 443, 1200, 8800);
            c.rows.push(row);
        }
    }

    /// Add one OreCart row to a class (the class is created if the box has not seen it);
    /// the class's connection count goes up by one.
    pub fn seed_connection(&self, customer_id: &str, class: &str, host: &str, port: u16, bytes_up: u64, bytes_down: u64) {
        let exists = self.lock().customers.get(customer_id).is_some_and(|c| c.classes.contains_key(class));
        if !exists {
            self.seed_class(customer_id, class, "other", 0);
        }
        let mut g = self.lock();
        let Some(c) = g.customers.get_mut(customer_id) else { return };
        if let Some(cl) = c.classes.get_mut(class) {
            cl.connections += 1;
        }
        c.rows.push(FakeCustomer::row(class, host, port, bytes_up, bytes_down));
    }

    /// Append an arbitrary event to the box's audit chain (tests: paging, payload fields).
    pub fn seed_event(&self, customer_id: &str, event_type: &str, payload: Value) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.append(event_type, payload);
        }
    }

    /// Change how many rows one `?rows=true` call returns (default 10 000, like the box).
    pub fn set_rows_cap(&self, customer_id: &str, cap: usize) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.rows_cap = cap.max(1);
        }
    }

    /// Refuse new customers with `status` and `code` (an existing `customer_ref` is still
    /// answered, like the real hosting); `None` accepts again.
    pub fn set_provision_refusal(&self, refusal: Option<(u16, &str)>) {
        self.lock().provision_refusal = refusal.map(|(s, c)| (s, c.to_owned()));
    }

    /// Make every management call fail as if the box did not answer (or answer again).
    pub fn set_box_down(&self, down: bool) {
        self.lock().down = down;
    }

    /// The box's audit events of a customer as `(seq, event_type)` (tests: `hosting.purge` last).
    pub fn events_of(&self, customer_id: &str) -> Vec<(u64, String)> {
        self.lock().customers.get(customer_id).map(|c| c.events.iter().map(|e| (e.seq, e.event_type.clone())).collect()).unwrap_or_default()
    }

    /// Whether a class's gate is on inside the fake box.
    pub fn gate(&self, customer_id: &str, class: &str, gate: &str) -> Option<bool> {
        let g = self.lock();
        let c = g.customers.get(customer_id)?.classes.get(class)?;
        match gate {
            "egress" => Some(c.egress),
            "capture" => Some(c.capture),
            _ => None,
        }
    }

    /// Every call the portal made to this customer's fake site, in order.
    pub fn site_calls(&self, customer_id: &str) -> Vec<RecordedSiteCall> {
        self.lock().customers.get(customer_id).map(|c| c.site.calls.clone()).unwrap_or_default()
    }

    /// Set the `site.status` word hosting reports for this customer (`absent` = no site).
    pub fn set_site_status(&self, customer_id: &str, status: &str) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.site.status = status.to_owned();
        }
    }

    /// Hosting without sites for this customer: the relay answers `404 site_disabled` and the
    /// status says `absent` (or `healthy` again when switched back).
    pub fn set_site_disabled(&self, customer_id: &str, disabled: bool) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.site.mode = if disabled { FakeSiteMode::Disabled } else { FakeSiteMode::Up };
            c.site.status = if disabled { "absent" } else { "healthy" }.to_owned();
        }
    }

    /// The site container does not answer: the relay answers `502 site_unavailable`.
    pub fn set_site_down(&self, customer_id: &str, down: bool) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.site.mode = if down { FakeSiteMode::Down } else { FakeSiteMode::Up };
        }
    }

    /// Hosting does not answer the site relay at all (a transport failure).
    pub fn set_site_unreachable(&self, customer_id: &str, unreachable: bool) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.site.mode = if unreachable { FakeSiteMode::Unreachable } else { FakeSiteMode::Up };
        }
    }

    /// Queue an answer for the next site call (any path), consumed once.
    pub fn queue_site_response(&self, customer_id: &str, response: CannedSiteResponse) {
        if let Some(c) = self.lock().customers.get_mut(customer_id) {
            c.site.canned.push_back(response);
        }
    }

    /// Merge keys into the site's stored preferences.
    pub fn seed_site_preferences(&self, customer_id: &str, prefs: Value) {
        if let (Some(c), Value::Object(p)) = (self.lock().customers.get_mut(customer_id), prefs) {
            for (k, v) in p {
                c.site.prefs[k] = v;
            }
        }
    }

    /// Add a device to the site's store; returns its id.
    pub fn seed_site_device(&self, customer_id: &str, name: &str, kind: &str) -> String {
        let mut g = self.lock();
        let Some(c) = g.customers.get_mut(customer_id) else { return String::new() };
        let id = format!("dev{}", c.site.next_device);
        c.site.next_device += 1;
        c.site.devices.push(json!({ "id": id, "name": name, "kind": kind, "added_at": now_rfc3339() }));
        id
    }

    /// The site's stored preferences.
    pub fn site_preferences(&self, customer_id: &str) -> Value {
        self.lock().customers.get(customer_id).map(|c| c.site.prefs.clone()).unwrap_or(Value::Null)
    }

    /// The site's stored devices.
    pub fn site_devices(&self, customer_id: &str) -> Vec<Value> {
        self.lock().customers.get(customer_id).map(|c| c.site.devices.clone()).unwrap_or_default()
    }

    /// Ids of the pending notices of a customer.
    pub fn notice_ids(&self, customer_id: &str) -> Vec<String> {
        self.lock().customers.get(customer_id).map(|c| c.notices.iter().map(|n| n.id.clone()).collect()).unwrap_or_default()
    }
}

impl Hosting for FakeHosting {
    fn provision<'a>(&'a self, customer_ref: &'a str) -> BoxFuture<'a, Result<CustomerRecord, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            if let Some(c) = g.customers.values_mut().find(|c| c.customer_ref == customer_ref) {
                c.status_calls += 1;
                return Ok(c.record(true, &self.status_sequence));
            }
            if let Some((status, code)) = g.provision_refusal.clone() {
                return Err(HostingError::Status { status, code });
            }
            let customer_id = uuid::Uuid::new_v4().to_string();
            let port = g.next_port;
            g.next_port += 1;
            let username = format!("md-{}", &hex::encode(md_core::pq::random_bytes::<4>().unwrap_or([1, 2, 3, 4]))[..8]);
            let customer = FakeCustomer {
                customer_id: customer_id.clone(),
                customer_ref: customer_ref.to_owned(),
                proxy: ProxySettings { host: self.host.clone(), port, username, password: Some(format!("PW{}", random_b64url(24))) },
                created_at: now_rfc3339(),
                status_calls: 1,
                purged_at: None,
                mgmt_token: format!("MGMTTOKEN{}", random_b64url(32)),
                mailbox_id: format!("MAILBOX{}", uuid::Uuid::new_v4()),
                pseudonym: format!("PSEUDONYM{}", random_b64url(16)),
                classes: BTreeMap::new(),
                notices: Vec::new(),
                events: Vec::new(),
                migration_keys: Vec::new(),
                verification_codes: Vec::new(),
                rows: Vec::new(),
                rows_cap: 10_000,
                site: FakeSite::new(),
            };
            let rec = customer.record(true, &self.status_sequence);
            g.customers.insert(customer_id, customer);
            Ok(rec)
        })
    }

    fn status<'a>(&'a self, customer_id: &'a str, reveal: bool) -> BoxFuture<'a, Result<CustomerRecord, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            let c = g.customers.get_mut(customer_id).ok_or(HostingError::Status { status: 404, code: "not_found".to_owned() })?;
            c.status_calls += 1;
            Ok(c.record(reveal, &self.status_sequence))
        })
    }

    fn mgmt<'a>(&'a self, customer_id: &'a str, method: Method, path: &'a str, body: Option<Value>) -> BoxFuture<'a, Result<MgmtResponse, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            g.mgmt_calls.push(RecordedMgmtCall { customer_id: customer_id.to_owned(), method: method.to_string(), path: path.trim_start_matches('/').to_owned(), body: body.clone() });
            if g.down {
                return Err(HostingError::Transport);
            }
            let c = g.customers.get_mut(customer_id).ok_or(HostingError::Status { status: 404, code: "not_found".to_owned() })?;
            if c.purged_at.is_some() {
                return Err(HostingError::Status { status: 409, code: "purged".to_owned() });
            }
            let (status, body) = c.mgmt(&method, path, body);
            Ok(MgmtResponse { status, body })
        })
    }

    fn export<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<Value, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            g.exports += 1;
            let c = g.customers.get_mut(customer_id).ok_or(HostingError::Status { status: 404, code: "not_found".to_owned() })?;
            if c.purged_at.is_some() {
                return Err(HostingError::Status { status: 409, code: "purged".to_owned() });
            }
            let key = base64::engine::general_purpose::STANDARD.encode(md_core::pq::random_bytes::<32>().unwrap_or([9u8; 32]));
            c.migration_keys.push(key.clone());
            let bundle_id = format!("bundle-{}", uuid::Uuid::new_v4());
            let ct = base64::engine::general_purpose::STANDARD.encode(md_core::pq::random_bytes::<32>().unwrap_or([3u8; 32]));
            c.append("bundle.exported", json!({ "bundle_id": bundle_id, "chain_length": c.events.len() + 1 }));
            // A check code in the box's format (12 Crockford characters in three groups).
            const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
            let raw = md_core::pq::random_bytes::<12>().unwrap_or([7u8; 12]);
            let mut code = String::new();
            for (i, b) in raw.iter().enumerate() {
                if i > 0 && i % 4 == 0 {
                    code.push('-');
                }
                code.push(char::from(ALPHABET[usize::from(b & 0x1f)]));
            }
            c.verification_codes.push(code.clone());
            let connections: u64 = c.classes.values().map(|k| k.connections).sum();
            Ok(json!({
                "bundle_id": bundle_id,
                "migration_key": key,
                "bundle": { "alg": "AES-256-GCM", "nonce": "AAAAAAAAAAAAAAAA", "ct": ct },
                "size_bytes": 4096,
                "verification": { "code": code, "connections": connections, "classes": c.classes.len(), "chain_length": c.events.len() }
            }))
        })
    }

    fn site<'a>(
        &'a self,
        customer_id: &'a str,
        method: Method,
        path: &'a str,
        query: Option<&'a str>,
        content_type: Option<&'a str>,
        body: Bytes,
    ) -> BoxFuture<'a, Result<SiteResponse, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            let Some(c) = g.customers.get_mut(customer_id) else { return Ok(site_err(404, "not_found")) };
            let r = c.site_call(&method, path, query, content_type, &body);
            // Status 0 is the private marker of "hosting did not answer".
            if r.status == 0 {
                return Err(HostingError::Transport);
            }
            Ok(r)
        })
    }

    /// Reads the word without counting as a status call (the status sequence belongs to
    /// the container's own status).
    fn site_status<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<String, HostingError>> {
        Box::pin(async move {
            let g = self.lock();
            let c = g.customers.get(customer_id).ok_or(HostingError::Status { status: 404, code: "not_found".to_owned() })?;
            Ok(c.site.status.clone())
        })
    }

    fn purge<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<PurgeOutcome, HostingError>> {
        Box::pin(async move {
            let mut g = self.lock();
            let Some(c) = g.customers.get_mut(customer_id) else {
                return Err(HostingError::Status { status: 404, code: "not_found".to_owned() });
            };
            if c.purged_at.is_none() {
                let n = c.classes.len();
                for cl in c.classes.values_mut() {
                    cl.egress = false;
                    cl.capture = false;
                }
                c.append("hosting.purge", json!({ "orecart_rows_deleted": 0, "outbox_messages_deleted": 0, "classes_switched_off": n }));
                c.purged_at = Some(now_rfc3339());
            }
            let purged_at = c.purged_at.clone().unwrap_or_default();
            g.purged.push(customer_id.to_owned());
            Ok(PurgeOutcome { status: "purged".to_owned(), purged_at })
        })
    }
}

// ---------------------------------------------------------------------------
// FakeProcessor
// ---------------------------------------------------------------------------

struct FakeProcessorInner {
    sessions: HashMap<String, CheckoutSessionState>,
    created: Vec<CheckoutRequest>,
}

/// In-memory stand-in for the payment processor: sessions open until a test marks them
/// paid or cancelled.
pub struct FakeProcessor {
    inner: Mutex<FakeProcessorInner>,
    /// Where the fake "hosted checkout page" would be.
    pub base_url: String,
}

impl fmt::Debug for FakeProcessor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FakeProcessor").field("base_url", &self.base_url).finish()
    }
}

impl Default for FakeProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeProcessor {
    /// A fresh fake.
    pub fn new() -> Self {
        Self { inner: Mutex::new(FakeProcessorInner { sessions: HashMap::new(), created: Vec::new() }), base_url: "http://payments.test".to_owned() }
    }

    fn lock(&self) -> MutexGuard<'_, FakeProcessorInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Every create request received.
    pub fn created(&self) -> Vec<CheckoutRequest> {
        self.lock().created.clone()
    }

    /// Mark a session paid; returns its payment reference.
    pub fn mark_paid(&self, session_id: &str) -> Option<String> {
        let mut g = self.lock();
        let s = g.sessions.get_mut(session_id)?;
        s.status = "paid".to_owned();
        let r = format!("pay_fake_{}", uuid::Uuid::new_v4());
        s.payment_ref = Some(r.clone());
        Some(r)
    }

    /// Mark a session cancelled.
    pub fn mark_cancelled(&self, session_id: &str) {
        if let Some(s) = self.lock().sessions.get_mut(session_id) {
            s.status = "cancelled".to_owned();
        }
    }

    /// A session as the fake holds it.
    pub fn session(&self, session_id: &str) -> Option<CheckoutSessionState> {
        self.lock().sessions.get(session_id).cloned()
    }
}

impl Processor for FakeProcessor {
    fn create_checkout_session<'a>(&'a self, req: CheckoutRequest) -> BoxFuture<'a, Result<CheckoutSession, ProcessorError>> {
        Box::pin(async move {
            let id = format!("cs_fake_{}", uuid::Uuid::new_v4());
            let mut g = self.lock();
            g.sessions.insert(
                id.clone(),
                CheckoutSessionState {
                    id: id.clone(),
                    status: "open".to_owned(),
                    payment_ref: None,
                    amount_cents: req.amount_cents,
                    currency: req.currency.clone(),
                    plan_code: req.plan_code,
                    customer_ref: req.customer_ref.clone(),
                },
            );
            g.created.push(req);
            Ok(CheckoutSession { id: id.clone(), url: format!("{}/checkout/{id}", self.base_url), status: "open".to_owned() })
        })
    }

    fn retrieve<'a>(&'a self, session_id: &'a str) -> BoxFuture<'a, Result<CheckoutSessionState, ProcessorError>> {
        Box::pin(async move { self.lock().sessions.get(session_id).cloned().ok_or(ProcessorError::Status { status: 404, code: "not_found".to_owned() }) })
    }
}

/// Convenience: `Arc<dyn Hosting>` from a concrete fake.
pub fn arc_hosting<H: Hosting>(h: H) -> Arc<dyn Hosting> {
    Arc::new(h)
}

/// Convenience: `Arc<dyn Processor>` from a concrete fake.
pub fn arc_processor<P: Processor>(p: P) -> Arc<dyn Processor> {
    Arc::new(p)
}
