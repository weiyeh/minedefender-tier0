//! Typed payloads of the five Phase 1 message types (BRIEF "Message
//! payloads") and their validation against the contract schemas.
//!
//! | type             | struct           | interface | rulings          |
//! |------------------|------------------|-----------|------------------|
//! | `consent.update` | [`ConsentUpdate`]| I15       | R25, R7, R40, R41|
//! | `anchor.record`  | [`AnchorRecord`] | I10       | R46              |
//! | `agent.message`  | [`AgentMessage`] | I14       | R24, R105        |
//! | `service.reply`  | [`ServiceReply`] | I14       | R106             |
//! | `telemetry.feed` | [`TelemetryFeed`]| I8        | R24, R43         |
//!
//! Every struct is `deny_unknown_fields`, matching the closed schemas.

use crate::canon::canonical_bytes;
use crate::consent::Switches;
use crate::envelope::MessageType;
use crate::pq::{PqError, SignatureBlock, SigningKey, VerifyingKey};
use crate::schemas::{self, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Upper bound on the canonical size of an `agent.message` / `service.reply`
/// body (64 KiB).
pub const MAX_BODY_BYTES: usize = 65536;

/// Typed errors of message validation and decoding.
#[derive(Debug, thiserror::Error)]
pub enum MessageError {
    /// The payload fails its type's JSON schema.
    #[error(transparent)]
    Schema(#[from] SchemaError),
    /// The `body` of an agent.message / service.reply exceeds 64 KiB.
    #[error("body is {size} bytes, limit {limit}")]
    BodyTooLarge {
        /// Canonical size found.
        size: usize,
        /// [`MAX_BODY_BYTES`].
        limit: usize,
    },
    /// The payload passed the schema but did not decode into the struct.
    #[error("payload does not decode as {message_type}: {source}")]
    Decode {
        /// The message type attempted.
        message_type: MessageType,
        /// The serde error.
        #[source]
        source: serde_json::Error,
    },
    /// Signature trouble on an anchor record.
    #[error(transparent)]
    Pq(#[from] PqError),
}

/// I15 `consent.update` (R25: the box is the source of truth; Layer-1 applies
/// an event only if `consent_seq` exceeds the stored one).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsentUpdate {
    /// 32-byte pseudonym, lowercase hex.
    pub pseudonym: String,
    /// Monotonic per pseudonym.
    pub consent_seq: u64,
    /// Always 0 in Phase 1 (R47).
    pub tier: u32,
    /// Per class, the three gates (R7).
    pub switches: BTreeMap<String, Switches>,
    /// RFC 3339 UTC.
    pub changed_at: String,
}

/// I10 `anchor.record` (R46): a PQ-signed audit-chain head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnchorRecord {
    /// 32-byte pseudonym, lowercase hex.
    pub pseudonym: String,
    /// Number of events in the chain.
    pub chain_length: u64,
    /// SHA3-256 hex of the head event.
    pub head_hash: String,
    /// RFC 3339 UTC time of signing.
    pub signed_at: String,
    /// ML-DSA-65 signature over the canonical JSON of
    /// `{ chain_length, head_hash, pseudonym, signed_at }`.
    pub head_signature: SignatureBlock,
}

impl AnchorRecord {
    /// The canonical JSON the head signature covers.
    pub fn signing_value(pseudonym: &str, chain_length: u64, head_hash: &str, signed_at: &str) -> Value {
        json!({
            "chain_length": chain_length,
            "head_hash": head_hash,
            "pseudonym": pseudonym,
            "signed_at": signed_at,
        })
    }

    /// Sign a chain head with the box's key (R46).
    pub fn sign(key: &SigningKey, pseudonym: &str, chain_length: u64, head_hash: &str, signed_at: &str) -> Result<Self, PqError> {
        let msg = canonical_bytes(&Self::signing_value(pseudonym, chain_length, head_hash, signed_at));
        Ok(Self {
            pseudonym: pseudonym.to_string(),
            chain_length,
            head_hash: head_hash.to_string(),
            signed_at: signed_at.to_string(),
            head_signature: SignatureBlock::sign(key, &msg)?,
        })
    }

    /// Verify the head signature with the box's verifying key.
    pub fn verify(&self, key: &VerifyingKey) -> Result<(), PqError> {
        let msg = canonical_bytes(&Self::signing_value(&self.pseudonym, self.chain_length, &self.head_hash, &self.signed_at));
        self.head_signature.verify(key, &msg)
    }
}

/// I14 `agent.message` (R24, R105): box → Layer-1; Layer-1 assigns the
/// `transaction_id` and a fresh `customer_id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentMessage {
    /// 32-byte pseudonym, lowercase hex.
    pub pseudonym: String,
    /// Which Layer-2 product the message addresses.
    pub product_ref: String,
    /// Any JSON ≤ 64 KiB canonical.
    pub body: Value,
}

