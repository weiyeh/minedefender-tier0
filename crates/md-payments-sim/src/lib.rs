//! `md-payments-sim` — a Stripe-Checkout-shaped payment processor **simulator** for
//! MineDefender Phase 1 (R116; stand-in A-11: "payments go through a processor adapter with
//! a simulated, Stripe-Checkout-shaped processor (R36 card first; no real keys here)").
//!
//! No money moves. There is no card data anywhere (hard rule 4): the "Pay" button on the
//! hosted checkout page simply marks the session paid, signs a webhook with
//! HMAC-SHA3-256 (R27; [`hmac`]) and sends it to the portal, then redirects the browser to
//! the portal's `success_url`. Prices are placeholders (Q118); the simulator shows whatever
//! amount the portal asked for.
//!
//! Contract: `contracts/payments/openapi.yaml`. Store: in memory (dev simulator).
//! Library API in the house style: [`Config`] / [`Config::from_env`], [`AppState`],
//! [`router`], [`serve`].

pub mod hmac;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-payments-sim";
/// Prefix of every checkout session id.
pub const SESSION_ID_PREFIX: &str = "cs_sim_";
/// Prefix of every payment reference.
pub const PAYMENT_REF_PREFIX: &str = "pay_sim_";
/// The webhook event type the simulator emits.
pub const EVENT_CHECKOUT_COMPLETED: &str = "checkout.session.completed";
/// Header carrying the hex HMAC-SHA3-256 of the raw webhook body.
pub const SIGNATURE_HEADER: &str = "x-md-signature";
/// Attempts at delivering a webhook: one plus three retries (BRIEF2 §3 "retry 3× on failure").
pub const WEBHOOK_ATTEMPTS: u32 = 4;
/// Largest request body accepted.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

/// Every `MD_*` environment variable of the simulator as a field, with defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `MD_BIND`, default `0.0.0.0:8103`.
    pub bind: String,
    /// `MD_PUBLIC_URL`, what the browser uses to reach the checkout page, default
    /// `http://localhost:8103`.
    pub public_url: String,
    /// `MD_PORTAL_WEBHOOK_URL`, where `checkout.session.completed` is POSTed; empty = no webhook.
    pub portal_webhook_url: String,
    /// `MD_PAYMENTS_WEBHOOK_SECRET`, the HMAC key shared with the portal.
    pub webhook_secret: String,
    /// `MD_API_KEY`, bearer for `/v1/*`; empty = the API is closed (every call 401).
    pub api_key: String,
    /// Delay before the first retry of a failed webhook delivery, doubled each time.
    /// Not read from the environment (tests shorten it).
    pub webhook_retry_backoff: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8103".to_owned(),
            public_url: "http://localhost:8103".to_owned(),
            portal_webhook_url: String::new(),
            webhook_secret: String::new(),
            api_key: String::new(),
            webhook_retry_backoff: Duration::from_millis(250),
        }
    }
}

impl Config {
    /// Read the configuration from the `MD_*` environment, falling back to the defaults.
    pub fn from_env() -> Self {
        let d = Self::default();
        let var = |name: &str, default: String| std::env::var(name).unwrap_or(default);
        Self {
            bind: var("MD_BIND", d.bind),
            public_url: var("MD_PUBLIC_URL", d.public_url).trim_end_matches('/').to_owned(),
            portal_webhook_url: var("MD_PORTAL_WEBHOOK_URL", d.portal_webhook_url),
            webhook_secret: var("MD_PAYMENTS_WEBHOOK_SECRET", d.webhook_secret),
            api_key: var("MD_API_KEY", d.api_key),
            webhook_retry_backoff: d.webhook_retry_backoff,
        }
    }
}

/// Lifecycle of a checkout session (the Stripe-shaped `status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    /// Created, not yet paid or cancelled.
    Open,
    /// "Pay (simulated)" was pressed.
    Paid,
    /// "Cancel" was pressed.
    Cancelled,
}

