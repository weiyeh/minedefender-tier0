//! The I19 `mailbox-message` envelope (BRIEF "The envelope";
//! `contracts/I19/messages/envelope.schema.json`).
//!
//! R67: box and Layer-1 exchange messages only through keyed mailboxes.
//! R27: the payload is sealed to the recipient's ML-KEM-768 key and the
//! envelope is signed with the sender's ML-DSA-65 key; the signature covers
//! the canonical JSON of the envelope without the `signature` member.
//! R105: the `mailbox_id` is only ever held by the mailbox and Layer-1.

use crate::canon::canonical_bytes;
use crate::messages::{self, MessageError};
use crate::pq::{self, KemKeypair, KemPublicKey, PqError, Sealed, SignatureBlock, SigningKey, VerifyingKey};
use crate::schemas::{self, SchemaError};
use crate::time::now_rfc3339;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::str::FromStr;

/// Size bound of the serialised envelope (the mailbox refuses larger with 413).
pub const MAX_ENVELOPE_BYTES: usize = 262144;

/// The only envelope format version.
pub const ENVELOPE_VERSION: u32 = 1;

/// Typed errors of envelope handling.
#[derive(Debug, thiserror::Error)]
pub enum EnvelopeError {
    /// The envelope (or its payload) fails its JSON schema.
    #[error(transparent)]
    Schema(#[from] SchemaError),
    /// The payload fails the message rules.
    #[error(transparent)]
    Message(#[from] MessageError),
    /// Cryptographic failure: bad signature, cannot open, malformed key.
    #[error(transparent)]
    Pq(#[from] PqError),
    /// The serialised envelope exceeds [`MAX_ENVELOPE_BYTES`].
    #[error("envelope is {size} bytes, limit {limit}")]
    TooLarge {
        /// Size found.
        size: usize,
        /// [`MAX_ENVELOPE_BYTES`].
        limit: usize,
    },
    /// `envelope_version` is not 1.
    #[error("unsupported envelope_version {0}")]
    UnsupportedVersion(u32),
    /// The opened plaintext is not JSON.
    #[error("sealed payload is not JSON: {0}")]
    PayloadNotJson(#[source] serde_json::Error),
    /// Serialisation failure (never expected for well-formed structs).
    #[error("serialisation: {0}")]
    Json(#[from] serde_json::Error),
}

/// The five Phase 1 message types, serialised with their dotted names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageType {
    /// I15 consent projection (R25).
    #[serde(rename = "consent.update")]
    ConsentUpdate,
    /// I10 audit-chain anchor (R46).
    #[serde(rename = "anchor.record")]
    AnchorRecord,
    /// I14 Anonymous Message Service, box side (R24, R105).
    #[serde(rename = "agent.message")]
    AgentMessage,
    /// I8 telemetry (R24, R43).
    #[serde(rename = "telemetry.feed")]
    TelemetryFeed,
    /// I14 reply, layer1 side (R106).
    #[serde(rename = "service.reply")]
    ServiceReply,
}

impl MessageType {
    /// Every type.
    pub const ALL: [MessageType; 5] = [
        MessageType::ConsentUpdate,
        MessageType::AnchorRecord,
        MessageType::AgentMessage,
        MessageType::TelemetryFeed,
        MessageType::ServiceReply,
    ];

    /// The dotted wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            MessageType::ConsentUpdate => "consent.update",
            MessageType::AnchorRecord => "anchor.record",
            MessageType::AgentMessage => "agent.message",
            MessageType::TelemetryFeed => "telemetry.feed",
            MessageType::ServiceReply => "service.reply",
        }
    }

    /// The side that sends this type.
    pub fn expected_sender(self) -> Sender {
        match self {
            MessageType::ServiceReply => Sender::Layer1,
            _ => Sender::Box,
        }
    }
}

impl fmt::Display for MessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MessageType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        MessageType::ALL.into_iter().find(|t| t.as_str() == s).ok_or_else(|| format!("unknown message type {s:?}"))
    }
}

/// Which side signed the envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sender {
    /// The LocalDefender box.
    Box,
    /// The Layer-1 spine.
    Layer1,
}

impl Sender {
    /// The wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Sender::Box => "box",
            Sender::Layer1 => "layer1",
        }
    }
}

impl fmt::Display for Sender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The envelope exactly as the brief's JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    /// Always 1.
    pub envelope_version: u32,
    /// `mbx_<uuid v4>`.
    pub mailbox_id: String,
    /// Which per-type schema the plaintext satisfies.
    pub message_type: MessageType,
    /// UUID v4, fresh per logical message.
    pub idempotency_key: String,
    /// RFC 3339 UTC.
    pub sent_at: String,
    /// Who signed.
    pub sender: Sender,
    /// The sealed plaintext.
    pub sealed_payload: Sealed,
    /// ML-DSA-65 signature over everything above.
    pub signature: SignatureBlock,
}

