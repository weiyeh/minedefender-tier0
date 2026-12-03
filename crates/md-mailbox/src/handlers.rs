//! The I19 operations (BRIEF "I19 mailbox service"; `contracts/I19/openapi.yaml`).
//!
//! Status codes, in the order the checks run:
//! * `POST /v1/mailboxes/setup` → 201; bad key encoding 400; code unknown or
//!   already consumed 409 (A-4: one-shot codes stand in for R68 / Q105).
//! * `POST /v1/tokens/rotate` (boxToken) → 200; the old token survives the
//!   grace period (R67 "rotated").
//! * `POST /v1/mailboxes/{id}/reauth` (no bearer) → 200 with a fresh token
//!   when the box proves its registered ML-DSA-65 key over a fresh nonce
//!   (R67, R68: recovery from an expired token without a shared secret);
//!   every failure → 401 `reauth_refused`.
//! * `POST /v1/mailboxes/{id}/drop` (boxToken) → 401 token, 403 other
//!   mailbox, 413 size, 400 schema, 400 path mismatch, 400 wrong sender,
//!   401 signature (R27), 200 replay with the original receipt, 202 stored.
//! * `GET /v1/mailboxes/{id}/pickup`, `POST /v1/mailboxes/{id}/ack` (boxToken).
//! * `GET /v1/layer1/pickup`, `POST /v1/layer1/ack`,
//!   `POST /v1/layer1/drop/{id}`, `GET /v1/layer1/mailboxes/{id}/keys`
//!   (layer1Token); unknown mailbox 404.
//! * `POST /v1/admin/setup-codes` (adminToken) → 201 with a fresh one-time
//!   setup code (R116: one per activated customer container; A-4); 401
//!   with a wrong or missing token, or when `MD_ADMIN_TOKEN` is empty.
//! * `GET /healthz` → 200, unauthenticated.

use crate::auth;
use crate::error::ApiError;
use crate::store::{self, Direction, MailboxRow};
use crate::{AppState, SERVICE_NAME};
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use md_core::envelope::EnvelopeError;
use md_core::pq::{KemPublicKey, SignatureBlock, VerifyingKey};
use md_core::reauth;
use md_core::time::{now, now_rfc3339, to_rfc3339};
use md_core::{Envelope, Sender};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Default and maximum page size of a pickup.
pub const DEFAULT_PICKUP_LIMIT: usize = 100;
/// Upper bound a client may request in one pickup.
pub const MAX_PICKUP_LIMIT: usize = 1000;

/// `GET /healthz` → `{"status":"ok","service":"md-mailbox","version":…}`.
pub async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": md_core::VERSION }))
}

/// Request body of `POST /v1/mailboxes/setup` (closed).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupRequest {
    /// One-time code from `MD_SETUP_CODES`.
    pub setup_code: String,
    /// Base64 ML-DSA-65 verifying key of the box.
    pub box_sig_pubkey: String,
    /// Base64 ML-KEM-768 public key of the box.
    pub box_kem_pubkey: String,
}

/// Response of `POST /v1/mailboxes/setup`.
#[derive(Debug, Serialize, Deserialize)]
pub struct SetupResponse {
    /// `mbx_<uuid v4>` (R105: shared only with Layer-1).
    pub mailbox_id: String,
    /// The box's first bearer token.
    pub token: String,
    /// RFC 3339 UTC.
    pub token_expires_at: String,
    /// Base64 ML-DSA-65 verifying key of Layer-1 (to verify replies).
    pub layer1_sig_pubkey: String,
    /// Base64 ML-KEM-768 public key of Layer-1 (to seal to Layer-1).
    pub layer1_kem_pubkey: String,
}

