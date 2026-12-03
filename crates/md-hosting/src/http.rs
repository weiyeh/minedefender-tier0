//! The HTTP surface of the hosting controller (BRIEF2 §4;
//! `contracts/hosting/openapi.yaml`, scheme `hostingToken` =
//! `MD_HOSTING_TOKEN`). The portal is the only caller; the browser never
//! reaches this service.
//!
//! * `POST /v1/customers` → 201 (created) | 200 (existing record).
//! * `GET /v1/customers/{id}` (`?reveal=true` adds the proxy password).
//! * `ANY /v1/customers/{id}/mgmt/{*path}` → the box's management API.
//! * `POST /v1/customers/{id}/export` → the box's export, unchanged.
//! * `POST /v1/customers/{id}/purge` → box purge, then container and volume.
//! * `GET /healthz` (open).
//!
//! Errors are `{ "error": <code>, "message": <text> }`; the message never
//! names a customer, a container, a token or a port. Hard rule 4: the
//! management token is never in a response; the proxy password only in
//! `POST /v1/customers` and `GET …?reveal=true` (the owner's).

use crate::service::{self, BoxResponse, ServiceError};
use crate::store::{CustomerRow, CustomerStatus, StoreError};
use crate::{AppState, Config};
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-hosting";

/// A uniform JSON error `{ "error": <code>, "message": <text> }`.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// Stable machine code.
    pub code: &'static str,
    /// Human text; carries no identifier.
    pub message: String,
}

impl ApiError {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "missing or invalid bearer token",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "error": self.code, "message": self.message })),
        )
            .into_response()
    }
}

impl From<ServiceError> for ApiError {
    fn from(e: ServiceError) -> Self {
        match e {
            ServiceError::Store(StoreError::NoFreePort) => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "no_ports",
                "no free proxy port in the configured range",
            ),
            ServiceError::Store(err) => {
                tracing::error!(error = %err, "store failure");
                Self::new(StatusCode::INTERNAL_SERVER_ERROR, "store", "store failure")
            }
            ServiceError::Admin(_) => Self::new(
                StatusCode::BAD_GATEWAY,
                "mailbox_unavailable",
                "the mailbox could not allocate a setup code",
            ),
            ServiceError::Runtime(_) => Self::new(
                StatusCode::BAD_GATEWAY,
                "runtime",
                "the container runtime failed",
            ),
            ServiceError::Rng => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "rng",
                "could not generate credentials",
            ),
            ServiceError::NotFound => {
                Self::new(StatusCode::NOT_FOUND, "not_found", "unknown customer")
            }
            ServiceError::Purged => Self::new(
                StatusCode::CONFLICT,
                "customer_purged",
                "the customer was purged",
            ),
            ServiceError::BadRef => Self::new(
                StatusCode::BAD_REQUEST,
                "bad_request",
                "expected JSON { \"customer_ref\": <non-empty string> }",
            ),
            ServiceError::BoxUnavailable => Self::new(
                StatusCode::BAD_GATEWAY,
                "box_unavailable",
                "the customer's container did not answer",
            ),
            ServiceError::BoxPurgeFailed(status) => Self::new(
                StatusCode::BAD_GATEWAY,
                "box_purge_failed",
                format!("the container refused the purge with status {status}"),
            ),
            ServiceError::AtCapacity => Self::new(
                StatusCode::CONFLICT,
                "at_capacity",
                "the hosting service is at capacity",
            ),
            ServiceError::SiteDisabled => Self::new(
                StatusCode::NOT_FOUND,
                "site_disabled",
                "customer sites are not enabled",
            ),
            ServiceError::SiteUnavailable => Self::new(
                StatusCode::BAD_GATEWAY,
                "site_unavailable",
                "the customer's site did not answer",
            ),
            ServiceError::SiteTooLarge => Self::new(
                StatusCode::BAD_GATEWAY,
                "site_response_too_large",
                "the customer's site answered with too much data",
            ),
            ServiceError::NotRelayed => Self::new(
                StatusCode::FORBIDDEN,
                "not_relayed",
                "this management path is not relayed by the hosting layer (R24)",
            ),
        }
    }
}

/// Constant-time byte equality (no early exit on the first differing byte).
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// True when `Authorization: Bearer <token>` matches `expected`; an empty
/// expected token never matches (a side without a token is closed).
pub fn bearer_matches(headers: &HeaderMap, expected: &str) -> bool {
    if expected.is_empty() {
        return false;
    }
    let Some(value) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let Some(token) = value
        .strip_prefix("Bearer ")
        .or_else(|| value.strip_prefix("bearer "))
    else {
        return false;
    };
    ct_eq(token.trim().as_bytes(), expected.as_bytes())
}

