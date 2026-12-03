//! The HTTP surface of Layer-1 (BRIEF "Layer-1 spine", HTTP).
//!
//! * Layer-2-facing side (I14, `contracts/I14/openapi.yaml`, scheme
//!   `layer2Token` = `MD_LAYER2_TOKEN`): `/v2/transactions`,
//!   `/v2/transactions/{customer_id}`, `POST /v2/transactions/{customer_id}/reply`.
//!   R24 / R105: these responses are built from explicit field lists that
//!   contain neither `mailbox_id` nor `pseudonym`; a unit test serialises
//!   them and asserts both words are absent.
//! * Internal side (scheme `layer1Token` = `MD_LAYER1_TOKEN`):
//!   `/internal/consent/{pseudonym}`, `/internal/anchors/{pseudonym}`,
//!   `/internal/metrics?name=`, `/internal/refused`, `/internal/counters`,
//!   `/internal/bindings/{pseudonym}` (operators only; never on `/v2`).
//! * `GET /healthz`.

use crate::client::ClientError;
use crate::store::{BindingRow, StoreError, TransactionRow};
use crate::AppState;
use axum::body::Bytes;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use md_core::consent::Switches;
use md_core::envelope::EnvelopeError;
use md_core::messages::MessageError;
use md_core::pq::SignatureBlock;
use md_core::{Envelope, MessageType, Sender};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-layer1";
/// Default and maximum list sizes.
const DEFAULT_LIMIT: usize = 100;
const MAX_LIMIT: usize = 1000;

/// I14 `TransactionSummary` (R24, R105: no mailbox, no pseudonym).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionSummary {
    /// Layer-1's transaction id.
    pub transaction_id: String,
    /// The per-transaction customer id (fresh per transaction).
    pub customer_id: String,
    /// Product addressed.
    pub product_ref: String,
    /// RFC 3339.
    pub received_at: String,
}

/// I14 `TransactionDetail`: the summary plus the body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransactionDetail {
    /// Layer-1's transaction id.
    pub transaction_id: String,
    /// The per-transaction customer id.
    pub customer_id: String,
    /// Product addressed.
    pub product_ref: String,
    /// RFC 3339.
    pub received_at: String,
    /// The agent's body.
    pub body: Value,
}

impl TransactionSummary {
    /// Project a store row onto the Layer-2 view (R105: drops the mapping).
    pub fn from_row(r: &TransactionRow) -> Self {
        Self {
            transaction_id: r.transaction_id.clone(),
            customer_id: r.customer_id.clone(),
            product_ref: r.product_ref.clone(),
            received_at: r.received_at.clone(),
        }
    }
}

impl TransactionDetail {
    /// Project a store row onto the Layer-2 view (R105: drops the mapping).
    pub fn from_row(r: &TransactionRow) -> Self {
        Self {
            transaction_id: r.transaction_id.clone(),
            customer_id: r.customer_id.clone(),
            product_ref: r.product_ref.clone(),
            received_at: r.received_at.clone(),
            body: r.body.clone(),
        }
    }
}

/// I14 `ReplyRequest`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyRequest {
    /// Any JSON ≤ 64 KiB canonical.
    pub body: Value,
}

/// I14 `ReplyAccepted` (202).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplyAccepted {
    /// The transaction the reply belongs to.
    pub transaction_id: String,
    /// When Layer-1 handed it to the mailbox (RFC 3339).
    pub accepted_at: String,
}

/// `/internal/consent/{pseudonym}` view (I15).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentView {
    /// The pseudonym.
    pub pseudonym: String,
    /// Highest applied `consent_seq`.
    pub consent_seq: u64,
    /// Per-class switches.
    pub switches: BTreeMap<String, Switches>,
    /// RFC 3339.
    pub updated_at: String,
}

/// `/internal/anchors/{pseudonym}` item (I10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorView {
    /// The pseudonym.
    pub pseudonym: String,
    /// Chain length.
    pub chain_length: u64,
    /// Head hash.
    pub head_hash: String,
    /// When signed.
    pub signed_at: String,
    /// The box's head signature.
    pub head_signature: SignatureBlock,
    /// When stored.
    pub received_at: String,
}