/// `POST /v1/mailboxes/setup`: consume the one-shot code, register the box
/// keys, mint the first token and hand back Layer-1's public keys (R68/Q105
/// stand-in A-4; R27 keys are PQ only).
pub async fn setup(State(state): State<AppState>, body: Bytes) -> Result<Response, ApiError> {
    let req: SetupRequest = serde_json::from_slice(&body)
        .map_err(|_| ApiError::bad_request("invalid_body", "expected { setup_code, box_sig_pubkey, box_kem_pubkey }"))?;
    let sig = VerifyingKey::from_base64(&req.box_sig_pubkey)
        .map_err(|_| ApiError::bad_request("invalid_key", "box_sig_pubkey is not a base64 ML-DSA-65 verifying key"))?;
    let kem = KemPublicKey::from_base64(&req.box_kem_pubkey)
        .map_err(|_| ApiError::bad_request("invalid_key", "box_kem_pubkey is not a base64 ML-KEM-768 public key"))?;
    if req.setup_code.trim().is_empty() {
        return Err(ApiError::conflict("setup_code_unusable", "setup code is unknown or already consumed"));
    }

    let mailbox_id = format!("mbx_{}", uuid::Uuid::new_v4());
    let conn = state.db()?;
    let tx = conn.unchecked_transaction()?;
    if !store::consume_setup_code(&tx, req.setup_code.trim(), &mailbox_id)? {
        return Err(ApiError::conflict("setup_code_unusable", "setup code is unknown or already consumed"));
    }
    store::insert_mailbox(
        &tx,
        &MailboxRow {
            mailbox_id: mailbox_id.clone(),
            box_sig_pubkey: sig.to_base64(),
            box_kem_pubkey: kem.to_base64(),
            created_at: now_rfc3339(),
        },
    )?;
    let issued = auth::issue_token(&state, &tx, &mailbox_id)?;
    tx.commit()?;
    tracing::info!(%mailbox_id, "mailbox set up");
    let l1 = state.layer1_keys();
    let resp = SetupResponse {
        mailbox_id,
        token: issued.token,
        token_expires_at: issued.expires_at,
        layer1_sig_pubkey: l1.verifying_key().to_base64(),
        layer1_kem_pubkey: l1.kem_public_key().to_base64(),
    };
    Ok((StatusCode::CREATED, Json(resp)).into_response())
}

/// Response of `POST /v1/tokens/rotate`.
#[derive(Debug, Serialize, Deserialize)]
pub struct RotateResponse {
    /// The new bearer token.
    pub token: String,
    /// RFC 3339 UTC.
    pub token_expires_at: String,
}

/// `POST /v1/tokens/rotate` (boxToken): mint a new token; the previous one
/// stays valid for `MD_TOKEN_GRACE_SECS`, then is refused (R67 "rotated").
/// The `token.rotated` audit event is the box's to record, not the mailbox's.
pub async fn rotate(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<RotateResponse>, ApiError> {
    let conn = state.db()?;
    let mailbox_id = auth::authenticate_box(&state, &conn, &headers)?;
    let tx = conn.unchecked_transaction()?;
    store::supersede_tokens(&tx, &mailbox_id)?;
    let issued = auth::issue_token(&state, &tx, &mailbox_id)?;
    tx.commit()?;
    Ok(Json(RotateResponse { token: issued.token, token_expires_at: issued.expires_at }))
}

/// Request body of `POST /v1/mailboxes/{mailbox_id}/reauth` (closed): the
/// box's signature over the canonical `md_core::reauth` claim.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReauthRequest {
    /// RFC 3339 UTC; must be within ±120 s of the mailbox's clock.
    pub signed_at: String,
    /// Base64 of 16 random bytes; a `(mailbox_id, nonce)` pair is accepted once.
    pub nonce: String,
    /// ML-DSA-65 over `{ mailbox_id, nonce, purpose: "reauth", signed_at }`
    /// with the key registered at setup (R27, R68).
    pub signature: SignatureBlock,
}

