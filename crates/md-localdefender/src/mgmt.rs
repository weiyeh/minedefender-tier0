//! The management API (I20 subset served in Phase 1; G8/Q90 open —
//! assumption A-7: bearer `MD_MGMT_TOKEN` on LAN CIDRs).
//!
//! R85: LAN-only and authenticated — a peer outside `MD_MGMT_ALLOWED_CIDRS`
//! gets 403, a missing or wrong token 401; `/healthz` needs no token.
//! R40: switchboard, notices with enable actions, recent activity, undo.
//! R1: `refine_and_sell: true` → 422. R46: `/v1/audit/head` (signed head,
//! the I20 anchor target stand-in), `/v1/audit/events`, `/v1/audit/verify`.
//! R2 / R21: the OreCart summary and the customer's own rows. R5: lessons,
//! ask, purge. R116 / R81 (increment 2): `POST /v1/account/export` (the I11
//! migration bundle) and `POST /v1/account/import` (on a fresh box only);
//! while the box awaits its bundle every other route answers 503
//! `awaiting_import` and `/v1/identity` reports it.
//!
//! Errors are `{ "error": <message> }`, plus `"code"` (a stable snake_case
//! word) where a client needs to tell cases apart.

use crate::consent_out;
use crate::education::{self, AskError};
use crate::migration::{self, MigrationError};
use crate::state::{lock, AppError, AppState, SERVICE_NAME};
use crate::switchboard::SwitchError;
use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State};
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use md_core::audit::EventType;
use md_core::consent::SwitchPatch;
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;

/// Largest `POST /v1/account/import` body (the encrypted bundle, base64 in
/// JSON): 1 GiB, far above a Phase 1 container's stores.
pub const MAX_IMPORT_BODY_BYTES: usize = 1 << 30;

/// An error answered as `{ "error": "<message>" [, "code": "<code>"] }`
/// with a status.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// Message.
    pub message: String,
    /// Stable machine code, where one exists (`awaiting_import`,
    /// `already_initialised`, `bundle_does_not_open`, …).
    pub code: Option<&'static str>,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self { status, message: message.into(), code: None }
    }

    fn coded(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, message: message.into(), code: Some(code) }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut body = json!({ "error": self.message });
        if let Some(code) = self.code {
            body["code"] = json!(code);
        }
        let mut resp = (self.status, Json(body)).into_response();
        if self.status == StatusCode::UNAUTHORIZED {
            if let Ok(v) = header::HeaderValue::from_str("Bearer") {
                resp.headers_mut().insert(header::WWW_AUTHENTICATE, v);
            }
        }
        resp
    }
}

impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        match e {
            AppError::NoSession => ApiError::new(StatusCode::SERVICE_UNAVAILABLE, e.to_string()),
            AppError::AwaitingImport => ApiError::coded(StatusCode::SERVICE_UNAVAILABLE, "awaiting_import", e.to_string()),
            other => ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, other.to_string()),
        }
    }
}

impl From<MigrationError> for ApiError {
    fn from(e: MigrationError) -> Self {
        let message = e.to_string();
        match e {
            MigrationError::AwaitingImport => ApiError::coded(StatusCode::CONFLICT, "awaiting_import", message),
            MigrationError::AlreadyInitialised => ApiError::coded(StatusCode::CONFLICT, "already_initialised", message),
            MigrationError::Invalid { code, .. } => ApiError::coded(StatusCode::BAD_REQUEST, code, message),
            MigrationError::Internal(inner) => ApiError::from(inner),
        }
    }
}