/// A uniform JSON error `{ "error": <code>, "message": <text> }`.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status.
    pub status: StatusCode,
    /// Stable machine code.
    pub code: &'static str,
    /// Human text.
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

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        tracing::error!(error = %e, "store failure");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "store", "store failure")
    }
}

/// R24 / R105: a mailbox failure on the `/v2` side answers with a fixed
/// message. The client's error text can carry the mailbox URL, which
/// embeds the `mailbox_id` — that detail is logged here, server-side, and
/// never put into a response a Layer-2 caller can read.
impl From<ClientError> for ApiError {
    fn from(e: ClientError) -> Self {
        tracing::warn!(reason = %e.safe_reason(), "mailbox call failed during a /v2 operation");
        match e {
            ClientError::UnknownMailbox => Self::new(
                StatusCode::BAD_GATEWAY,
                "mailbox_unknown",
                "the mailbox for this transaction is unknown",
            ),
            _ => Self::new(
                StatusCode::BAD_GATEWAY,
                "mailbox_unavailable",
                "the mailbox service is unavailable",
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

/// I14 `layer2Token`: every `/v2` operation (R24).
async fn require_layer2(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if bearer_matches(req.headers(), &state.cfg.layer2_token) {
        next.run(req).await
    } else {
        ApiError::unauthorized().into_response()
    }
}

/// `layer1Token`: every `/internal` operation; the layer2 token does not open it.
async fn require_layer1(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if bearer_matches(req.headers(), &state.cfg.layer1_token) {
        next.run(req).await
    } else {
        ApiError::unauthorized().into_response()
    }
}

/// `GET /healthz` → `{"status":"ok","service":"md-layer1","version":"<crate version>"}`.
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": crate::VERSION }))
}

#[derive(Debug, Default, Deserialize)]
struct ListQuery {
    #[serde(default)]
    limit: Option<usize>,
}

fn clamp_limit(limit: Option<usize>) -> usize {
    limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

/// `GET /v2/transactions` → `[TransactionSummary]` (R24, R105).
async fn list_transactions(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<TransactionSummary>>, ApiError> {
    let rows = state.store.transactions(clamp_limit(q.limit))?;
    Ok(Json(
        rows.iter().map(TransactionSummary::from_row).collect(),
    ))
}

/// `GET /v2/transactions/{customer_id}` → `TransactionDetail` | 404.
async fn get_transaction(
    State(state): State<AppState>,
    Path(customer_id): Path<String>,
) -> Result<Json<TransactionDetail>, ApiError> {
    match state.store.transaction_by_customer(&customer_id)? {
        Some(row) => Ok(Json(TransactionDetail::from_row(&row))),
        None => Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "unknown customer_id",
        )),
    }
}

/// `POST /v2/transactions/{customer_id}/reply` body `{ "body" }` → 202.
///
/// R106: the messaging framework routes by the lookup table — Layer-2 names a
/// `customer_id`, Layer-1 finds the mailbox, seals a `service.reply` to the
/// box's KEM key, signs it with Layer-1's key (`sender: layer1`) and drops it
/// into the box's mailbox. Unknown `customer_id` → 404.
async fn reply(
    State(state): State<AppState>,
    Path(customer_id): Path<String>,
    body: Bytes,
) -> Result<(StatusCode, Json<ReplyAccepted>), ApiError> {
    let req: ReplyRequest = serde_json::from_slice(&body).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "expected JSON { \"body\": <any JSON> }",
        )
    })?;
    let Some(tx) = state.store.transaction_by_customer(&customer_id)? else {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "unknown customer_id",
        ));
    };
    let keys = state.box_keys(&tx.mailbox_id, None).await?;
    let payload = json!({ "transaction_id": tx.transaction_id, "body": req.body });
    let envelope = Envelope::build(
        &tx.mailbox_id,
        MessageType::ServiceReply,
        Sender::Layer1,
        &payload,
        &keys.kem,
        &state.keys.sig,
    )
    .map_err(|e| match e {
        EnvelopeError::Message(MessageError::BodyTooLarge { size, limit }) => ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "body_too_large",
            format!("body is {size} bytes, limit {limit}"),
        ),
        EnvelopeError::Schema(_) | EnvelopeError::Message(_) => ApiError::new(
            StatusCode::BAD_REQUEST,
            "bad_request",
            "reply does not satisfy the service.reply schema",
        ),
        other => {
            tracing::error!(error = %other, "could not build service.reply");
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "envelope",
                "could not build the reply envelope",
            )
        }
    })?;
    state
        .client
        .drop_to_box(tx.mailbox_id.clone(), envelope)
        .await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(ReplyAccepted {
            transaction_id: tx.transaction_id,
            accepted_at: md_core::time::now_rfc3339(),
        }),
    ))
}