/// `POST /v1/mailboxes/{mailbox_id}/reauth` (no bearer): a box whose token
/// expired proves possession of its registered ML-DSA-65 key and gets a
/// fresh token; every live token of the mailbox is superseded (R67).
///
/// Checks, all answered 401 `reauth_refused` so nothing is learnt from the
/// order: `signed_at` fresh, nonce well-formed, mailbox known, nonce unseen
/// (recorded inside the transaction, so a failed signature does not burn
/// it and a successful one is never accepted twice), signature verifies.
/// R68 / Q105 (A-4): this is the re-authentication half of the setup
/// protocol stand-in — no shared secret, nothing classical (R27).
pub async fn reauth(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    body: Bytes,
) -> Result<Json<RotateResponse>, ApiError> {
    let req: ReauthRequest = serde_json::from_slice(&body)
        .map_err(|_| ApiError::bad_request("invalid_body", "expected { signed_at, nonce, signature }"))?;
    let refused = || ApiError::unauthorized("reauth_refused", "re-authentication refused");
    let at = now();
    if !reauth::signed_at_is_fresh(&req.signed_at, at) || !reauth::nonce_is_well_formed(&req.nonce) {
        return Err(refused());
    }
    let conn = state.db()?;
    let Some(row) = store::mailbox(&conn, &mailbox_id)? else {
        return Err(refused());
    };
    let key = VerifyingKey::from_base64(&row.box_sig_pubkey).map_err(|e| {
        tracing::error!(error = %e, "stored box key does not parse");
        ApiError::internal("stored box key is unreadable")
    })?;
    let tx = conn.unchecked_transaction()?;
    store::purge_expired_nonces(&tx, &to_rfc3339(&at))?;
    let keep_until = at + chrono::Duration::seconds(2 * reauth::MAX_SKEW_SECS);
    if !store::record_nonce(&tx, &mailbox_id, &req.nonce, &to_rfc3339(&keep_until))? {
        return Err(refused());
    }
    req.signature
        .verify(&key, &reauth::signing_bytes(&mailbox_id, &req.nonce, &req.signed_at))
        .map_err(|_| refused())?;
    store::supersede_tokens(&tx, &mailbox_id)?;
    let issued = auth::issue_token(&state, &tx, &mailbox_id)?;
    tx.commit()?;
    tracing::info!("mailbox re-authenticated with its box key");
    Ok(Json(RotateResponse { token: issued.token, token_expires_at: issued.expires_at }))
}

/// Receipt returned by a drop (202 stored, 200 replayed).
#[derive(Debug, Serialize, Deserialize)]
pub struct DropResponse {
    /// The receipt the receiving side acks with.
    pub receipt_id: String,
}

/// `POST /v1/mailboxes/{mailbox_id}/drop` (boxToken bound to that mailbox).
pub async fn box_drop(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let conn = state.db()?;
    auth::authenticate_box_for(&state, &conn, &headers, &mailbox_id)?;
    let row = store::mailbox(&conn, &mailbox_id)?.ok_or_else(|| ApiError::not_found("mailbox is not registered"))?;
    let key = VerifyingKey::from_base64(&row.box_sig_pubkey).map_err(|e| {
        tracing::error!(%mailbox_id, error = %e, "stored box key does not parse");
        ApiError::internal("stored box key is unreadable")
    })?;
    receive(&conn, &mailbox_id, &body, Sender::Box, &key, Direction::ToLayer1)
}

/// `POST /v1/layer1/drop/{mailbox_id}` (layer1Token): an envelope signed by
/// Layer-1's own key with `sender: layer1` → 202; unknown mailbox → 404.
pub async fn layer1_drop(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    auth::authenticate_layer1(&state, &headers)?;
    let conn = state.db()?;
    if store::mailbox(&conn, &mailbox_id)?.is_none() {
        return Err(ApiError::not_found("mailbox is not registered"));
    }
    let key = state.layer1_keys().verifying_key();
    receive(&conn, &mailbox_id, &body, Sender::Layer1, &key, Direction::ToBox)
}

