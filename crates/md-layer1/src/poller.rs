//! The background poller (BRIEF "Layer-1 spine": pickup → verify → open →
//! validate → dispatch → ack after durable store; a failing message is
//! recorded in `refused` and acked; the loop never retries it and never
//! crashes).

use crate::dispatch::process_envelope;
use crate::AppState;
use std::time::Duration;
use tokio::task::JoinHandle;

/// Counts of one poll pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollSummary {
    /// Envelopes dispatched and acked.
    pub dispatched: usize,
    /// Envelopes refused (recorded) and acked.
    pub refused: usize,
    /// Envelopes left unacked for the next pass (transient failures).
    pub deferred: usize,
}

/// One pass over `GET /v1/layer1/pickup`: every picked-up envelope is
/// processed; dispatched and permanently refused ones are acked together.
/// Never panics: every failure is logged and counted.
pub async fn poll_once(state: &AppState) -> PollSummary {
    let mut summary = PollSummary::default();
    let picked = match state.client.pickup(state.cfg.pickup_limit).await {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!(error = %e, "pickup failed; will retry");
            return summary;
        }
    };
    let mut ack_ids: Vec<String> = Vec::with_capacity(picked.len());
    for item in picked {
        match process_envelope(state, &item.receipt_id, &item.envelope).await {
            Ok(d) => {
                tracing::info!(receipt_id = %item.receipt_id, message_type = %item.envelope.message_type, outcome = ?outcome_name(&d), "dispatched");
                summary.dispatched += 1;
                ack_ids.push(item.receipt_id);
            }
            Err(r) if r.transient => {
                tracing::warn!(receipt_id = %r.receipt_id, message_type = %r.message_type, reason = %r.reason, "deferred (transient)");
                summary.deferred += 1;
            }
            Err(r) => {
                // Durable record first, then ack (BRIEF: ack after durable store).
                match state.store.record_refused(
                    &r.receipt_id,
                    Some(r.message_type.as_str()),
                    &r.reason,
                ) {
                    Ok(()) => {
                        tracing::info!(receipt_id = %r.receipt_id, message_type = %r.message_type, reason = %r.reason, "refused");
                        summary.refused += 1;
                        ack_ids.push(r.receipt_id);
                    }
                    Err(e) => {
                        tracing::warn!(receipt_id = %r.receipt_id, error = %e, "could not record refusal; will retry");
                        summary.deferred += 1;
                    }
                }
            }
        }
    }
    if !ack_ids.is_empty() {
        if let Err(e) = state.client.ack(ack_ids).await {
            tracing::warn!(error = %e, "ack failed; messages will be picked up again");
        }
    }
    summary
}

fn outcome_name(d: &crate::dispatch::Dispatched) -> &'static str {
    use crate::dispatch::Dispatched::*;
    match d {
        ConsentApplied { .. } => "consent_applied",
        AnchorStored { .. } => "anchor_stored",
        TransactionCreated { .. } => "transaction_created",
        TelemetryStored { .. } => "telemetry_stored",
    }
}

/// Spawn the poll loop: [`poll_once`] every `MD_POLL_INTERVAL_MS`. Abort the
/// handle to stop it.
pub fn spawn_poller(state: AppState) -> JoinHandle<()> {
    let interval = Duration::from_millis(state.cfg.poll_interval_ms.max(1));
    tokio::spawn(async move {
        loop {
            let _ = poll_once(&state).await;
            tokio::time::sleep(interval).await;
        }
    })
}