/// `GET /internal/consent/{pseudonym}` → `ConsentView` | 404 (I15, R25).
async fn internal_consent(
    State(state): State<AppState>,
    Path(pseudonym): Path<String>,
) -> Result<Json<ConsentView>, ApiError> {
    match state.store.consent(&pseudonym)? {
        Some(r) => Ok(Json(ConsentView {
            pseudonym: r.pseudonym,
            consent_seq: r.consent_seq,
            switches: r.switches,
            updated_at: r.updated_at,
        })),
        None => Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "no projection for that pseudonym",
        )),
    }
}

/// `GET /internal/anchors/{pseudonym}` → `[AnchorView]`, oldest first (I10, R46).
async fn internal_anchors(
    State(state): State<AppState>,
    Path(pseudonym): Path<String>,
) -> Result<Json<Vec<AnchorView>>, ApiError> {
    let rows = state.store.anchors(&pseudonym)?;
    Ok(Json(
        rows.into_iter()
            .map(|r| AnchorView {
                pseudonym: r.pseudonym,
                chain_length: r.chain_length,
                head_hash: r.head_hash,
                signed_at: r.signed_at,
                head_signature: r.head_signature,
                received_at: r.received_at,
            })
            .collect(),
    ))
}

#[derive(Debug, Default, Deserialize)]
struct MetricsQuery {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

/// `GET /internal/metrics?name=` → `[MetricRow]` (I8, R43).
async fn internal_metrics(
    State(state): State<AppState>,
    Query(q): Query<MetricsQuery>,
) -> Result<Json<Vec<crate::store::MetricRow>>, ApiError> {
    Ok(Json(
        state
            .store
            .metrics(q.name.as_deref(), clamp_limit(q.limit))?,
    ))
}

/// `GET /internal/refused` → `[RefusedRow]`.
async fn internal_refused(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<crate::store::RefusedRow>>, ApiError> {
    Ok(Json(state.store.refused(clamp_limit(q.limit))?))
}

/// `GET /internal/bindings/{pseudonym}` → `{ pseudonym, key_id, mailbox_id,
/// bound_at }` | 404 (R24, R27). `layer1Token` only: the view names a
/// `mailbox_id`, which never leaves Layer-1 (R105), so it is for operators
/// and is kept off the `/v2` side.
async fn internal_binding(
    State(state): State<AppState>,
    Path(pseudonym): Path<String>,
) -> Result<Json<BindingRow>, ApiError> {
    match state.store.binding(&pseudonym)? {
        Some(row) => Ok(Json(row)),
        None => Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "no binding for that pseudonym",
        )),
    }
}

/// `GET /internal/counters` → `{ "<name>": <n> }` (e.g. `consent_ignored`).
async fn internal_counters(
    State(state): State<AppState>,
) -> Result<Json<BTreeMap<String, u64>>, ApiError> {
    Ok(Json(state.store.counters()?))
}

/// The Layer-1 router: `/v2/*` under `layer2Token`, `/internal/*` under
/// `layer1Token`, `/healthz` open.
pub fn router(state: AppState) -> Router {
    let v2 = Router::new()
        .route("/v2/transactions", get(list_transactions))
        .route("/v2/transactions/{customer_id}", get(get_transaction))
        .route("/v2/transactions/{customer_id}/reply", post(reply))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_layer2,
        ));
    let internal = Router::new()
        .route("/internal/consent/{pseudonym}", get(internal_consent))
        .route("/internal/anchors/{pseudonym}", get(internal_anchors))
        .route("/internal/metrics", get(internal_metrics))
        .route("/internal/refused", get(internal_refused))
        .route("/internal/counters", get(internal_counters))
        .route("/internal/bindings/{pseudonym}", get(internal_binding))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            require_layer1,
        ));
    Router::new()
        .route("/healthz", get(healthz))
        .merge(v2)
        .merge(internal)
        .with_state(state)
}
