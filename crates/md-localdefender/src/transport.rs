//! Mailbox transport for the box: setup (A-4), token rotation (R67),
//! re-authentication with the box key once a token has expired (R67, R68),
//! sealing + signing + dropping a message (R27), and picking up replies
//! (R106).
//!
//! R27 / REQ-SEC-04: every payload is sealed to Layer-1's ML-KEM-768 key and
//! every envelope is signed with the box's ML-DSA-65 key; nothing classical.
//! R105: the `mailbox_id` lives in the session only; no log line here names
//! it, the token or the pseudonym.

use crate::mailbox::{MailboxError, ReauthRequest};
use crate::session::MailboxSession;
use crate::state::{AppError, AppState};
use md_core::audit::EventType;
use md_core::pq::{KemPublicKey, SignatureBlock, VerifyingKey};
use md_core::reauth;
use md_core::time::now_rfc3339;
use md_core::{Envelope, MessageType, Sender};
use serde_json::{json, Value};

/// A fixed category of a failed mailbox operation for logs and stores
/// (`transport`, `refused:<status>`, `decode`, `no_session`, `internal`):
/// never the error text (F8: a transport error quotes the mailbox URL).
pub fn failure_category(e: &AppError) -> String {
    match e {
        AppError::Mailbox(m) => m.category(),
        AppError::NoSession => "no_session".to_string(),
        _ => "internal".to_string(),
    }
}

/// Register the box with the mailbox using `MD_SETUP_CODE` when no session
/// exists yet (A-4 / R68 stand-in for factory-pressed keys). Returns `true`
/// when a setup call was made and succeeded.
pub async fn ensure_session(state: &AppState) -> Result<bool, AppError> {
    if state.session().is_some() {
        return Ok(false);
    }
    let id = state.identity()?;
    let cfg = state.cfg();
    if cfg.setup_code.is_empty() {
        return Err(AppError::Other("MD_SETUP_CODE is empty; cannot register with the mailbox".into()));
    }
    let sig_b64 = id.verifying_key().to_base64();
    let kem_b64 = id.kem_public_key().to_base64();
    let resp = state.client().setup(&cfg.setup_code, &sig_b64, &kem_b64).await?;
    let session = MailboxSession {
        mailbox_id: resp.mailbox_id,
        token: resp.token,
        token_expires_at: resp.token_expires_at,
        layer1_sig_pubkey: VerifyingKey::from_base64(&resp.layer1_sig_pubkey)?,
        layer1_kem_pubkey: KemPublicKey::from_base64(&resp.layer1_kem_pubkey)?,
        registered_at: now_rfc3339(),
    };
    state.set_session(session)?;
    tracing::info!("registered with the mailbox");
    Ok(true)
}

/// Rotate the mailbox token (R67) and append `token.rotated`.
pub async fn rotate_token(state: &AppState) -> Result<(), AppError> {
    let session = state.session().ok_or(AppError::NoSession)?;
    let resp = state.client().rotate(&session.token).await?;
    let mut next = session;
    next.token = resp.token;
    next.token_expires_at = resp.token_expires_at.clone();
    state.set_session(next)?;
    state.append_audit(EventType::TokenRotated, json!({ "token_expires_at": resp.token_expires_at }))?;
    tracing::info!("mailbox token rotated");
    Ok(())
}

/// R67 / R68: recover from an expired (or otherwise refused) token without a
/// shared secret — sign a fresh nonce with the box's registered ML-DSA-65
/// key, hand the claim to `POST /v1/mailboxes/{id}/reauth`, replace the
/// session token and append `token.rotated` with `reason: reauth`.
pub async fn reauthenticate(state: &AppState) -> Result<(), AppError> {
    let session = state.session().ok_or(AppError::NoSession)?;
    let nonce = reauth::fresh_nonce()?;
    let signed_at = now_rfc3339();
    let signature = SignatureBlock::sign(&state.identity()?.sig, &reauth::signing_bytes(&session.mailbox_id, &nonce, &signed_at))?;
    let request = ReauthRequest { signed_at, nonce, signature };
    let resp = state.client().reauth(&session.mailbox_id, &request).await?;
    let mut next = session;
    next.token = resp.token;
    next.token_expires_at = resp.token_expires_at.clone();
    state.set_session(next)?;
    state.append_audit(EventType::TokenRotated, json!({ "reason": "reauth", "token_expires_at": resp.token_expires_at }))?;
    tracing::info!("mailbox token recovered by re-authentication with the box key");
    Ok(())
}