/// `hostingToken`: every `/v1` operation.
async fn require_hosting(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if bearer_matches(req.headers(), &state.cfg.hosting_token) {
        next.run(req).await
    } else {
        ApiError::unauthorized().into_response()
    }
}

/// `GET /healthz` → `{"status":"ok","service":"md-hosting","version":"<crate version>"}`.
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": crate::VERSION }))
}

#[derive(Debug, Deserialize)]
struct CreateCustomer {
    #[serde(default)]
    customer_ref: String,
}

/// The customer view: `customer_id`, `status`, `runtime` (the runtime's raw
/// view when it was polled), `proxy { host, port, username[, password] }`,
/// `created_at`, `purged_at`. The password appears only with `reveal` and
/// never after a purge (it is blanked).
pub fn customer_json(
    cfg: &Config,
    row: &CustomerRow,
    reveal: bool,
    runtime: Option<crate::runtime::ContainerStatus>,
) -> Value {
    let mut proxy = json!({
        "host": cfg.public_host,
        "port": row.proxy_port,
        "username": row.proxy_username,
    });
    if reveal && row.status != CustomerStatus::Purged && !row.proxy_password.is_empty() {
        proxy["password"] = json!(row.proxy_password);
    }
    json!({
        "customer_id": row.id,
        "status": row.status.as_str(),
        "runtime": runtime.map(|s| s.as_str()),
        "proxy": proxy,
        "created_at": row.created_at,
        "purged_at": row.purged_at,
        "site": { "status": site_status_word(row) },
    })
}

/// `starting | healthy | unhealthy | absent`: `absent` for a customer without
/// a site (or a purged one).
fn site_status_word(row: &CustomerRow) -> &str {
    if row.status == CustomerStatus::Purged || row.site_handle.is_none() {
        return "absent";
    }
    row.site_status.as_deref().unwrap_or("starting")
}

/// `POST /v1/customers` `{ "customer_ref" }` → 201 the new record with the
/// password (R116: the container is created now, after activation), or 200
/// the existing record, password included (it is the owner's; A-14).
async fn create_customer(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let req: CreateCustomer = serde_json::from_slice(&body).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "expected JSON { \"customer_ref\": <non-empty string> }",
        )
    })?;
    let p = service::provision(&state, &req.customer_ref).await?;
    let status = if p.created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(customer_json(&state.cfg, &p.row, true, None))))
}

#[derive(Debug, Default, Deserialize)]
struct RevealQuery {
    #[serde(default)]
    reveal: Option<String>,
}

/// `GET /v1/customers/{id}[?reveal=true]` → the record, status refreshed
/// from the runtime; the password only with `reveal=true` (the owner asked
/// to see it again; the portal audits that).
async fn get_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<RevealQuery>,
) -> Result<Json<Value>, ApiError> {
    let (row, runtime) = service::refresh(&state, &id).await?;
    let reveal = q
        .reveal
        .as_deref()
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(false);
    if reveal {
        tracing::info!(customer_id = %row.id, "proxy password revealed to the owner");
    }
    Ok(Json(customer_json(&state.cfg, &row, reveal, runtime)))
}

fn relay_response(r: BoxResponse) -> Response {
    let status = StatusCode::from_u16(r.status).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut resp = Response::new(Body::from(r.body));
    *resp.status_mut() = status;
    if let Some(ct) = r
        .content_type
        .as_deref()
        .and_then(|c| HeaderValue::from_str(c).ok())
    {
        resp.headers_mut().insert(header::CONTENT_TYPE, ct);
    }
    resp
}

/// The **undecoded** `(id, path)` of `/v1/customers/{id}/mgmt/{*path}` from
/// the request target. axum's `Path` and `RawPathParams` both percent-decode
/// (`%2F` → `/`, `%2e` → `.`), which is what let dot segments through (QA
/// F1); the allowlist must see the bytes the client sent.
pub fn raw_mgmt_target(uri: &Uri) -> Option<(&str, &str)> {
    let rest = uri.path().strip_prefix("/v1/customers/")?;
    let (raw_id, rest) = rest.split_once('/')?;
    let rest = rest.strip_prefix("mgmt")?;
    let rest = rest.strip_prefix('/').unwrap_or("");
    Some((raw_id, rest))
}