impl From<SwitchError> for ApiError {
    fn from(e: SwitchError) -> Self {
        let status = match &e {
            SwitchError::RefineAndSellPinned => StatusCode::UNPROCESSABLE_ENTITY,
            SwitchError::InvalidClass(_) | SwitchError::EmptyPatch | SwitchError::UnknownAction(_) => StatusCode::BAD_REQUEST,
            SwitchError::UnknownNotice(_) | SwitchError::UnknownEvent(_) => StatusCode::NOT_FOUND,
            SwitchError::NotUndoable(_) => StatusCode::CONFLICT,
            SwitchError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError::new(status, e.to_string())
    }
}

impl From<AskError> for ApiError {
    fn from(e: AskError) -> Self {
        let status = match &e {
            AskError::BadQuestion => StatusCode::BAD_REQUEST,
            AskError::Inference(_) => StatusCode::BAD_GATEWAY,
            AskError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError::new(status, e.to_string())
    }
}

type ApiResult = Result<Json<Value>, ApiError>;

/// Constant-time byte comparison for the bearer token.
fn tokens_match(given: &str, expected: &str) -> bool {
    let a = given.as_bytes();
    let b = expected.as_bytes();
    if b.is_empty() || a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// R85 guard: peer must be inside the allowed CIDRs (403) and present the
/// bearer token (401). Applied to every route except `/healthz`.
async fn guard(State(state): State<AppState>, req: Request<Body>, next: Next) -> Response {
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0);
    match peer {
        Some(addr) if state.cfg().peer_allowed(addr.ip()) => {}
        Some(_) => return ApiError::new(StatusCode::FORBIDDEN, "management API is LAN-only (R85): peer outside MD_MGMT_ALLOWED_CIDRS").into_response(),
        None => return ApiError::new(StatusCode::FORBIDDEN, "management API is LAN-only (R85): peer address unknown").into_response(),
    }
    let expected = state.cfg().mgmt_token.as_str();
    let given = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer ")))
        .map(str::trim);
    match given {
        Some(t) if !expected.is_empty() && tokens_match(t, expected) => next.run(req).await,
        _ => ApiError::new(StatusCode::UNAUTHORIZED, "missing or invalid management token").into_response(),
    }
}

/// R81 gate: while the box awaits its migration bundle, every route that
/// needs an identity answers 503 `awaiting_import`.
async fn require_identity(State(state): State<AppState>, req: Request<Body>, next: Next) -> Response {
    if state.awaiting_import() {
        return ApiError::from(AppError::AwaitingImport).into_response();
    }
    next.run(req).await
}

/// The management router. Serve it with
/// `into_make_service_with_connect_info::<SocketAddr>()` so the R85 guard
/// sees the peer; in tests insert `ConnectInfo(addr)` into the request
/// extensions.
///
/// Three groups: `/healthz` (open); `/v1/identity`, `/v1/account/import`
/// and `/v1/account/export`, served in every state (behind the R85 guard);
/// everything else additionally behind the R81 identity gate.
pub fn mgmt_router(state: AppState) -> Router {
    let always = Router::new()
        .route("/v1/identity", get(get_identity))
        .route("/v1/account/export", post(post_export))
        .route("/v1/account/import", post(post_import).layer(DefaultBodyLimit::max(MAX_IMPORT_BODY_BYTES)));
    let needs_identity = Router::new()
        .route("/v1/switchboard", get(get_switchboard))
        .route("/v1/switchboard/{class}", put(put_switchboard))
        .route("/v1/notices", get(get_notices))
        .route("/v1/notices/{id}/{action}", post(post_notice_action))
        .route("/v1/activity", get(get_activity))
        .route("/v1/activity/{seq}/undo", post(post_undo))
        .route("/v1/audit/head", get(get_audit_head))
        .route("/v1/audit/events", get(get_audit_events))
        .route("/v1/audit/verify", get(get_audit_verify))
        .route("/v1/orecart/summary", get(get_orecart_summary))
        .route("/v1/education/tracker-view", get(get_tracker_view))
        .route("/v1/education/lessons", get(get_lessons))
        .route("/v1/education/ask", post(post_ask))
        .route("/v1/account/purge", post(post_purge))
        .route("/v1/inbox", get(get_inbox))
        .route("/v1/account/verification", get(get_verification))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_identity));
    let protected = always.merge(needs_identity).route_layer(middleware::from_fn_with_state(state.clone(), guard));
    Router::new().route("/healthz", get(healthz)).merge(protected).with_state(state)
}