/// The drop pipeline shared by both sides, in the brief's order: size (413)
/// → schema (400) → `mailbox_id` matches the path (400) → sender matches the
/// side and the message type (400) → signature verifies with `key` (401,
/// R27) → idempotent replay (200, original receipt) → stored (202).
fn receive(
    conn: &rusqlite::Connection,
    mailbox_id: &str,
    body: &[u8],
    side: Sender,
    key: &VerifyingKey,
    direction: Direction,
) -> Result<Response, ApiError> {
    Envelope::check_size_bytes(body.len())
        .map_err(|e| ApiError::too_large(format!("{e}; the serialised envelope must be at most {} bytes", md_core::MAX_ENVELOPE_BYTES)))?;
    let envelope = Envelope::from_json_bytes(body).map_err(|e| match e {
        EnvelopeError::TooLarge { .. } => ApiError::too_large(e.to_string()),
        EnvelopeError::Json(_) => ApiError::bad_request("invalid_envelope", "body is not JSON"),
        other => ApiError::bad_request("invalid_envelope", format!("envelope fails its schema: {other}")),
    })?;
    if envelope.mailbox_id != mailbox_id {
        return Err(ApiError::bad_request("mailbox_mismatch", "envelope mailbox_id does not match the path"));
    }
    if envelope.sender != side {
        return Err(ApiError::bad_request("wrong_sender", format!("this route carries envelopes with sender {side}")));
    }
    if envelope.message_type.expected_sender() != side {
        return Err(ApiError::bad_request(
            "wrong_sender",
            format!("message type {} is sent by {}", envelope.message_type, envelope.message_type.expected_sender()),
        ));
    }
    envelope
        .verify(key)
        .map_err(|_| ApiError::unauthorized("bad_signature", "envelope signature does not verify with the registered key"))?;

    if let Some(receipt_id) = store::receipt_for(conn, mailbox_id, &envelope.idempotency_key)? {
        return Ok((StatusCode::OK, Json(DropResponse { receipt_id })).into_response());
    }
    let receipt_id = uuid::Uuid::new_v4().to_string();
    let envelope_json = serde_json::to_string(&envelope).map_err(|e| {
        tracing::error!(error = %e, "envelope re-serialisation failed");
        ApiError::internal("envelope serialisation failed")
    })?;
    match store::insert_message(conn, &receipt_id, mailbox_id, direction, &envelope.idempotency_key, &envelope_json) {
        Ok(()) => Ok((StatusCode::ACCEPTED, Json(DropResponse { receipt_id })).into_response()),
        Err(rusqlite::Error::SqliteFailure(err, _)) if err.code == rusqlite::ErrorCode::ConstraintViolation => {
            // Lost a race with a concurrent replay: answer with its receipt.
            let receipt_id = store::receipt_for(conn, mailbox_id, &envelope.idempotency_key)?
                .ok_or_else(|| ApiError::internal("replay lookup failed"))?;
            Ok((StatusCode::OK, Json(DropResponse { receipt_id })).into_response())
        }
        Err(e) => Err(e.into()),
    }
}

/// Query of a pickup: `?limit=` (default 100, at most 1000).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PickupQuery {
    /// How many messages at most.
    pub limit: Option<usize>,
}

impl PickupQuery {
    fn limit(&self) -> usize {
        self.limit.unwrap_or(DEFAULT_PICKUP_LIMIT).clamp(1, MAX_PICKUP_LIMIT)
    }
}

/// One picked-up message: the receipt to ack with and the envelope.
#[derive(Debug, Serialize, Deserialize)]
pub struct PickedMessage {
    /// Ack with this.
    pub receipt_id: String,
    /// The envelope exactly as dropped.
    pub envelope: Value,
}

/// Response of both pickups.
#[derive(Debug, Serialize, Deserialize)]
pub struct PickupResponse {
    /// Oldest first, not yet acked.
    pub messages: Vec<PickedMessage>,
}

fn pickup(conn: &rusqlite::Connection, direction: Direction, mailbox_id: Option<&str>, limit: usize) -> Result<PickupResponse, ApiError> {
    let mut messages = Vec::new();
    for m in store::pending(conn, direction, mailbox_id, limit)? {
        let envelope = serde_json::from_str(&m.envelope_json).map_err(|e| {
            tracing::error!(receipt_id = %m.receipt_id, error = %e, "stored envelope is not JSON");
            ApiError::internal("stored envelope is unreadable")
        })?;
        messages.push(PickedMessage { receipt_id: m.receipt_id, envelope });
    }
    Ok(PickupResponse { messages })
}

/// `GET /v1/mailboxes/{mailbox_id}/pickup` (boxToken): messages addressed
/// to the box (`sender: layer1`) not yet acked by it.
pub async fn box_pickup(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    Query(q): Query<PickupQuery>,
    headers: HeaderMap,
) -> Result<Json<PickupResponse>, ApiError> {
    let conn = state.db()?;
    auth::authenticate_box_for(&state, &conn, &headers, &mailbox_id)?;
    Ok(Json(pickup(&conn, Direction::ToBox, Some(&mailbox_id), q.limit())?))
}