impl Envelope {
    /// Build, seal and sign an envelope: validates `payload` against the
    /// type's schema, seals it to `recipient_kem_pk`, sets a fresh v4
    /// `idempotency_key` and `sent_at` now, and signs the canonical JSON of
    /// the envelope without `signature` with `signing_key`.
    pub fn build(
        mailbox_id: &str,
        message_type: MessageType,
        sender: Sender,
        payload: &Value,
        recipient_kem_pk: &KemPublicKey,
        signing_key: &SigningKey,
    ) -> Result<Envelope, EnvelopeError> {
        messages::validate(message_type, payload)?;
        let sealed_payload = pq::seal(recipient_kem_pk, &canonical_bytes(payload))?;
        let mut env = Envelope {
            envelope_version: ENVELOPE_VERSION,
            mailbox_id: mailbox_id.to_string(),
            message_type,
            idempotency_key: uuid::Uuid::new_v4().to_string(),
            sent_at: now_rfc3339(),
            sender,
            sealed_payload,
            signature: SignatureBlock { alg: String::new(), key_id: String::new(), sig: String::new() },
        };
        env.signature = SignatureBlock::sign(signing_key, &env.signing_bytes()?)?;
        Ok(env)
    }

    /// The bytes the signature covers: canonical JSON of the envelope without
    /// the `signature` member.
    pub fn signing_bytes(&self) -> Result<Vec<u8>, EnvelopeError> {
        let mut v = serde_json::to_value(self)?;
        if let Some(obj) = v.as_object_mut() {
            obj.remove("signature");
        }
        Ok(canonical_bytes(&v))
    }

    /// Verify the envelope: version 1, schema-valid, and the signature block
    /// verifies with `key` (whose `key_id` must match).
    pub fn verify(&self, key: &VerifyingKey) -> Result<(), EnvelopeError> {
        if self.envelope_version != ENVELOPE_VERSION {
            return Err(EnvelopeError::UnsupportedVersion(self.envelope_version));
        }
        schemas::validate_envelope(&serde_json::to_value(self)?)?;
        self.signature.verify(key, &self.signing_bytes()?)?;
        Ok(())
    }

    /// Open the sealed payload with the recipient's KEM keypair and validate
    /// the plaintext against the message type's schema.
    pub fn open_payload(&self, kem: &KemKeypair) -> Result<Value, EnvelopeError> {
        let value = self.open_payload_unchecked(kem)?;
        messages::validate(self.message_type, &value)?;
        Ok(value)
    }

    /// Open the sealed payload without schema validation (for recording the
    /// reason of a refusal separately from a failure to open).
    pub fn open_payload_unchecked(&self, kem: &KemKeypair) -> Result<Value, EnvelopeError> {
        let plaintext = pq::open(kem, &self.sealed_payload)?;
        serde_json::from_slice(&plaintext).map_err(EnvelopeError::PayloadNotJson)
    }

    /// Serialise as compact JSON and check the size bound; returns the size.
    pub fn check_size(&self) -> Result<usize, EnvelopeError> {
        let size = serde_json::to_vec(self)?.len();
        Self::check_size_bytes(size)?;
        Ok(size)
    }

    /// Check a raw body length against [`MAX_ENVELOPE_BYTES`] (the mailbox
    /// runs this before parsing, so an oversized body is refused with 413
    /// without being decoded).
    pub fn check_size_bytes(size: usize) -> Result<(), EnvelopeError> {
        if size > MAX_ENVELOPE_BYTES {
            Err(EnvelopeError::TooLarge { size, limit: MAX_ENVELOPE_BYTES })
        } else {
            Ok(())
        }
    }

    /// Parse an envelope from JSON bytes: size bound, then schema, then struct.
    pub fn from_json_bytes(bytes: &[u8]) -> Result<Envelope, EnvelopeError> {
        Self::check_size_bytes(bytes.len())?;
        let value: Value = serde_json::from_slice(bytes)?;
        schemas::validate_envelope(&value)?;
        Ok(serde_json::from_value(value)?)
    }