/// `GET /healthz` → 200, no token (R85 scenario "health needs no token").
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": env!("CARGO_PKG_VERSION") }))
}

/// `GET /v1/identity` → `{ pseudonym, mailbox_id, awaiting_import }` (the
/// customer's own box). R81: a fresh box that still waits for its bundle
/// answers `{ "pseudonym": null, "mailbox_id": null, "awaiting_import": true }`.
async fn get_identity(State(state): State<AppState>) -> ApiResult {
    let mailbox_id = state.session().map(|s| s.mailbox_id);
    let pseudonym = state.pseudonym().ok();
    Ok(Json(json!({ "pseudonym": pseudonym, "mailbox_id": mailbox_id, "awaiting_import": state.awaiting_import() })))
}

/// `POST /v1/account/export` → the encrypted I11 migration bundle and its
/// migration key, shown once (R116, R6, R26 stand-in A-15); appends
/// `bundle.exported`. 409 `awaiting_import` on a box without an identity.
/// The SQLite snapshots run on the blocking pool.
async fn post_export(State(state): State<AppState>) -> ApiResult {
    let worker = state.clone();
    let resp = tokio::task::spawn_blocking(move || migration::export_bundle(&worker))
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, format!("export task failed: {e}")))??;
    Ok(Json(serde_json::to_value(resp).map_err(AppError::from)?))
}

/// `POST /v1/account/import` body `{ migration_key, bundle }` → restores the
/// bundle into this fresh box and appends `restore` so the audit chain
/// continues (R81). 409 `already_initialised` on a box that has an identity;
/// 400 for a wrong key, a bundle that fails its schema or a broken chain.
/// Decryption, verification and the file moves run on the blocking pool.
async fn post_import(State(state): State<AppState>, body: Bytes) -> ApiResult {
    let worker = state.clone();
    let resp = tokio::task::spawn_blocking(move || migration::import_bundle(&worker, &body))
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, format!("import task failed: {e}")))??;
    Ok(Json(serde_json::to_value(resp).map_err(AppError::from)?))
}

/// `GET /v1/account/verification` → `{ bundle_id, imported_at, verification:
/// { code, connections, classes, chain_length } }` on a box restored from a
/// bundle: the code the customer types into the portal to confirm that
/// their data arrived. 404 `no_import` on a box that was never restored.
async fn get_verification(State(state): State<AppState>) -> ApiResult {
    match migration::imported_verification(&state)? {
        Some(v) => Ok(Json(serde_json::to_value(v).map_err(AppError::from)?)),
        None => Err(ApiError::coded(StatusCode::NOT_FOUND, "no_import", "this box was not restored from a migration bundle")),
    }
}

/// `GET /v1/switchboard` → `{ "<class>": { category, egress, capture, refine_and_sell, first_seen, last_seen } }` (R40).
async fn get_switchboard(State(state): State<AppState>) -> ApiResult {
    Ok(Json(serde_json::to_value(state.switchboard()).map_err(AppError::from)?))
}

/// `PUT /v1/switchboard/{class}` body `{ egress?, capture?, refine_and_sell? }`
/// → 200 the class state (+ `changed`, `audit_seq`, `consent`), 422 for
/// `refine_and_sell: true` (R1), 400 for a bad class or empty body.
async fn put_switchboard(State(state): State<AppState>, Path(class): Path<String>, Json(patch): Json<SwitchPatch>) -> ApiResult {
    let outcome = state.apply_patch(&class, patch, "switchboard")?;
    let consent = if outcome.changed { Some(consent_out::send_consent_update(&state, "switch.changed").await?) } else { None };
    let mut v = serde_json::to_value(&outcome).map_err(AppError::from)?;
    v["consent"] = consent_json(consent.as_ref());
    Ok(Json(v))
}

fn consent_json(c: Option<&consent_out::ConsentOutcome>) -> Value {
    match c {
        Some(o) => json!({ "status": o.as_str(), "consent_seq": o.consent_seq() }),
        None => Value::Null,
    }
}