impl SessionStatus {
    /// The wire word.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Paid => "paid",
            Self::Cancelled => "cancelled",
        }
    }
}

/// The body of `POST /v1/checkout/sessions` (closed schema; nothing echoed on error).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateSessionRequest {
    /// Amount in minor units (placeholder prices, Q118).
    pub amount_cents: u64,
    /// ISO 4217 code, three letters.
    pub currency: String,
    /// The portal's plan code (0 Hosted, 1 LocalDefender, 2 LocalDefender Plus).
    pub plan_code: u32,
    /// The portal's opaque customer reference (never shown as anything but a reference).
    pub customer_ref: String,
    /// Where the browser goes after paying; `?session_id=<id>` is appended.
    pub success_url: String,
    /// Where the browser goes after cancelling.
    pub cancel_url: String,
}

/// One checkout session as the simulator holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Session {
    /// `cs_sim_<uuid>`.
    pub id: String,
    /// Lifecycle.
    pub status: SessionStatus,
    /// `pay_sim_<uuid>` once paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_ref: Option<String>,
    pub amount_cents: u64,
    pub currency: String,
    pub plan_code: u32,
    pub customer_ref: String,
    #[serde(skip)]
    pub success_url: String,
    #[serde(skip)]
    pub cancel_url: String,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// Delivery attempts made for the webhook (observability; 0 until paid).
    pub webhook_attempts: u32,
    /// Whether the portal acknowledged the webhook with a 2xx.
    pub webhook_delivered: bool,
}

/// The webhook payload (`type: checkout.session.completed`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub session_id: String,
    pub payment_ref: String,
    pub amount_cents: u64,
    pub currency: String,
    pub customer_ref: String,
    pub plan_code: u32,
}

struct Inner {
    cfg: Config,
    sessions: Mutex<HashMap<String, Session>>,
    client: reqwest::Client,
}

/// Shared state: the configuration, the in-memory sessions and an HTTP client for the
/// webhook. Cheap to clone (Arc).
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("bind", &self.0.cfg.bind).field("public_url", &self.0.cfg.public_url).finish()
    }
}

impl AppState {
    /// Fresh state for `cfg`.
    pub fn new(cfg: Config) -> Self {
        if cfg.api_key.is_empty() {
            tracing::warn!("MD_API_KEY is empty: every /v1 call will be refused");
        }
        if cfg.portal_webhook_url.is_empty() {
            tracing::warn!("MD_PORTAL_WEBHOOK_URL is empty: no webhook will be sent");
        }
        // `no_proxy()` (QA2 F3): the signed webhook never travels through an `HTTP(S)_PROXY`.
        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self(Arc::new(Inner { cfg, sessions: Mutex::new(HashMap::new()), client }))
    }

