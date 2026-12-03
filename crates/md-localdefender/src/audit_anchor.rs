//! Anchoring of the audit-chain head (I10, R46): the head is signed with the
//! box's ML-DSA-65 key and anchored by growth (`MD_ANCHOR_EVERY_EVENTS`) and
//! by bounded interval (`MD_ANCHOR_MAX_INTERVAL_SECS`). A successful drop
//! appends `anchor.sent`; when the mailbox is unreachable the record goes
//! to the local anchor file (`MD_LOCAL_ANCHOR_PATH`, the removable-media
//! stand-in) with an `anchor.local` event and is retried on the next tick.
//! The customer-app target of I20 is served as `GET /v1/audit/head`.

use crate::state::{lock, AppError, AppState};
use crate::transport;
use md_core::audit::EventType;
use md_core::messages::AnchorRecord;
use md_core::MessageType;
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant};

/// Where an anchor went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorOutcome {
    /// Dropped into the mailbox (`anchor.sent`).
    Sent {
        /// Chain length anchored.
        chain_length: u64,
    },
    /// Written to the local anchor file (`anchor.local`).
    Local {
        /// Chain length anchored.
        chain_length: u64,
    },
    /// Mailbox unreachable and the head is already anchored locally; the
    /// retry stays pending.
    Pending,
}

/// The signed head (R46) — the same record `GET /v1/audit/head` serves.
pub fn signed_head(state: &AppState) -> Result<AnchorRecord, AppError> {
    let identity = state.identity()?;
    Ok(lock(&state.inner().audit).signed_head(&identity.sig, &identity.pseudonym_hex)?)
}

/// Append one anchor record to the local anchor file (JSON lines).
pub fn write_local_anchor(path: &Path, record: &AnchorRecord) -> Result<(), AppError> {
    use std::io::Write as _;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
        }
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|e| AppError::io(path, e))?;
    let line = serde_json::to_string(record)?;
    f.write_all(line.as_bytes()).map_err(|e| AppError::io(path, e))?;
    f.write_all(b"\n").map_err(|e| AppError::io(path, e))?;
    Ok(())
}

/// Read every record of the local anchor file (empty when absent).
pub fn read_local_anchors(path: &Path) -> Result<Vec<AnchorRecord>, AppError> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(AppError::io(path, e)),
    };
    text.lines().filter(|l| !l.trim().is_empty()).map(|l| Ok(serde_json::from_str(l)?)).collect()
}

/// Anchor the current head now: try the mailbox; on failure write locally
/// (unless the head is already locally anchored and only waits for retry).
pub async fn anchor_once(state: &AppState, reason: &str) -> Result<AnchorOutcome, AppError> {
    let record = signed_head(state)?;
    let payload = serde_json::to_value(&record)?;
    let idempotency_key = uuid::Uuid::new_v4().to_string();
    match transport::drop_message(state, MessageType::AnchorRecord, &payload, &idempotency_key).await {
        Ok(receipt) => {
            state.append_audit(
                EventType::AnchorSent,
                json!({ "chain_length": record.chain_length, "head_hash": record.head_hash, "receipt_id": receipt.receipt_id, "reason": reason }),
            )?;
            let len = state.audit_len()?;
            let mut a = lock(&state.inner().anchor);
            a.last_anchored_len = len;
            a.last_anchor_at = Instant::now();
            a.retry_pending = false;
            a.sent_count += 1;
            Ok(AnchorOutcome::Sent { chain_length: record.chain_length })
        }
        Err(e) => {
            let len_now = state.audit_len()?;
            {
                let a = lock(&state.inner().anchor);
                if a.retry_pending && len_now == a.last_local_len {
                    tracing::debug!(error = %e, "anchor retry failed; head already anchored locally");
                    return Ok(AnchorOutcome::Pending);
                }
            }
            tracing::warn!(error = %e, "anchor not delivered; writing the local anchor record");
            let path = state.cfg().local_anchor_path();
            write_local_anchor(&path, &record)?;
            state.append_audit(
                EventType::AnchorLocal,
                json!({ "chain_length": record.chain_length, "head_hash": record.head_hash, "path": path.display().to_string(), "reason": reason }),
            )?;
            let len = state.audit_len()?;
            let mut a = lock(&state.inner().anchor);
            a.last_anchored_len = len;
            a.last_local_len = len;
            a.last_anchor_at = Instant::now();
            a.retry_pending = true;
            a.local_count += 1;
            Ok(AnchorOutcome::Local { chain_length: record.chain_length })
        }
    }
}

/// Decide whether an anchor is due (R46: growth or bounded interval, or a
/// pending local anchor to retry). Returns the reason.
pub fn anchor_due(state: &AppState) -> Result<Option<&'static str>, AppError> {
    let len = state.audit_len()?;
    let cfg = state.cfg();
    let a = lock(&state.inner().anchor);
    if len > 0 && len.saturating_sub(a.last_anchored_len) >= cfg.anchor_every_events {
        return Ok(Some("growth"));
    }
    if len > 0 && a.last_anchor_at.elapsed() >= Duration::from_secs(cfg.anchor_max_interval_secs) {
        return Ok(Some("interval"));
    }
    if a.retry_pending {
        return Ok(Some("retry"));
    }
    Ok(None)
}

/// Background loop: wakes on every audit append and on a timer, anchors
/// when due.
pub async fn anchor_loop(state: AppState) {
    let cfg = state.cfg();
    let tick = Duration::from_millis(cfg.retry_interval_ms.min(cfg.anchor_max_interval_secs.saturating_mul(1000)).max(50));
    loop {
        tokio::select! {
            _ = state.inner().audit_notify.notified() => {}
            _ = tokio::time::sleep(tick) => {}
        }
        match anchor_due(&state) {
            Ok(Some(reason)) => match anchor_once(&state, reason).await {
                Ok(AnchorOutcome::Sent { chain_length }) => tracing::info!(chain_length, reason, "anchor sent"),
                Ok(AnchorOutcome::Local { chain_length }) => tracing::info!(chain_length, reason, "anchor written locally"),
                Ok(AnchorOutcome::Pending) => {}
                Err(e) => tracing::warn!(error = %e, "anchoring failed"),
            },
            Ok(None) => {}
            Err(e) => tracing::warn!(error = %e, "anchor check failed"),
        }
    }
}