/// Rotate the token; when the mailbox refuses the current token for the
/// rotation itself (expired, R67), re-authenticate with the box key instead.
/// Never panics; a failure is returned so the caller retries on its cadence
/// (the warning names a category, never an identifier).
pub async fn rotate_or_reauthenticate(state: &AppState) -> Result<(), AppError> {
    match rotate_token(state).await {
        Ok(()) => Ok(()),
        Err(AppError::Mailbox(MailboxError::Unauthorized)) => {
            tracing::warn!("mailbox refused the token for rotation; re-authenticating with the box key");
            reauthenticate(state).await.inspect_err(|e| {
                tracing::warn!(category = %failure_category(e), "re-authentication failed; will retry");
            })
        }
        Err(e) => Err(e),
    }
}

/// Build a sealed, signed envelope for `payload` with a caller-chosen
/// `idempotency_key` (so an outbox retry replays safely at the mailbox).
pub fn build_envelope(
    state: &AppState,
    session: &MailboxSession,
    message_type: MessageType,
    payload: &Value,
    idempotency_key: &str,
) -> Result<Envelope, AppError> {
    let identity = state.identity()?;
    let mut env = Envelope::build(
        &session.mailbox_id,
        message_type,
        Sender::Box,
        payload,
        &session.layer1_kem_pubkey,
        &identity.sig,
    )?;
    if env.idempotency_key != idempotency_key {
        env.idempotency_key = idempotency_key.to_string();
        env.signature = SignatureBlock::sign(&identity.sig, &env.signing_bytes()?)?;
    }
    Ok(env)
}

/// Seal, sign and drop one message into the box's mailbox. On a 401 the
/// token is rotated once — or, when the mailbox refuses the rotation too,
/// recovered by re-authentication (R67, R68) — and the drop retried. Errors
/// are typed so the caller can queue (`consent.update`), write locally
/// (`anchor.record`) or drop (`telemetry.feed`) and retry on its cadence.
pub async fn drop_message(
    state: &AppState,
    message_type: MessageType,
    payload: &Value,
    idempotency_key: &str,
) -> Result<crate::mailbox::DropReceipt, AppError> {
    let session = state.session().ok_or(AppError::NoSession)?;
    let env = build_envelope(state, &session, message_type, payload, idempotency_key)?;
    match state.client().drop_envelope(&session.mailbox_id, &session.token, &env).await {
        Ok(r) => Ok(r),
        Err(MailboxError::Unauthorized) => {
            tracing::warn!("mailbox refused the token; recovering it and retrying once");
            rotate_or_reauthenticate(state).await?;
            let fresh = state.session().ok_or(AppError::NoSession)?;
            Ok(state.client().drop_envelope(&fresh.mailbox_id, &fresh.token, &env).await?)
        }
        Err(e) => Err(e.into()),
    }
}

/// Pick up Layer-1 replies (R106): verify the Layer-1 signature, open the
/// payload with the box's KEM key, keep `service.reply` bodies in the inbox
/// and acknowledge. Returns the number of messages handled.
pub async fn pickup_replies(state: &AppState) -> Result<usize, AppError> {
    let session = state.session().ok_or(AppError::NoSession)?;
    let identity = state.identity()?;
    let picked = state.client().pickup(&session.mailbox_id, &session.token).await?;
    let mut receipts = Vec::new();
    let mut handled = 0usize;
    for m in picked {
        if let Some(r) = &m.receipt_id {
            receipts.push(r.clone());
        }
        if m.envelope.sender != Sender::Layer1 {
            tracing::warn!("pickup: envelope not from layer1; ignored");
            continue;
        }
        if let Err(e) = m.envelope.verify(&session.layer1_sig_pubkey) {
            tracing::warn!(error = %e, "pickup: envelope does not verify; ignored");
            continue;
        }
        match m.envelope.open_payload(&identity.kem) {
            Ok(payload) => {
                if m.envelope.message_type == MessageType::ServiceReply {
                    state.push_inbox(json!({ "received_at": now_rfc3339(), "reply": payload }));
                }
                handled += 1;
            }
            Err(e) => tracing::warn!(error = %e, "pickup: payload does not open; ignored"),
        }
    }
    if !receipts.is_empty() {
        state.client().ack(&session.mailbox_id, &session.token, &receipts).await?;
    }
    Ok(handled)
}