/// `GET /v1/notices` → pending notices with their enable actions (R40, R41).
async fn get_notices(State(state): State<AppState>) -> ApiResult {
    Ok(Json(serde_json::to_value(state.notices()).map_err(AppError::from)?))
}

/// `POST /v1/notices/{id}/{action}` (`enable_egress` | `enable_capture`) →
/// 200 the class state; 404 unknown notice; 400 unknown action.
async fn post_notice_action(State(state): State<AppState>, Path((id, action)): Path<(String, String)>) -> ApiResult {
    let outcome = state.act_on_notice(&id, &action)?;
    let consent = if outcome.changed { Some(consent_out::send_consent_update(&state, "notice").await?) } else { None };
    let mut v = serde_json::to_value(&outcome).map_err(AppError::from)?;
    v["consent"] = consent_json(consent.as_ref());
    v["notice_id"] = json!(id);
    Ok(Json(v))
}

#[derive(Debug, Deserialize)]
struct LimitQuery {
    limit: Option<usize>,
}

/// `GET /v1/activity?limit=` → recent audit events, newest first (R40 recent-activity panel).
async fn get_activity(State(state): State<AppState>, Query(q): Query<LimitQuery>) -> ApiResult {
    let limit = q.limit.unwrap_or(50).clamp(1, 1000);
    let events = lock(&state.inner().audit).recent(limit).map_err(AppError::from)?;
    Ok(Json(serde_json::to_value(events).map_err(AppError::from)?))
}

/// `POST /v1/activity/{seq}/undo` → 200 for a `switch.changed` event (R40:
/// the switch goes back, an `undo` event is appended, nothing deleted);
/// 404 unknown seq; 409 not a switch.changed.
async fn post_undo(State(state): State<AppState>, Path(seq): Path<u64>) -> ApiResult {
    let outcome = state.undo(seq)?;
    let consent = consent_out::send_consent_update(&state, "undo").await?;
    let mut v = serde_json::to_value(&outcome).map_err(AppError::from)?;
    v["undone_seq"] = json!(seq);
    v["consent"] = consent_json(Some(&consent));
    Ok(Json(v))
}

/// `GET /v1/audit/head` → `{ chain_length, head_hash, signed_at, head_signature }` (R46; the I20 anchor target stand-in).
async fn get_audit_head(State(state): State<AppState>) -> ApiResult {
    let rec = crate::audit_anchor::signed_head(&state)?;
    Ok(Json(json!({
        "chain_length": rec.chain_length,
        "head_hash": rec.head_hash,
        "signed_at": rec.signed_at,
        "head_signature": rec.head_signature,
    })))
}

#[derive(Debug, Deserialize)]
struct EventsQuery {
    from: Option<u64>,
    limit: Option<usize>,
}

/// `GET /v1/audit/events?from=&limit=` → events ascending from `from` (default 1).
async fn get_audit_events(State(state): State<AppState>, Query(q): Query<EventsQuery>) -> ApiResult {
    let from = q.from.unwrap_or(1).max(1);
    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let events = lock(&state.inner().audit).events(from, limit).map_err(AppError::from)?;
    Ok(Json(serde_json::to_value(events).map_err(AppError::from)?))
}

/// `GET /v1/audit/verify` → `{ ok, length }` after recomputing every hash (R46).
async fn get_audit_verify(State(state): State<AppState>) -> ApiResult {
    let result = lock(&state.inner().audit).verify_chain();
    Ok(Json(match result {
        Ok(length) => json!({ "ok": true, "length": length }),
        Err(e) => json!({ "ok": false, "length": 0, "error": e.to_string() }),
    }))
}

#[derive(Debug, Deserialize)]
struct SummaryQuery {
    rows: Option<bool>,
    limit: Option<usize>,
}