/// I14 `service.reply` (R106): Layer-1 → box, routed by the lookup table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceReply {
    /// The transaction the reply answers.
    pub transaction_id: String,
    /// Any JSON ≤ 64 KiB canonical.
    pub body: Value,
}

/// Privacy class of a telemetry metric (R24, R43).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrivacyClass {
    /// Aggregated over at least k devices; may leave the box.
    #[serde(rename = "aggregate-k")]
    AggregateK,
    /// A count per connection class; may leave the box.
    #[serde(rename = "per-class-count")]
    PerClassCount,
    /// Must never leave the box; Layer-1 refuses a feed carrying one.
    #[serde(rename = "per-device-local-only")]
    PerDeviceLocalOnly,
}

/// Labels of a metric: only the connection class, never a host (R43).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricLabels {
    /// The connection class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
}

/// One metric of a telemetry window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    /// Prometheus-style name.
    pub name: String,
    /// The value.
    pub value: f64,
    /// R24 / R43 privacy class.
    pub privacy_class: PrivacyClass,
    /// Optional labels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<MetricLabels>,
}

impl Metric {
    /// A per-class count metric.
    pub fn per_class(name: impl Into<String>, class: impl Into<String>, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
            privacy_class: PrivacyClass::PerClassCount,
            labels: Some(MetricLabels { class: Some(class.into()) }),
        }
    }

    /// An aggregate metric with no labels.
    pub fn aggregate(name: impl Into<String>, value: f64) -> Self {
        Self { name: name.into(), value, privacy_class: PrivacyClass::AggregateK, labels: None }
    }
}

/// I8 `telemetry.feed` (R24, R43): aggregate metrics only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TelemetryFeed {
    /// RFC 3339 UTC.
    pub window_start: String,
    /// RFC 3339 UTC.
    pub window_end: String,
    /// The metrics.
    pub metrics: Vec<Metric>,
}

impl TelemetryFeed {
    /// R43: true when any metric is `per-device-local-only` — the box must
    /// not send such a feed and Layer-1 refuses it whole.
    pub fn has_local_only(&self) -> bool {
        self.metrics.iter().any(|m| m.privacy_class == PrivacyClass::PerDeviceLocalOnly)
    }
}

/// A decoded message of any Phase 1 type.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// I15.
    ConsentUpdate(ConsentUpdate),
    /// I10.
    AnchorRecord(AnchorRecord),
    /// I14 box side.
    AgentMessage(AgentMessage),
    /// I14 layer1 side.
    ServiceReply(ServiceReply),
    /// I8.
    TelemetryFeed(TelemetryFeed),
}

impl Message {
    /// The message type of this payload.
    pub fn message_type(&self) -> MessageType {
        match self {
            Message::ConsentUpdate(_) => MessageType::ConsentUpdate,
            Message::AnchorRecord(_) => MessageType::AnchorRecord,
            Message::AgentMessage(_) => MessageType::AgentMessage,
            Message::ServiceReply(_) => MessageType::ServiceReply,
            Message::TelemetryFeed(_) => MessageType::TelemetryFeed,
        }
    }

    /// Serialise to the JSON that goes inside the sealed payload.
    pub fn to_value(&self) -> Result<Value, serde_json::Error> {
        match self {
            Message::ConsentUpdate(m) => serde_json::to_value(m),
            Message::AnchorRecord(m) => serde_json::to_value(m),
            Message::AgentMessage(m) => serde_json::to_value(m),
            Message::ServiceReply(m) => serde_json::to_value(m),
            Message::TelemetryFeed(m) => serde_json::to_value(m),
        }
    }
}

/// Validate a payload against the schema of `message_type` and the extra
/// rules the schema cannot express (the 64 KiB body bound of I14 messages).
pub fn validate(message_type: MessageType, value: &Value) -> Result<(), MessageError> {
    schemas::validate_message(message_type, value)?;
    if matches!(message_type, MessageType::AgentMessage | MessageType::ServiceReply) {
        if let Some(body) = value.get("body") {
            let size = canonical_bytes(body).len();
            if size > MAX_BODY_BYTES {
                return Err(MessageError::BodyTooLarge { size, limit: MAX_BODY_BYTES });
            }
        }
    }
    Ok(())
}

