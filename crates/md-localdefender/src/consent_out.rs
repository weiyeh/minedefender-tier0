//! Consent projection, box side (I15): after every switch change build a
//! `consent.update` with the next `consent_seq`, seal + sign + drop it
//! (`consent.sent` audit event); when the mailbox is unreachable, queue it
//! in `outbox.db` and retry in order (R25: the box is the source of truth
//! and wins any disagreement — Layer-1 applies only a greater `consent_seq`).

use crate::state::{lock, AppError, AppState};
use crate::transport;
use md_core::audit::EventType;
use md_core::MessageType;
use serde_json::json;
use std::time::Duration;

/// Where a consent update went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsentOutcome {
    /// Dropped into the mailbox; `consent.sent` appended.
    Sent {
        /// The sequence number carried.
        consent_seq: u64,
        /// The mailbox receipt.
        receipt_id: String,
    },
    /// Queued in the outbox for retry.
    Queued {
        /// The sequence number carried.
        consent_seq: u64,
        /// Outbox row id.
        outbox_id: i64,
    },
}

impl ConsentOutcome {
    /// `"sent"` or `"queued"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ConsentOutcome::Sent { .. } => "sent",
            ConsentOutcome::Queued { .. } => "queued",
        }
    }

    /// The sequence number carried.
    pub fn consent_seq(&self) -> u64 {
        match self {
            ConsentOutcome::Sent { consent_seq, .. } | ConsentOutcome::Queued { consent_seq, .. } => *consent_seq,
        }
    }
}

/// Build and send the `consent.update` for the whole switchboard (R7, R25),
/// queuing it when the drop fails. `reason` is recorded in `consent.sent`.
pub async fn send_consent_update(state: &AppState, reason: &str) -> Result<ConsentOutcome, AppError> {
    let (consent_seq, update) = state.build_consent_update()?;
    let payload = serde_json::to_value(&update)?;
    let idempotency_key = uuid::Uuid::new_v4().to_string();
    match transport::drop_message(state, MessageType::ConsentUpdate, &payload, &idempotency_key).await {
        Ok(receipt) => {
            state.append_audit(
                EventType::ConsentSent,
                json!({ "consent_seq": consent_seq, "receipt_id": receipt.receipt_id, "reason": reason, "classes": update.switches.len() }),
            )?;
            Ok(ConsentOutcome::Sent { consent_seq, receipt_id: receipt.receipt_id })
        }
        Err(e) => {
            tracing::warn!(error = %e, consent_seq, "consent.update not delivered; queued in the outbox");
            let entry = lock(&state.inner().outbox).enqueue(MessageType::ConsentUpdate, &payload, &idempotency_key)?;
            Ok(ConsentOutcome::Queued { consent_seq, outbox_id: entry.id })
        }
    }
}

/// Deliver queued messages in order; stops at the first transient failure
/// so `consent_seq` order is preserved. A message the mailbox refuses for
/// good (4xx other than 401) is dropped with an error log — a retry cannot
/// cure it. Returns the number delivered.
pub async fn flush_outbox(state: &AppState) -> Result<usize, AppError> {
    if state.session().is_none() {
        return Ok(0);
    }
    let pending = lock(&state.inner().outbox).pending(100)?;
    let mut delivered = 0usize;
    for entry in pending {
        match transport::drop_message(state, entry.message_type, &entry.payload, &entry.idempotency_key).await {
            Ok(receipt) => {
                lock(&state.inner().outbox).remove(entry.id)?;
                if entry.message_type == MessageType::ConsentUpdate {
                    let consent_seq = entry.payload.get("consent_seq").and_then(|v| v.as_u64()).unwrap_or(0);
                    state.append_audit(
                        EventType::ConsentSent,
                        json!({ "consent_seq": consent_seq, "receipt_id": receipt.receipt_id, "reason": "outbox-retry", "attempts": entry.attempts + 1 }),
                    )?;
                }
                delivered += 1;
            }
            Err(AppError::Mailbox(ref m)) if !m.is_transient() => {
                tracing::error!(error = %m, outbox_id = entry.id, "mailbox refused a queued message for good; dropping it");
                lock(&state.inner().outbox).remove(entry.id)?;
            }
            Err(e) => {
                // F8: a category, never the error text (which would quote the mailbox URL).
                let category = transport::failure_category(&e);
                lock(&state.inner().outbox).record_failure(entry.id, &category)?;
                tracing::debug!(category = %category, outbox_id = entry.id, "outbox retry failed; will retry");
                break;
            }
        }
    }
    Ok(delivered)
}

/// Background loop: flush the outbox every `MD_RETRY_INTERVAL_MS`.
pub async fn outbox_loop(state: AppState) {
    let tick = Duration::from_millis(state.cfg().retry_interval_ms);
    loop {
        tokio::time::sleep(tick).await;
        match flush_outbox(&state).await {
            Ok(n) if n > 0 => tracing::info!(delivered = n, "outbox flushed"),
            Ok(_) => {}
            Err(e) => tracing::warn!(error = %e, "outbox flush failed"),
        }
    }
}