/// `GET /v1/orecart/summary` → `{ "<class>": { connections, bytes_up, bytes_down, first_seen, last_seen } }`;
/// with `?rows=true` → `{ "classes": {...}, "rows": [...] }` — the customer's own rows (R2).
async fn get_orecart_summary(State(state): State<AppState>, Query(q): Query<SummaryQuery>) -> ApiResult {
    let cart = lock(&state.inner().orecart);
    let summary = cart.summary_by_class().map_err(AppError::from)?;
    let mut classes = serde_json::Map::new();
    for s in summary {
        classes.insert(
            s.class.clone(),
            json!({ "connections": s.connections, "bytes_up": s.bytes_up, "bytes_down": s.bytes_down, "first_seen": s.first_seen, "last_seen": s.last_seen }),
        );
    }
    if q.rows.unwrap_or(false) {
        let rows = cart.rows(None, q.limit.unwrap_or(500).clamp(1, 10_000)).map_err(AppError::from)?;
        Ok(Json(json!({ "classes": classes, "rows": rows })))
    } else {
        Ok(Json(Value::Object(classes)))
    }
}

/// `GET /v1/education/tracker-view` → per class: destinations, connection_count, bytes, first/last seen, hours_of_day (R21).
async fn get_tracker_view(State(state): State<AppState>) -> ApiResult {
    let view = education::tracker_view(&state, 10_000)?;
    Ok(Json(serde_json::to_value(view).map_err(AppError::from)?))
}

/// `GET /v1/education/lessons` → the static lessons (lesson 1: warrant distinction, counsel_review pending, R5).
async fn get_lessons(State(state): State<AppState>) -> ApiResult {
    Ok(Json(state.inner().lessons.clone()))
}

#[derive(Debug, Deserialize)]
struct AskBody {
    question: String,
}

/// `POST /v1/education/ask` `{ question }` → `{ answer, model, classes_seen }`; the prompt carries only the question and class names/counts.
async fn post_ask(State(state): State<AppState>, Json(body): Json<AskBody>) -> ApiResult {
    let resp = education::ask(&state, &body.question).await?;
    Ok(Json(serde_json::to_value(resp).map_err(AppError::from)?))
}

/// `POST /v1/account/purge` → deletes the OreCart rows and the outbox,
/// switches every class off, sends a final all-off `consent.update` (R25)
/// and appends `hosting.purge` (R5 ARB note) as the chain's last event —
/// after a migration (R116) the hosted copy's chain ends with its purge.
async fn post_purge(State(state): State<AppState>) -> ApiResult {
    let orecart_rows = lock(&state.inner().orecart).purge().map_err(AppError::from)?;
    let outbox_messages = lock(&state.inner().outbox).purge().map_err(AppError::from)?;
    let classes = state.switch_everything_off()?;
    let consent = consent_out::send_consent_update(&state, "hosting.purge").await?;
    state.append_audit(
        EventType::HostingPurge,
        json!({ "orecart_rows_deleted": orecart_rows, "outbox_messages_deleted": outbox_messages, "classes_switched_off": classes, "consent_seq": consent.consent_seq() }),
    )?;
    Ok(Json(json!({
        "orecart_rows_deleted": orecart_rows,
        "outbox_messages_deleted": outbox_messages,
        "classes_switched_off": classes,
        "consent": consent_json(Some(&consent)),
    })))
}

/// `GET /v1/inbox` → replies received from Layer-1 (R106), oldest first.
async fn get_inbox(State(state): State<AppState>) -> ApiResult {
    Ok(Json(json!({ "replies": state.inbox() })))
}

/// Serve the management API on `listener` with peer addresses attached.
pub async fn run_mgmt(state: AppState, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    tracing::info!(addr = %listener.local_addr()?, "management API listening");
    let app = mgmt_router(state);
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}

/// Convenience for tests: the headers of an authenticated request.
pub fn bearer_headers(token: &str) -> HeaderMap {
    let mut h = HeaderMap::new();
    if let Ok(v) = header::HeaderValue::from_str(&format!("Bearer {token}")) {
        h.insert(header::AUTHORIZATION, v);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_compare_is_exact() {
        assert!(tokens_match("abc", "abc"));
        assert!(!tokens_match("abc", "abd"));
        assert!(!tokens_match("ab", "abc"));
        assert!(!tokens_match("", ""), "an empty configured token never matches") ;
    }
}