/// Validate and decode a payload into its typed struct.
pub fn parse(message_type: MessageType, value: &Value) -> Result<Message, MessageError> {
    validate(message_type, value)?;
    let decode = |source| MessageError::Decode { message_type, source };
    Ok(match message_type {
        MessageType::ConsentUpdate => Message::ConsentUpdate(serde_json::from_value(value.clone()).map_err(decode)?),
        MessageType::AnchorRecord => Message::AnchorRecord(serde_json::from_value(value.clone()).map_err(decode)?),
        MessageType::AgentMessage => Message::AgentMessage(serde_json::from_value(value.clone()).map_err(decode)?),
        MessageType::ServiceReply => Message::ServiceReply(serde_json::from_value(value.clone()).map_err(decode)?),
        MessageType::TelemetryFeed => Message::TelemetryFeed(serde_json::from_value(value.clone()).map_err(decode)?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::examples;

    #[test]
    fn examples_parse_into_typed_structs_and_round_trip() {
        for t in MessageType::ALL {
            let v = examples::example_for(schemas::Schema::for_message(t));
            let m = parse(t, &v).unwrap_or_else(|e| panic!("{t}: {e}"));
            assert_eq!(m.message_type(), t);
            assert_eq!(m.to_value().expect("ser"), v, "{t} round trip");
        }
    }

    #[test]
    fn unknown_field_is_refused_by_struct_and_schema() {
        let mut v = examples::agent_message();
        v["mailbox_id"] = json!("mbx_x");
        assert!(matches!(validate(MessageType::AgentMessage, &v), Err(MessageError::Schema(_))));
        assert!(serde_json::from_value::<AgentMessage>(v).is_err());
    }

    #[test]
    fn body_bound_is_enforced() {
        let mut v = examples::agent_message();
        v["body"] = json!("x".repeat(MAX_BODY_BYTES + 1));
        assert!(matches!(validate(MessageType::AgentMessage, &v), Err(MessageError::BodyTooLarge { .. })));
        let mut v = examples::service_reply();
        v["body"] = json!({ "blob": "y".repeat(MAX_BODY_BYTES) });
        assert!(matches!(validate(MessageType::ServiceReply, &v), Err(MessageError::BodyTooLarge { .. })));
        let mut v = examples::agent_message();
        v["body"] = json!("x".repeat(1000));
        validate(MessageType::AgentMessage, &v).expect("small body ok");
    }

    #[test]
    fn wrong_type_for_payload_fails() {
        assert!(validate(MessageType::ConsentUpdate, &examples::anchor_record()).is_err());
    }

    #[test]
    fn anchor_record_sign_and_verify() {
        let sk = SigningKey::generate().expect("gen");
        let rec = AnchorRecord::sign(&sk, examples::HEX64, 5, examples::HEX64, examples::TS).expect("sign");
        rec.verify(&sk.verifying_key()).expect("verify");
        schemas::validate_anchor_record(&serde_json::to_value(&rec).expect("ser")).expect("schema");
        let mut bad = rec.clone();
        bad.chain_length = 4;
        assert!(matches!(bad.verify(&sk.verifying_key()), Err(PqError::VerifyFailed)));
        let other = SigningKey::generate().expect("gen").verifying_key();
        assert!(matches!(rec.verify(&other), Err(PqError::KeyIdMismatch { .. })));
    }

    #[test]
    fn telemetry_local_only_detection_and_serde_names() {
        let mut feed: TelemetryFeed = serde_json::from_value(examples::telemetry_feed()).expect("de");
        assert!(!feed.has_local_only());
        feed.metrics.push(Metric {
            name: "cpu_temp".into(),
            value: 1.0,
            privacy_class: PrivacyClass::PerDeviceLocalOnly,
            labels: None,
        });
        assert!(feed.has_local_only());
        let v = serde_json::to_value(&feed).expect("ser");
        assert_eq!(v["metrics"][2]["privacy_class"], "per-device-local-only");
        assert!(v["metrics"][2].get("labels").is_none(), "absent labels are omitted");
        assert_eq!(serde_json::to_value(Metric::per_class("connections_total", "x.com", 2.0)).expect("ser")["labels"]["class"], "x.com");
        assert_eq!(serde_json::to_value(Metric::aggregate("bytes_total", 9.0)).expect("ser")["privacy_class"], "aggregate-k");
    }
}
