//! Per-envelope processing: the checks and the dispatch rules of the brief
//! ("Background poller"), usable without the poll loop so tests and the
//! acceptance suite can drive one envelope at a time.
//!
//! Order of checks for one picked-up envelope:
//! 1. `sender` must be `box` and the type must flow box → layer1 (R24, R106);
//! 2. size bound (I19);
//! 3. the box's registered signing key (cached per mailbox) verifies the
//!    envelope signature, `key_id` included (R27, R67);
//! 4. the sealed payload opens with Layer-1's KEM key and validates against
//!    the type's closed schema (R27, I19);
//! 5. the pseudonym named in the payload is unbound, or bound to exactly
//!    this signing key and mailbox (R24, R27: the first accepted message
//!    binds a pseudonym; another box cannot write under it);
//! 6. the typed dispatch rule (R25 / R46 / R105 / R43).
//!
//! Any failure yields a [`Refusal`]; a permanent one is recorded in `refused`
//! and acked by the poller, a transient one (mailbox or store unavailable) is
//! left unacked and retried on the next poll.

use crate::client::ClientError;
use crate::store::{AnchorOutcome, BindingCheck, ConsentOutcome, StoreError};
use crate::AppState;
use md_core::envelope::EnvelopeError;
use md_core::messages::{self, Message, MessageError};
use md_core::{Envelope, MessageType, Sender};

/// What a successfully processed envelope did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dispatched {
    /// I15: the projection now holds this `consent_seq` (R25).
    ConsentApplied {
        /// The box's pseudonym.
        pseudonym: String,
        /// The applied sequence number.
        consent_seq: u64,
    },
    /// I10: a signed, non-regressed chain head was stored (R46).
    AnchorStored {
        /// The box's pseudonym.
        pseudonym: String,
        /// The anchored chain length.
        chain_length: u64,
    },
    /// I14: a transaction row with fresh ids was created (R105).
    TransactionCreated {
        /// Layer-1's transaction id.
        transaction_id: String,
        /// The fresh customer id Layer-2 will see.
        customer_id: String,
    },
    /// I8: the feed's metrics were stored (R43).
    TelemetryStored {
        /// How many metrics.
        metrics: usize,
    },
}

/// Why an envelope was not dispatched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The mailbox receipt.
    pub receipt_id: String,
    /// The declared message type.
    pub message_type: MessageType,
    /// Human-readable reason (recorded in `refused`).
    pub reason: String,
    /// True when the failure is Layer-1's or the mailbox's (retry later),
    /// false when the message itself failed a check (record and ack).
    pub transient: bool,
}

impl Refusal {
    fn permanent(receipt_id: &str, message_type: MessageType, reason: impl Into<String>) -> Self {
        Self {
            receipt_id: receipt_id.to_owned(),
            message_type,
            reason: reason.into(),
            transient: false,
        }
    }

    fn transient(receipt_id: &str, message_type: MessageType, reason: impl Into<String>) -> Self {
        Self {
            receipt_id: receipt_id.to_owned(),
            message_type,
            reason: reason.into(),
            transient: true,
        }
    }

    /// R105: the reason is built from [`ClientError::safe_reason`], never
    /// from the error's own text (which may quote a URL with the mailbox_id);
    /// it ends up in the `refused` table and in logs.
    fn from_client(receipt_id: &str, message_type: MessageType, e: ClientError) -> Self {
        let reason = format!("mailbox: {}", e.safe_reason());
        if e.is_transient() {
            Self::transient(receipt_id, message_type, reason)
        } else {
            Self::permanent(receipt_id, message_type, reason)
        }
    }

    fn from_store(receipt_id: &str, message_type: MessageType, e: StoreError) -> Self {
        Self::transient(receipt_id, message_type, format!("store: {e}"))
    }
}

/// Name the failing check so the reason is greppable (`schema:`, `signature:`, …).
fn envelope_reason(context: &str, e: &EnvelopeError) -> String {
    match e {
        EnvelopeError::Schema(s) | EnvelopeError::Message(MessageError::Schema(s)) => {
            format!("schema: {s}")
        }
        EnvelopeError::Message(m) => format!("{context}: {m}"),
        other => format!("{context}: {other}"),
    }
}

fn message_reason(e: &MessageError) -> String {
    match e {
        MessageError::Schema(s) => format!("schema: {s}"),
        other => format!("decode: {other}"),
    }
}