    /// The envelope as a JSON value.
    pub fn to_value(&self) -> Result<Value, EnvelopeError> {
        Ok(serde_json::to_value(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::examples;
    use serde_json::json;

    fn parties() -> (SigningKey, KemKeypair) {
        (SigningKey::generate().expect("sig"), KemKeypair::generate().expect("kem"))
    }

    #[test]
    fn message_type_names_and_parse() {
        for t in MessageType::ALL {
            assert_eq!(serde_json::to_value(t).expect("ser"), json!(t.as_str()));
            assert_eq!(t.as_str().parse::<MessageType>().expect("parse"), t);
        }
        assert!("vault.backup".parse::<MessageType>().is_err());
        assert_eq!(serde_json::to_value(Sender::Layer1).expect("ser"), json!("layer1"));
        assert_eq!(MessageType::ServiceReply.expected_sender(), Sender::Layer1);
        assert_eq!(MessageType::ConsentUpdate.expected_sender(), Sender::Box);
    }

    #[test]
    fn build_verify_open_round_trip() {
        let (box_sig, _box_kem) = parties();
        let (_l1_sig, l1_kem) = parties();
        let payload = examples::consent_update();
        let env = Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::ConsentUpdate, Sender::Box, &payload, &l1_kem.public_key(), &box_sig)
            .expect("build");
        assert_eq!(env.envelope_version, 1);
        assert_eq!(env.signature.alg, "ML-DSA-65");
        assert_eq!(env.signature.key_id, box_sig.key_id());
        assert_eq!(env.sealed_payload.alg, "ML-KEM-768+AES-256-GCM");
        uuid::Uuid::parse_str(&env.idempotency_key).expect("uuid");
        env.verify(&box_sig.verifying_key()).expect("verify");
        assert_eq!(env.open_payload(&l1_kem).expect("open"), payload);
        let size = env.check_size().expect("size");
        assert!(size < MAX_ENVELOPE_BYTES);
        // Wire round trip, including the closed schema.
        let bytes = serde_json::to_vec(&env).expect("ser");
        let back = Envelope::from_json_bytes(&bytes).expect("parse");
        assert_eq!(back, env);
        back.verify(&box_sig.verifying_key()).expect("verify after wire");
    }

    #[test]
    fn envelope_json_has_exactly_the_briefs_keys() {
        let (sig, kem) = parties();
        let env = Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::AgentMessage, Sender::Box, &examples::agent_message(), &kem.public_key(), &sig).expect("build");
        let v = env.to_value().expect("value");
        let keys: Vec<&String> = v.as_object().expect("obj").keys().collect();
        assert_eq!(keys, ["envelope_version", "idempotency_key", "mailbox_id", "message_type", "sealed_payload", "sender", "sent_at", "signature"]);
        assert_eq!(v["message_type"], "agent.message");
        assert_eq!(v["sender"], "box");
    }

    #[test]
    fn wrong_key_fails_verification() {
        let (sig, kem) = parties();
        let env = Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::AnchorRecord, Sender::Box, &examples::anchor_record(), &kem.public_key(), &sig).expect("build");
        let other = SigningKey::generate().expect("gen").verifying_key();
        assert!(matches!(env.verify(&other), Err(EnvelopeError::Pq(PqError::KeyIdMismatch { .. }))));
        let mut forged = env.clone();
        forged.signature.key_id = other.key_id();
        assert!(matches!(forged.verify(&other), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
    }

    #[test]
    fn mutated_field_fails_verification() {
        let (sig, kem) = parties();
        let vk = sig.verifying_key();
        let env = Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::TelemetryFeed, Sender::Box, &examples::telemetry_feed(), &kem.public_key(), &sig).expect("build");
        let mut m = env.clone();
        m.mailbox_id = "mbx_00000000-0000-4000-8000-000000000000".into();
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
        let mut m = env.clone();
        m.sender = Sender::Layer1;
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
        let mut m = env.clone();
        m.message_type = MessageType::ConsentUpdate;
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
        let mut m = env.clone();
        m.idempotency_key = uuid::Uuid::new_v4().to_string();
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
        let mut m = env.clone();
        m.sealed_payload.ct.replace_range(0..1, if env.sealed_payload.ct.starts_with('A') { "B" } else { "A" });
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Pq(PqError::VerifyFailed))));
        let mut m = env.clone();
        m.envelope_version = 2;
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::UnsupportedVersion(2))));
        let mut m = env.clone();
        m.sent_at = "not a time".into();
        assert!(matches!(m.verify(&vk), Err(EnvelopeError::Schema(_))));
    }

    #[test]
    fn wrong_recipient_cannot_open_and_bad_payload_is_refused_at_build() {
        let (sig, kem) = parties();
        let env = Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::ServiceReply, Sender::Layer1, &examples::service_reply(), &kem.public_key(), &sig).expect("build");
        let other = KemKeypair::generate().expect("gen");
        assert!(matches!(env.open_payload(&other), Err(EnvelopeError::Pq(PqError::OpenFailed))));
        let mut bad = examples::service_reply();
        bad["mailbox_id"] = json!("mbx_leak");
        assert!(matches!(
            Envelope::build("mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7", MessageType::ServiceReply, Sender::Layer1, &bad, &kem.public_key(), &sig),
            Err(EnvelopeError::Message(MessageError::Schema(_)))
        ));
    }

    #[test]
    fn size_bound() {
        assert!(Envelope::check_size_bytes(MAX_ENVELOPE_BYTES).is_ok());
        assert!(matches!(Envelope::check_size_bytes(MAX_ENVELOPE_BYTES + 1), Err(EnvelopeError::TooLarge { .. })));
        let big = vec![b' '; MAX_ENVELOPE_BYTES + 1];
        assert!(matches!(Envelope::from_json_bytes(&big), Err(EnvelopeError::TooLarge { .. })));
        assert!(matches!(Envelope::from_json_bytes(b"{\"envelope_version\":1}"), Err(EnvelopeError::Schema(_))));
    }
}