/// `GET /v1/layer1/pickup?limit=` (layer1Token): box-sent messages not yet
/// acked by Layer-1, across every mailbox, oldest first.
pub async fn layer1_pickup(
    State(state): State<AppState>,
    Query(q): Query<PickupQuery>,
    headers: HeaderMap,
) -> Result<Json<PickupResponse>, ApiError> {
    auth::authenticate_layer1(&state, &headers)?;
    let conn = state.db()?;
    Ok(Json(pickup(&conn, Direction::ToLayer1, None, q.limit())?))
}

/// Body of both acks (closed).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AckRequest {
    /// Receipts to mark delivered.
    pub receipt_ids: Vec<String>,
}

/// Response of both acks.
#[derive(Debug, Serialize, Deserialize)]
pub struct AckResponse {
    /// How many receipts were newly acked (unknown or already-acked ones are ignored).
    pub acked: usize,
}

fn parse_ack(body: &[u8]) -> Result<AckRequest, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::bad_request("invalid_body", "expected { receipt_ids: [..] }"))
}

/// `POST /v1/mailboxes/{mailbox_id}/ack` (boxToken): ack messages the box
/// picked up; receipts of other mailboxes are ignored.
pub async fn box_ack(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<AckResponse>, ApiError> {
    let req = parse_ack(&body)?;
    let conn = state.db()?;
    auth::authenticate_box_for(&state, &conn, &headers, &mailbox_id)?;
    let acked = store::ack(&conn, Direction::ToBox, Some(&mailbox_id), &req.receipt_ids)?;
    Ok(Json(AckResponse { acked }))
}

/// `POST /v1/layer1/ack` (layer1Token): ack box-sent messages after Layer-1
/// stored them durably.
pub async fn layer1_ack(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Result<Json<AckResponse>, ApiError> {
    auth::authenticate_layer1(&state, &headers)?;
    let req = parse_ack(&body)?;
    let conn = state.db()?;
    let acked = store::ack(&conn, Direction::ToLayer1, None, &req.receipt_ids)?;
    Ok(Json(AckResponse { acked }))
}

/// Response of `GET /v1/layer1/mailboxes/{mailbox_id}/keys`.
#[derive(Debug, Serialize, Deserialize)]
pub struct KeysResponse {
    /// Base64 ML-DSA-65 verifying key (to verify box signatures, R27).
    pub box_sig_pubkey: String,
    /// Base64 ML-KEM-768 public key (to seal replies to the box, R27).
    pub box_kem_pubkey: String,
}

/// Response of `POST /v1/admin/setup-codes`.
#[derive(Debug, Serialize, Deserialize)]
pub struct SetupCodeResponse {
    /// A fresh one-time code (16 random bytes, base64url); shown once.
    pub setup_code: String,
}

/// `POST /v1/admin/setup-codes` (adminToken): allocate a fresh one-time
/// setup code and insert it into `setup_codes` (R116: the hosting
/// controller draws one per activated customer container and hands it to
/// the container as `MD_SETUP_CODE`; A-4 one-shot codes stand in for
/// factory-pressed keys, R68). Consumed exactly once by
/// `POST /v1/mailboxes/setup`; a second use answers 409 there.
pub async fn admin_allocate_setup_code(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, ApiError> {
    auth::authenticate_admin(&state, &headers)?;
    let conn = state.db()?;
    // 128 random bits: a collision is not expected; the loop is a formality.
    for _ in 0..8 {
        let code = auth::fresh_setup_code()?;
        if store::allocate_setup_code(&conn, &code)? {
            tracing::info!("setup code allocated");
            return Ok((StatusCode::CREATED, Json(SetupCodeResponse { setup_code: code })).into_response());
        }
    }
    Err(ApiError::internal("could not allocate a fresh setup code"))
}

/// `GET /v1/layer1/mailboxes/{mailbox_id}/keys` (layer1Token).
pub async fn layer1_keys(
    State(state): State<AppState>,
    Path(mailbox_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<KeysResponse>, ApiError> {
    auth::authenticate_layer1(&state, &headers)?;
    let conn = state.db()?;
    let row = store::mailbox(&conn, &mailbox_id)?.ok_or_else(|| ApiError::not_found("mailbox is not registered"))?;
    Ok(Json(KeysResponse { box_sig_pubkey: row.box_sig_pubkey, box_kem_pubkey: row.box_kem_pubkey }))
}