/// Process one picked-up envelope end to end (verify → open → parse →
/// dispatch) without acking; the poller acks on `Ok` and on a permanent `Err`.
pub async fn process_envelope(
    state: &AppState,
    receipt_id: &str,
    envelope: &Envelope,
) -> Result<Dispatched, Refusal> {
    let mt = envelope.message_type;

    // R24: only a box drops into Layer-1 through the mailbox; R106: service.reply flows the other way.
    if envelope.sender != Sender::Box {
        return Err(Refusal::permanent(
            receipt_id,
            mt,
            format!(
                "wrong_sender: envelope sender is {}, only a box may send to Layer-1 (R24)",
                envelope.sender
            ),
        ));
    }
    if mt.expected_sender() != Sender::Box {
        return Err(Refusal::permanent(
            receipt_id,
            mt,
            format!("wrong_direction: {mt} flows layer1 to box only (R106)"),
        ));
    }
    if let Err(e) = envelope.check_size() {
        return Err(Refusal::permanent(
            receipt_id,
            mt,
            envelope_reason("size", &e),
        ));
    }

    // R27 / R67: the signature must verify with the key the box registered at setup.
    let keys = state
        .box_keys(&envelope.mailbox_id, Some(&envelope.signature.key_id))
        .await
        .map_err(|e| Refusal::from_client(receipt_id, mt, e))?;
    if let Err(e) = envelope.verify(&keys.sig) {
        return Err(Refusal::permanent(
            receipt_id,
            mt,
            envelope_reason("signature", &e),
        ));
    }

    // R27: sealed to Layer-1's KEM key; closed schema of the type (I19).
    let payload = envelope
        .open_payload(&state.keys.kem)
        .map_err(|e| Refusal::permanent(receipt_id, mt, envelope_reason("open", &e)))?;
    let message = messages::parse(mt, &payload)
        .map_err(|e| Refusal::permanent(receipt_id, mt, message_reason(&e)))?;

    // R24 / R27: a pseudonym belongs to the key and mailbox that first used it.
    let pseudonym = match &message {
        Message::ConsentUpdate(u) => Some(u.pseudonym.clone()),
        Message::AnchorRecord(r) => Some(r.pseudonym.clone()),
        Message::AgentMessage(m) => Some(m.pseudonym.clone()),
        Message::TelemetryFeed(_) | Message::ServiceReply(_) => None,
    };
    let key_id = envelope.signature.key_id.as_str();
    if let Some(p) = &pseudonym {
        let check = state
            .store
            .check_binding(p, key_id, &envelope.mailbox_id)
            .map_err(|e| Refusal::from_store(receipt_id, mt, e))?;
        if check == BindingCheck::Other {
            return Err(Refusal::permanent(
                receipt_id,
                mt,
                "pseudonym_bound_to_other_key: this pseudonym was first used by a different box key or mailbox; only that box may write under it (R24, R27)",
            ));
        }
    }

    let outcome = dispatch_message(state, receipt_id, envelope, &keys.sig, message).await;
    if let (Ok(_), Some(p)) = (&outcome, &pseudonym) {
        // The first accepted message records the binding; later ones are no-ops.
        state
            .store
            .bind_pseudonym(p, key_id, &envelope.mailbox_id)
            .map_err(|e| Refusal::from_store(receipt_id, mt, e))?;
    }
    outcome
}

/// The typed dispatch rule of one parsed message (step 6 above).
async fn dispatch_message(
    state: &AppState,
    receipt_id: &str,
    envelope: &Envelope,
    box_sig: &md_core::pq::VerifyingKey,
    message: Message,
) -> Result<Dispatched, Refusal> {
    let mt = envelope.message_type;
    match message {
        // R25: the box wins; apply only a strictly newer consent_seq.
        Message::ConsentUpdate(update) => {
            if let Err(e) = update.switches.values().try_for_each(|s| s.check_tier0()) {
                return Err(Refusal::permanent(
                    receipt_id,
                    mt,
                    format!("tier0: {e} (R1)"),
                ));
            }
            match state
                .store
                .apply_consent(&update)
                .map_err(|e| Refusal::from_store(receipt_id, mt, e))?
            {
                ConsentOutcome::Applied => Ok(Dispatched::ConsentApplied {
                    pseudonym: update.pseudonym,
                    consent_seq: update.consent_seq,
                }),
                ConsentOutcome::Stale { stored } => {
                    let _ = state.store.bump("consent_ignored");
                    Err(Refusal::permanent(
                        receipt_id,
                        mt,
                        format!("stale_consent_seq: incoming consent_seq {} is not newer than stored {} (R25: older or equal is ignored)", update.consent_seq, stored),
                    ))
                }
            }
        }
        // R46: head_signature verifies with the box's key and the chain never shrinks.
        Message::AnchorRecord(record) => {
            if let Err(e) = record.verify(box_sig) {
                return Err(Refusal::permanent(
                    receipt_id,
                    mt,
                    format!("head_signature: {e} (R46, R27)"),
                ));
            }
            match state
                .store
                .insert_anchor(&record)
                .map_err(|e| Refusal::from_store(receipt_id, mt, e))?
            {
                AnchorOutcome::Stored => Ok(Dispatched::AnchorStored {
                    pseudonym: record.pseudonym,
                    chain_length: record.chain_length,
                }),
                AnchorOutcome::Regressed { stored } => Err(Refusal::permanent(
                    receipt_id,
                    mt,
                    format!(
                        "chain_length regressed: incoming {} is below the last stored {} (R46)",
                        record.chain_length, stored
                    ),
                )),
            }
        }
        // R105: fresh transaction_id and customer_id; the mailbox mapping stays in the table.
        Message::AgentMessage(msg) => {
            let row = state
                .store
                .insert_transaction(&envelope.mailbox_id, &msg)
                .map_err(|e| Refusal::from_store(receipt_id, mt, e))?;
            Ok(Dispatched::TransactionCreated {
                transaction_id: row.transaction_id,
                customer_id: row.customer_id,
            })
        }
        // R43 / R24: a per-device-local-only metric must never leave the box; the whole feed is refused.
        Message::TelemetryFeed(feed) => {
            if feed.has_local_only() {
                return Err(Refusal::permanent(
                    receipt_id,
                    mt,
                    "privacy_class: feed carries a per-device-local-only metric, which must never leave the box; the whole feed is refused (R43, R24)",
                ));
            }
            let n = state
                .store
                .insert_metrics(&feed)
                .map_err(|e| Refusal::from_store(receipt_id, mt, e))?;
            Ok(Dispatched::TelemetryStored { metrics: n })
        }
        // Unreachable after the direction check, kept exhaustive.
        Message::ServiceReply(_) => Err(Refusal::permanent(
            receipt_id,
            mt,
            "wrong_direction: service.reply flows layer1 to box only (R106)",
        )),
    }
}