/// `ANY /v1/customers/{id}/mgmt/{*path}` → `{mgmt_base_url}/{validated
/// path}?{query}` with the stored management token added; method, body,
/// response status and body pass through. The token never appears in the
/// answer. Only the allowlisted dashboard routes of
/// [`service::validate_relay`] are relayed (403 `not_relayed` otherwise;
/// R24): the path is taken undecoded from the request target
/// ([`raw_mgmt_target`]), decoded once and rebuilt from validated segments.
async fn mgmt_relay(
    State(state): State<AppState>,
    Path((id, _decoded_path)): Path<(String, String)>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    // The route matched, so the target has this shape; a percent-encoded id
    // in the target names no row of ours.
    let (raw_id, raw_path) = raw_mgmt_target(&uri).ok_or(ServiceError::NotRelayed)?;
    if raw_id != id {
        return Err(ServiceError::NotFound.into());
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let resp = service::relay(
        &state,
        &id,
        method,
        raw_path,
        uri.query(),
        body,
        content_type,
    )
    .await?;
    Ok(relay_response(resp))
}

/// The **undecoded** `(id, rest)` of `/v1/customers/{id}/site[/…]`: `rest` is
/// what follows `site` (empty, `/`, or `/<path>`). `None` when the target is
/// not a site target.
pub fn raw_site_target(uri: &Uri) -> Option<(&str, &str)> {
    let rest = uri.path().strip_prefix("/v1/customers/")?;
    let (raw_id, rest) = rest.split_once('/')?;
    let rest = rest.strip_prefix("site")?;
    if !(rest.is_empty() || rest.starts_with('/')) {
        return None;
    }
    Some((raw_id, rest))
}

/// `ANY /v1/customers/{id}/site[/{*path}]`: see [`service::site_relay`] and
/// `contracts/site/README.md` §6.
async fn site_relay(
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let (raw_id, raw_path) = raw_site_target(&uri).ok_or(ServiceError::NotRelayed)?;
    // A percent-encoded id names no row of ours.
    if raw_id.contains('%') {
        return Err(ServiceError::NotFound.into());
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let resp = service::site_relay(
        &state,
        raw_id,
        method,
        raw_path,
        uri.query(),
        body,
        content_type,
    )
    .await?;
    Ok(relay_response(resp))
}

/// `GET /v1/capacity` → `{ customers, max, warn, state: ok|warn|full }`.
async fn capacity(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let (customers, max, warn, word) = service::capacity(&state)?;
    Ok(Json(
        json!({ "customers": customers, "max": max, "warn": warn, "state": word }),
    ))
}

/// `POST /v1/customers/{id}/export` → the box's export answer unchanged
/// (`{ bundle_id, migration_key, bundle: { alg, nonce, ct }, size_bytes, verification }`
/// on 200); nothing stored, sizes logged (R116, A-15).
async fn export_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    let resp = service::export(&state, &id).await?;
    Ok(relay_response(resp))
}

/// `POST /v1/customers/{id}/purge` → 200 `{ "status": "purged", "purged_at" }`
/// after the box's audited `hosting.purge` and the removal of container and
/// volume (R5). Idempotent.
async fn purge_customer(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let row = service::purge(&state, &id).await?;
    Ok(Json(json!({
        "status": row.status.as_str(),
        "purged_at": row.purged_at,
    })))
}

/// Largest request body the router buffers (QA F4): the only legitimate
/// bodies are `{ customer_ref }` and small JSON patches for the box.
/// Larger bodies are refused with 413 before any handler runs.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

/// The hosting router: `/v1/*` under `hostingToken`, `/healthz` open, every
/// body capped at [`MAX_BODY_BYTES`].
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/v1/customers", post(create_customer))
        .route("/v1/customers/{id}", get(get_customer))
        .route("/v1/customers/{id}/mgmt/{*path}", any(mgmt_relay))
        .route("/v1/customers/{id}/site", any(site_relay))
        .route("/v1/customers/{id}/site/", any(site_relay))
        .route("/v1/customers/{id}/site/{*path}", any(site_relay))
        .route("/v1/capacity", get(capacity))
        .route("/v1/customers/{id}/export", post(export_customer))
        .route("/v1/customers/{id}/purge", post(purge_customer))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_hosting,
        ));
    Router::new()
        .route("/healthz", get(healthz))
        .merge(api)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}