    /// The configuration.
    pub fn config(&self) -> &Config {
        &self.0.cfg
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<String, Session>> {
        // A poisoned lock only means another request panicked mid-update; the map is
        // still usable for a dev simulator.
        self.0.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A copy of a session, if it exists.
    pub fn session(&self, id: &str) -> Option<Session> {
        self.sessions().get(id).cloned()
    }

    /// Number of sessions held.
    pub fn session_count(&self) -> usize {
        self.sessions().len()
    }
}

/// Typed refusals; the JSON body is `{ "error", "message" }` and never echoes input.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    /// Missing or wrong bearer.
    #[error("unauthorized")]
    Unauthorized,
    /// Body is not the closed `CreateSessionRequest` shape or fails validation.
    #[error("{0}")]
    BadRequest(&'static str),
    /// Unknown session id.
    #[error("no such checkout session")]
    NotFound,
    /// The session is not in a state that allows the action.
    #[error("{0}")]
    Conflict(&'static str),
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::BadRequest(_) => "bad_request",
            Self::NotFound => "not_found",
            Self::Conflict(_) => "conflict",
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": self.code(), "message": self.to_string() });
        (self.status(), Json(body)).into_response()
    }
}

/// Check `Authorization: Bearer <MD_API_KEY>` in constant time; an empty key closes the API.
fn check_bearer(cfg: &Config, headers: &HeaderMap) -> Result<(), ApiError> {
    if cfg.api_key.is_empty() {
        return Err(ApiError::Unauthorized);
    }
    let given = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or(ApiError::Unauthorized)?;
    if hmac::constant_time_eq(given.as_bytes(), cfg.api_key.as_bytes()) {
        Ok(())
    } else {
        Err(ApiError::Unauthorized)
    }
}

/// Parse and validate a create request without echoing any of it.
pub fn parse_create(body: &[u8]) -> Result<CreateSessionRequest, ApiError> {
    let req: CreateSessionRequest =
        serde_json::from_slice(body).map_err(|_| ApiError::BadRequest("malformed request body: expected the CreateSessionRequest shape"))?;
    if req.currency.len() != 3 || !req.currency.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(ApiError::BadRequest("currency must be a three-letter code"));
    }
    if req.customer_ref.trim().is_empty() || req.customer_ref.len() > 128 {
        return Err(ApiError::BadRequest("customer_ref must be 1..128 characters"));
    }
    for url in [&req.success_url, &req.cancel_url] {
        if !(url.starts_with("http://") || url.starts_with("https://")) || url.len() > 2048 {
            return Err(ApiError::BadRequest("success_url and cancel_url must be http(s) URLs"));
        }
    }
    Ok(req)
}

/// `success_url?session_id=<id>` (or `&` when the URL already has a query).
pub fn success_redirect(success_url: &str, session_id: &str) -> String {
    let sep = if success_url.contains('?') { '&' } else { '?' };
    format!("{success_url}{sep}session_id={session_id}")
}

/// Human amount: `9.00 USD`.
pub fn format_amount(amount_cents: u64, currency: &str) -> String {
    format!("{}.{:02} {}", amount_cents / 100, amount_cents % 100, currency.to_ascii_uppercase())
}

/// Plan names as the portal seeds them (placeholders, Q118); unknown codes show the number.
pub fn plan_name(code: u32) -> String {
    match code {
        0 => "Plan 0 — Hosted (Tier 0)".to_owned(),
        1 => "Plan 1 — LocalDefender (Tier 1)".to_owned(),
        2 => "Plan 2 — LocalDefender Plus".to_owned(),
        n => format!("Plan {n}"),
    }
}

/// `POST /v1/checkout/sessions` (bearer) → 201 `{ id, url, status }`.
async fn create_session(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Result<Response, ApiError> {
    check_bearer(state.config(), &headers)?;
    let req = parse_create(&body)?;
    let id = format!("{SESSION_ID_PREFIX}{}", uuid::Uuid::new_v4());
    let session = Session {
        id: id.clone(),
        status: SessionStatus::Open,
        payment_ref: None,
        amount_cents: req.amount_cents,
        currency: req.currency.to_ascii_uppercase(),
        plan_code: req.plan_code,
        customer_ref: req.customer_ref,
        success_url: req.success_url,
        cancel_url: req.cancel_url,
        created_at: md_core::time::now_rfc3339(),
        webhook_attempts: 0,
        webhook_delivered: false,
    };
    state.sessions().insert(id.clone(), session);
    let url = format!("{}/checkout/{id}", state.config().public_url);
    tracing::info!(sessions = state.session_count(), "checkout session created");
    Ok((StatusCode::CREATED, Json(json!({ "id": id, "url": url, "status": "open" }))).into_response())
}

/// `GET /v1/checkout/sessions/{id}` (bearer) → `{ id, status, payment_ref?, amount_cents, currency, plan_code, customer_ref, … }`.
async fn get_session(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Result<Response, ApiError> {
    check_bearer(state.config(), &headers)?;
    let session = state.session(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(serde_json::to_value(&session).unwrap_or(Value::Null)).into_response())
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// The plain checkout page, clearly titled "MineDefender payments SIMULATOR — no money moves".
pub fn checkout_page(session: &Session) -> String {
    let id = escape_html(&session.id);
    let amount = escape_html(&format_amount(session.amount_cents, &session.currency));
    let plan = escape_html(&plan_name(session.plan_code));
    let reference = escape_html(&session.customer_ref);
    let state_line = match session.status {
        SessionStatus::Open => String::new(),
        SessionStatus::Paid => "<p class=\"state\">This session is already <strong>paid</strong>.</p>".to_owned(),
        SessionStatus::Cancelled => "<p class=\"state\">This session was <strong>cancelled</strong>.</p>".to_owned(),
    };
    let forms = if session.status == SessionStatus::Open {
        format!(
            "<form method=\"post\" action=\"/checkout/{id}/pay\"><button type=\"submit\" class=\"pay\">Pay (simulated)</button></form>\
             <form method=\"post\" action=\"/checkout/{id}/cancel\"><button type=\"submit\" class=\"cancel\">Cancel</button></form>"
        )
    } else {
        String::new()
    };
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>MineDefender payments SIMULATOR — no money moves</title>\
<style>body{{font-family:system-ui,sans-serif;max-width:40rem;margin:3rem auto;padding:0 1rem;color:#1a1a1a}}\
h1{{font-size:1.4rem;border-bottom:3px solid #c0392b;padding-bottom:.4rem}}\
.banner{{background:#fdecea;border:1px solid #c0392b;padding:.6rem .8rem;border-radius:4px}}\
dl{{display:grid;grid-template-columns:max-content 1fr;gap:.3rem 1rem}}dt{{font-weight:600}}\
form{{display:inline-block;margin:1rem 1rem 0 0}}button{{font-size:1rem;padding:.5rem 1rem;border-radius:4px;border:1px solid #444;cursor:pointer}}\
.pay{{background:#2e7d32;color:#fff;border-color:#2e7d32}}.cancel{{background:#fff}}.state{{font-style:italic}}</style></head>\
<body><h1>MineDefender payments SIMULATOR — no money moves</h1>\
<p class=\"banner\">This is a simulated processor (A-11). No card is asked for, nothing is charged, and no real payment data exists anywhere in this system. Prices are placeholders (Q118).</p>\
<dl><dt>Session</dt><dd>{id}</dd><dt>Plan</dt><dd>{plan}</dd><dt>Amount</dt><dd>{amount}</dd><dt>Reference</dt><dd>{reference}</dd></dl>\
{state_line}{forms}</body></html>"
    )
}

/// `GET /checkout/{id}` → the HTML page with the "Pay (simulated)" and "Cancel" forms.
async fn checkout_html(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.session(&id) {
        Some(session) => axum::response::Html(checkout_page(&session)).into_response(),
        None => (StatusCode::NOT_FOUND, axum::response::Html("<!DOCTYPE html><html><body><h1>No such checkout session</h1></body></html>".to_owned())).into_response(),
    }
}

/// Deliver `event` to the portal's webhook URL with the HMAC-SHA3-256 signature, up to
/// [`WEBHOOK_ATTEMPTS`] attempts with exponential backoff; returns `(attempts, delivered)`.
/// Logs only status codes and attempt counts, never the body or the secret.
pub async fn deliver_webhook(cfg: &Config, client: &reqwest::Client, event: &WebhookEvent) -> (u32, bool) {
    if cfg.portal_webhook_url.is_empty() {
        return (0, false);
    }
    let body = match serde_json::to_vec(event) {
        Ok(b) => b,
        Err(_) => return (0, false),
    };
    let signature = hmac::hmac_sha3_256_hex(cfg.webhook_secret.as_bytes(), &body);
    let mut backoff = cfg.webhook_retry_backoff;
    let mut attempts = 0u32;
    while attempts < WEBHOOK_ATTEMPTS {
        attempts += 1;
        let result = client
            .post(&cfg.portal_webhook_url)
            .header(header::CONTENT_TYPE, "application/json")
            .header(SIGNATURE_HEADER, &signature)
            .body(body.clone())
            .send()
            .await;
        match result {
            Ok(resp) if resp.status().is_success() => {
                tracing::info!(attempts, status = %resp.status(), "webhook delivered");
                return (attempts, true);
            }
            Ok(resp) => tracing::warn!(attempts, status = %resp.status(), "webhook refused"),
            Err(_) => tracing::warn!(attempts, "webhook transport error"),
        }
        if attempts < WEBHOOK_ATTEMPTS {
            tokio::time::sleep(backoff).await;
            backoff *= 2;
        }
    }
    (attempts, false)
}

/// `POST /checkout/{id}/pay` → status `paid`, webhook to the portal (awaited, with retries),
/// then 303 `success_url?session_id=…`. Paying an already-paid session repeats the redirect
/// without a second webhook; a cancelled session is 409.
async fn pay(State(state): State<AppState>, Path(id): Path<String>) -> Result<Response, ApiError> {
    let event = {
        let mut sessions = state.sessions();
        let session = sessions.get_mut(&id).ok_or(ApiError::NotFound)?;
        match session.status {
            SessionStatus::Cancelled => return Err(ApiError::Conflict("session was cancelled")),
            SessionStatus::Paid => return Ok(Redirect::to(&success_redirect(&session.success_url, &session.id)).into_response()),
            SessionStatus::Open => {}
        }
        let payment_ref = format!("{PAYMENT_REF_PREFIX}{}", uuid::Uuid::new_v4());
        session.status = SessionStatus::Paid;
        session.payment_ref = Some(payment_ref.clone());
        WebhookEvent {
            event_type: EVENT_CHECKOUT_COMPLETED.to_owned(),
            session_id: session.id.clone(),
            payment_ref,
            amount_cents: session.amount_cents,
            currency: session.currency.clone(),
            customer_ref: session.customer_ref.clone(),
            plan_code: session.plan_code,
        }
    };
    let (attempts, delivered) = deliver_webhook(state.config(), &state.0.client, &event).await;
    let success_url = {
        let mut sessions = state.sessions();
        let session = sessions.get_mut(&id).ok_or(ApiError::NotFound)?;
        session.webhook_attempts = attempts;
        session.webhook_delivered = delivered;
        success_redirect(&session.success_url, &session.id)
    };
    tracing::info!(delivered, attempts, "session paid (simulated)");
    Ok(Redirect::to(&success_url).into_response())
}

/// `POST /checkout/{id}/cancel` → status `cancelled`, 303 `cancel_url`; a paid session is 409.
async fn cancel(State(state): State<AppState>, Path(id): Path<String>) -> Result<Response, ApiError> {
    let mut sessions = state.sessions();
    let session = sessions.get_mut(&id).ok_or(ApiError::NotFound)?;
    if session.status == SessionStatus::Paid {
        return Err(ApiError::Conflict("session was already paid"));
    }
    session.status = SessionStatus::Cancelled;
    Ok(Redirect::to(&session.cancel_url).into_response())
}

/// `GET /healthz` → `{"status":"ok","service":"md-payments-sim","version":"<crate version>"}`.
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": env!("CARGO_PKG_VERSION") }))
}

/// The router: `POST /v1/checkout/sessions`, `GET /v1/checkout/sessions/{id}` (bearer),
/// `GET /checkout/{id}`, `POST /checkout/{id}/pay`, `POST /checkout/{id}/cancel`, `GET /healthz`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/checkout/sessions", post(create_session))
        .route("/v1/checkout/sessions/{id}", get(get_session))
        .route("/checkout/{id}", get(checkout_html))
        .route("/checkout/{id}/pay", post(pay))
        .route("/checkout/{id}/cancel", post(cancel))
        .route("/healthz", get(healthz))
        .layer(axum::extract::DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}

/// Serve the router on an already-bound listener until the process ends.
pub async fn serve(cfg: Config, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    let local = listener.local_addr()?;
    tracing::info!(service = SERVICE_NAME, bind = %cfg.bind, listening = %local, public_url = %cfg.public_url, "serving the payments simulator");
    axum::serve(listener, router(AppState::new(cfg))).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use axum::routing::post as axum_post;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tower::ServiceExt;

    const KEY: &str = "test-api-key";
    const SECRET: &str = "test-webhook-secret";

    fn cfg(webhook_url: &str) -> Config {
        Config {
            api_key: KEY.to_owned(),
            webhook_secret: SECRET.to_owned(),
            portal_webhook_url: webhook_url.to_owned(),
            public_url: "http://pay.test".to_owned(),
            webhook_retry_backoff: Duration::from_millis(1),
            ..Config::default()
        }
    }

    async fn call(app: Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
        let resp = app.oneshot(req).await.expect("router answers");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        (status, headers, String::from_utf8_lossy(&bytes).into_owned())
    }

    fn req(method: &str, uri: &str, bearer: Option<&str>, body: Option<&str>) -> Request<Body> {
        let mut b = Request::builder().method(method).uri(uri);
        if let Some(t) = bearer {
            b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if body.is_some() {
            b = b.header(header::CONTENT_TYPE, "application/json");
        }
        b.body(Body::from(body.unwrap_or("").to_owned())).expect("request")
    }

    const CREATE: &str = r#"{"amount_cents":900,"currency":"usd","plan_code":0,"customer_ref":"user-123","success_url":"http://portal.test/checkout/return","cancel_url":"http://portal.test/plans"}"#;

    async fn create(state: &AppState) -> Value {
        let (status, _, text) = call(router(state.clone()), req("POST", "/v1/checkout/sessions", Some(KEY), Some(CREATE))).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        serde_json::from_str(&text).expect("json")
    }

    /// What the in-test webhook receiver saw.
    #[derive(Default)]
    struct Received {
        bodies: Mutex<Vec<(String, Vec<u8>)>>,
        hits: AtomicU32,
        fail_first: AtomicU32,
    }

    /// Start an axum receiver on 127.0.0.1:0; it answers 500 for the first `fail_first` hits.
    async fn receiver(fail_first: u32) -> (String, Arc<Received>) {
        let received = Arc::new(Received { fail_first: AtomicU32::new(fail_first), ..Default::default() });
        let r = received.clone();
        let app = Router::new().route(
            "/webhooks/payments",
            axum_post(move |headers: HeaderMap, body: Bytes| {
                let r = r.clone();
                async move {
                    let n = r.hits.fetch_add(1, Ordering::SeqCst);
                    let sig = headers.get(SIGNATURE_HEADER).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
                    r.bodies.lock().expect("lock").push((sig, body.to_vec()));
                    if n < r.fail_first.load(Ordering::SeqCst) {
                        StatusCode::INTERNAL_SERVER_ERROR
                    } else {
                        StatusCode::OK
                    }
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve");
        });
        (format!("http://{addr}/webhooks/payments"), received)
    }

    #[tokio::test]
    async fn healthz_reports_service_and_version() {
        let (status, _, text) = call(router(AppState::new(cfg(""))), req("GET", "/healthz", None, None)).await;
        assert_eq!(status, StatusCode::OK);
        let json: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(json["service"], SERVICE_NAME);
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn bearer_is_required_and_checked() {
        let state = AppState::new(cfg(""));
        let (status, _, _) = call(router(state.clone()), req("POST", "/v1/checkout/sessions", None, Some(CREATE))).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, _, _) = call(router(state.clone()), req("POST", "/v1/checkout/sessions", Some("wrong"), Some(CREATE))).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        let (status, _, _) = call(router(state.clone()), req("GET", "/v1/checkout/sessions/cs_sim_x", None, None)).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(state.session_count(), 0);
        // An empty key closes the API even with an empty bearer.
        let closed = AppState::new(Config { api_key: String::new(), ..cfg("") });
        let (status, _, _) = call(router(closed), req("POST", "/v1/checkout/sessions", Some(""), Some(CREATE))).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn create_returns_id_url_and_open_status() {
        let state = AppState::new(cfg(""));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        assert!(id.starts_with(SESSION_ID_PREFIX));
        assert_eq!(json["url"], format!("http://pay.test/checkout/{id}"));
        assert_eq!(json["status"], "open");
        let (status, _, text) = call(router(state.clone()), req("GET", &format!("/v1/checkout/sessions/{id}"), Some(KEY), None)).await;
        assert_eq!(status, StatusCode::OK);
        let got: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(got["status"], "open");
        assert_eq!(got["amount_cents"], 900);
        assert_eq!(got["currency"], "USD");
        assert_eq!(got["plan_code"], 0);
        assert_eq!(got["customer_ref"], "user-123");
        assert!(got.get("payment_ref").is_none());
        assert!(got.get("success_url").is_none(), "redirect targets are not part of the API shape");
    }

    #[tokio::test]
    async fn malformed_create_is_400_without_echo() {
        let state = AppState::new(cfg(""));
        for body in [
            r#"{"amount_cents":"nine"}"#,
            r#"{"amount_cents":900,"currency":"dollars","plan_code":0,"customer_ref":"u","success_url":"http://a","cancel_url":"http://b"}"#,
            r#"{"amount_cents":900,"currency":"usd","plan_code":0,"customer_ref":"u","success_url":"javascript:alert(1)","cancel_url":"http://b"}"#,
            r#"{"amount_cents":900,"currency":"usd","plan_code":0,"customer_ref":"u","success_url":"http://a","cancel_url":"http://b","card_number":"4242"}"#,
        ] {
            let (status, _, text) = call(router(state.clone()), req("POST", "/v1/checkout/sessions", Some(KEY), Some(body))).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert!(!text.contains("4242") && !text.contains("javascript") && !text.contains("dollars"), "{text}");
        }
        assert_eq!(state.session_count(), 0);
    }

    #[tokio::test]
    async fn checkout_page_renders_amount_plan_and_forms() {
        let state = AppState::new(cfg(""));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        let (status, headers, html) = call(router(state.clone()), req("GET", &format!("/checkout/{id}"), None, None)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers[header::CONTENT_TYPE].to_str().expect("ct").starts_with("text/html"));
        assert!(html.contains("MineDefender payments SIMULATOR — no money moves"));
        assert!(html.contains("9.00 USD"));
        assert!(html.contains("Plan 0 — Hosted"));
        assert!(html.contains(&format!("action=\"/checkout/{id}/pay\"")));
        assert!(html.contains(&format!("action=\"/checkout/{id}/cancel\"")));
        assert!(html.contains("Pay (simulated)"));
        let (status, _, _) = call(router(state), req("GET", "/checkout/cs_sim_missing", None, None)).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn pay_delivers_a_signed_webhook_and_redirects() {
        let (url, received) = receiver(0).await;
        let state = AppState::new(cfg(&url));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        let (status, headers, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(headers[header::LOCATION], format!("http://portal.test/checkout/return?session_id={id}"));

        let bodies = received.bodies.lock().expect("lock").clone();
        assert_eq!(bodies.len(), 1);
        let (sig, body) = &bodies[0];
        assert!(hmac::verify_hex(SECRET.as_bytes(), body, sig), "signature must verify under the shared secret");
        assert!(!hmac::verify_hex(b"other-secret", body, sig));
        let event: WebhookEvent = serde_json::from_slice(body).expect("event json");
        assert_eq!(event.event_type, EVENT_CHECKOUT_COMPLETED);
        assert_eq!(event.session_id, id);
        assert!(event.payment_ref.starts_with(PAYMENT_REF_PREFIX));
        assert_eq!(event.amount_cents, 900);
        assert_eq!(event.currency, "USD");
        assert_eq!(event.customer_ref, "user-123");
        assert_eq!(event.plan_code, 0);

        let (status, _, text) = call(router(state.clone()), req("GET", &format!("/v1/checkout/sessions/{id}"), Some(KEY), None)).await;
        assert_eq!(status, StatusCode::OK);
        let got: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(got["status"], "paid");
        assert_eq!(got["payment_ref"], event.payment_ref);
        assert_eq!(got["webhook_delivered"], true);
        assert_eq!(got["webhook_attempts"], 1);

        // Paying again repeats the redirect and sends no second webhook.
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(received.hits.load(Ordering::SeqCst), 1);
        // The page now says paid and offers no forms.
        let (_, _, html) = call(router(state), req("GET", &format!("/checkout/{id}"), None, None)).await;
        assert!(html.contains("already <strong>paid</strong>"));
        assert!(!html.contains("Pay (simulated)"));
    }

    #[tokio::test]
    async fn webhook_is_retried_on_failure() {
        let (url, received) = receiver(2).await;
        let state = AppState::new(cfg(&url));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(received.hits.load(Ordering::SeqCst), 3, "two failures then success");
        let s = state.session(id).expect("session");
        assert_eq!(s.webhook_attempts, 3);
        assert!(s.webhook_delivered);
        // Every attempt carried the same body and signature.
        let bodies = received.bodies.lock().expect("lock").clone();
        assert!(bodies.windows(2).all(|w| w[0] == w[1]));
    }

    #[tokio::test]
    async fn unreachable_portal_exhausts_attempts_but_still_pays() {
        let state = AppState::new(cfg("http://127.0.0.1:9/webhooks/payments"));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        let s = state.session(id).expect("session");
        assert_eq!(s.status, SessionStatus::Paid);
        assert_eq!(s.webhook_attempts, WEBHOOK_ATTEMPTS);
        assert!(!s.webhook_delivered);
    }

    #[tokio::test]
    async fn cancel_path() {
        let (url, received) = receiver(0).await;
        let state = AppState::new(cfg(&url));
        let json = create(&state).await;
        let id = json["id"].as_str().expect("id");
        let (status, headers, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/cancel"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(headers[header::LOCATION], "http://portal.test/plans");
        let (_, _, text) = call(router(state.clone()), req("GET", &format!("/v1/checkout/sessions/{id}"), Some(KEY), None)).await;
        let got: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(got["status"], "cancelled");
        assert_eq!(received.hits.load(Ordering::SeqCst), 0, "no webhook on cancel");
        // Paying a cancelled session is refused; cancelling a paid one too.
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::CONFLICT);
        let json = create(&state).await;
        let id2 = json["id"].as_str().expect("id");
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id2}/pay"), None, None)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        let (status, _, _) = call(router(state.clone()), req("POST", &format!("/checkout/{id2}/cancel"), None, None)).await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, _, _) = call(router(state), req("POST", "/checkout/cs_sim_missing/cancel", None, None)).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn helpers() {
        assert_eq!(success_redirect("http://p/return", "cs_1"), "http://p/return?session_id=cs_1");
        assert_eq!(success_redirect("http://p/return?x=1", "cs_1"), "http://p/return?x=1&session_id=cs_1");
        assert_eq!(format_amount(900, "usd"), "9.00 USD");
        assert_eq!(format_amount(24905, "EUR"), "249.05 EUR");
        assert_eq!(Config::default().bind, "0.0.0.0:8103");
        assert_eq!(Config::default().public_url, "http://localhost:8103");
        assert!(parse_create(CREATE.as_bytes()).is_ok());
    }
}
