//! The Phase 1 JSON schemas, embedded at compile time from `contracts/` and
//! compiled lazily with the `jsonschema` crate (BRIEF "Contracts directory").
//!
//! Every schema is closed (`additionalProperties: false`) so an unknown field
//! is a validation error, never silently carried. The schema files are the
//! contract; this module is only their runtime.

use crate::envelope::MessageType;
use jsonschema::Validator;
use serde_json::Value;
use std::sync::LazyLock;

/// I19 envelope — `contracts/I19/messages/envelope.schema.json` (R67, R27, R105).
pub const ENVELOPE_SCHEMA: &str = include_str!("../../../contracts/I19/messages/envelope.schema.json");
/// I15 consent.update — `contracts/I15/messages/consent_update.schema.json` (R25, R7, R40, R41).
pub const CONSENT_UPDATE_SCHEMA: &str = include_str!("../../../contracts/I15/messages/consent_update.schema.json");
/// I10 anchor.record — `contracts/I10/schema/anchor_record.schema.json` (R46).
pub const ANCHOR_RECORD_SCHEMA: &str = include_str!("../../../contracts/I10/schema/anchor_record.schema.json");
/// I10 audit event — `contracts/I10/schema/audit_event.schema.json` (R46, R10).
pub const AUDIT_EVENT_SCHEMA: &str = include_str!("../../../contracts/I10/schema/audit_event.schema.json");
/// I14 agent.message — `contracts/I14/messages/agent_message.schema.json` (R24, R105).
pub const AGENT_MESSAGE_SCHEMA: &str = include_str!("../../../contracts/I14/messages/agent_message.schema.json");
/// I14 service.reply — `contracts/I14/messages/service_reply.schema.json` (R106).
pub const SERVICE_REPLY_SCHEMA: &str = include_str!("../../../contracts/I14/messages/service_reply.schema.json");
/// I8 telemetry.feed — `contracts/I8/feed/telemetry.schema.json` (R24, R43).
pub const TELEMETRY_FEED_SCHEMA: &str = include_str!("../../../contracts/I8/feed/telemetry.schema.json");
/// I1 OreCart row — `contracts/I1/schema/orecart_tier0.schema.json` (R4, R21).
pub const ORECART_ROW_SCHEMA: &str = include_str!("../../../contracts/I1/schema/orecart_tier0.schema.json");
/// I1 miner manifest — `contracts/I1/schema/miner_manifest.schema.json`.
pub const MINER_MANIFEST_SCHEMA: &str = include_str!("../../../contracts/I1/schema/miner_manifest.schema.json");
/// I11 migration bundle manifest — `contracts/I11/bundle/migration_bundle.schema.json`
/// (R116, R6, R26, R81; additive, build increment 2).
pub const MIGRATION_BUNDLE_SCHEMA: &str = include_str!("../../../contracts/I11/bundle/migration_bundle.schema.json");

/// A validation failure: which schema and every reported error
/// (`<instance path>: <message>`).
#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    /// The value does not conform to the named schema.
    #[error("{schema}: {}", errors.join("; "))]
    Invalid {
        /// The schema's short name, e.g. `envelope`, `consent.update`.
        schema: &'static str,
        /// One line per violation.
        errors: Vec<String>,
    },
}

/// The embedded schemas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Schema {
    /// I19 envelope.
    Envelope,
    /// I15 consent.update.
    ConsentUpdate,
    /// I10 anchor.record.
    AnchorRecord,
    /// I10 audit event row.
    AuditEvent,
    /// I14 agent.message.
    AgentMessage,
    /// I14 service.reply.
    ServiceReply,
    /// I8 telemetry.feed.
    TelemetryFeed,
    /// I1 OreCart connection_metadata row.
    OrecartRow,
    /// I1 miner manifest.
    MinerManifest,
    /// I11 migration bundle manifest (the plaintext under the seal).
    MigrationBundle,
}

macro_rules! lazy_validator {
    ($name:ident, $src:expr) => {
        static $name: LazyLock<Validator> = LazyLock::new(|| compile($src, stringify!($name)));
    };
}

lazy_validator!(ENVELOPE, ENVELOPE_SCHEMA);
lazy_validator!(CONSENT_UPDATE, CONSENT_UPDATE_SCHEMA);
lazy_validator!(ANCHOR_RECORD, ANCHOR_RECORD_SCHEMA);
lazy_validator!(AUDIT_EVENT, AUDIT_EVENT_SCHEMA);
lazy_validator!(AGENT_MESSAGE, AGENT_MESSAGE_SCHEMA);
lazy_validator!(SERVICE_REPLY, SERVICE_REPLY_SCHEMA);
lazy_validator!(TELEMETRY_FEED, TELEMETRY_FEED_SCHEMA);
lazy_validator!(ORECART_ROW, ORECART_ROW_SCHEMA);
lazy_validator!(MINER_MANIFEST, MINER_MANIFEST_SCHEMA);
lazy_validator!(MIGRATION_BUNDLE, MIGRATION_BUNDLE_SCHEMA);

/// Compile an embedded schema. The schema text is a build-time asset of this
/// crate (not untrusted input); a schema that does not compile is a defect
/// the unit tests catch, so it is a panic rather than a runtime error.
fn compile(src: &'static str, name: &'static str) -> Validator {
    let value: Value = serde_json::from_str(src).unwrap_or_else(|e| panic!("embedded schema {name} is not JSON: {e}"));
    jsonschema::validator_for(&value).unwrap_or_else(|e| panic!("embedded schema {name} does not compile: {e}"))
}

impl Schema {
    /// Every embedded schema.
    pub const ALL: [Schema; 10] = [
        Schema::Envelope,
        Schema::ConsentUpdate,
        Schema::AnchorRecord,
        Schema::AuditEvent,
        Schema::AgentMessage,
        Schema::ServiceReply,
        Schema::TelemetryFeed,
        Schema::OrecartRow,
        Schema::MinerManifest,
        Schema::MigrationBundle,
    ];

    /// Short name used in error messages.
    pub fn name(self) -> &'static str {
        match self {
            Schema::Envelope => "envelope",
            Schema::ConsentUpdate => "consent.update",
            Schema::AnchorRecord => "anchor.record",
            Schema::AuditEvent => "audit_event",
            Schema::AgentMessage => "agent.message",
            Schema::ServiceReply => "service.reply",
            Schema::TelemetryFeed => "telemetry.feed",
            Schema::OrecartRow => "orecart_tier0",
            Schema::MinerManifest => "miner_manifest",
            Schema::MigrationBundle => "migration_bundle",
        }
    }

    /// Path of the schema file relative to the workspace root.
    pub fn contract_path(self) -> &'static str {
        match self {
            Schema::Envelope => "contracts/I19/messages/envelope.schema.json",
            Schema::ConsentUpdate => "contracts/I15/messages/consent_update.schema.json",
            Schema::AnchorRecord => "contracts/I10/schema/anchor_record.schema.json",
            Schema::AuditEvent => "contracts/I10/schema/audit_event.schema.json",
            Schema::AgentMessage => "contracts/I14/messages/agent_message.schema.json",
            Schema::ServiceReply => "contracts/I14/messages/service_reply.schema.json",
            Schema::TelemetryFeed => "contracts/I8/feed/telemetry.schema.json",
            Schema::OrecartRow => "contracts/I1/schema/orecart_tier0.schema.json",
            Schema::MinerManifest => "contracts/I1/schema/miner_manifest.schema.json",
            Schema::MigrationBundle => "contracts/I11/bundle/migration_bundle.schema.json",
        }
    }

    /// The schema's JSON text.
    pub fn source(self) -> &'static str {
        match self {
            Schema::Envelope => ENVELOPE_SCHEMA,
            Schema::ConsentUpdate => CONSENT_UPDATE_SCHEMA,
            Schema::AnchorRecord => ANCHOR_RECORD_SCHEMA,
            Schema::AuditEvent => AUDIT_EVENT_SCHEMA,
            Schema::AgentMessage => AGENT_MESSAGE_SCHEMA,
            Schema::ServiceReply => SERVICE_REPLY_SCHEMA,
            Schema::TelemetryFeed => TELEMETRY_FEED_SCHEMA,
            Schema::OrecartRow => ORECART_ROW_SCHEMA,
            Schema::MinerManifest => MINER_MANIFEST_SCHEMA,
            Schema::MigrationBundle => MIGRATION_BUNDLE_SCHEMA,
        }
    }

    /// The compiled validator (compiled on first use).
    pub fn validator(self) -> &'static Validator {
        match self {
            Schema::Envelope => &ENVELOPE,
            Schema::ConsentUpdate => &CONSENT_UPDATE,
            Schema::AnchorRecord => &ANCHOR_RECORD,
            Schema::AuditEvent => &AUDIT_EVENT,
            Schema::AgentMessage => &AGENT_MESSAGE,
            Schema::ServiceReply => &SERVICE_REPLY,
            Schema::TelemetryFeed => &TELEMETRY_FEED,
            Schema::OrecartRow => &ORECART_ROW,
            Schema::MinerManifest => &MINER_MANIFEST,
            Schema::MigrationBundle => &MIGRATION_BUNDLE,
        }
    }

    /// The schema a message type's sealed plaintext must satisfy.
    pub fn for_message(t: MessageType) -> Schema {
        match t {
            MessageType::ConsentUpdate => Schema::ConsentUpdate,
            MessageType::AnchorRecord => Schema::AnchorRecord,
            MessageType::AgentMessage => Schema::AgentMessage,
            MessageType::TelemetryFeed => Schema::TelemetryFeed,
            MessageType::ServiceReply => Schema::ServiceReply,
        }
    }
}

/// Validate `value` against `schema`, collecting every violation.
pub fn validate(schema: Schema, value: &Value) -> Result<(), SchemaError> {
    let errors: Vec<String> =
        schema.validator().iter_errors(value).map(|e| format!("{}: {}", e.instance_path(), e)).collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(SchemaError::Invalid { schema: schema.name(), errors })
    }
}

/// Validate an I19 envelope (as JSON).
pub fn validate_envelope(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::Envelope, value)
}

/// Validate a message payload against the schema of its type.
pub fn validate_message(message_type: MessageType, value: &Value) -> Result<(), SchemaError> {
    validate(Schema::for_message(message_type), value)
}

/// Validate an I15 consent.update payload.
pub fn validate_consent_update(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::ConsentUpdate, value)
}

/// Validate an I10 anchor.record.
pub fn validate_anchor_record(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::AnchorRecord, value)
}

/// Validate an I10 audit event row.
pub fn validate_audit_event(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::AuditEvent, value)
}

/// Validate an I14 agent.message payload.
pub fn validate_agent_message(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::AgentMessage, value)
}

/// Validate an I14 service.reply payload.
pub fn validate_service_reply(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::ServiceReply, value)
}

/// Validate an I8 telemetry.feed payload.
pub fn validate_telemetry_feed(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::TelemetryFeed, value)
}

/// Validate an I1 OreCart connection_metadata row.
pub fn validate_orecart_row(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::OrecartRow, value)
}

/// Validate an I1 miner manifest.
pub fn validate_miner_manifest(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::MinerManifest, value)
}

/// Validate an I11 migration bundle manifest (the plaintext under the
/// AES-256-GCM seal; R116, R81).
pub fn validate_migration_bundle(value: &Value) -> Result<(), SchemaError> {
    validate(Schema::MigrationBundle, value)
}

#[cfg(test)]
pub(crate) mod examples {
    //! One valid example per schema, shared with the other modules' tests.
    use serde_json::{json, Value};

    pub const HEX64: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    pub const TS: &str = "2026-11-12T03:04:05.123Z";
    pub const UUID: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

    pub fn signature() -> Value {
        json!({ "alg": "ML-DSA-65", "key_id": HEX64, "sig": "AQID" })
    }

    pub fn envelope() -> Value {
        json!({
            "envelope_version": 1,
            "mailbox_id": format!("mbx_{UUID}"),
            "message_type": "consent.update",
            "idempotency_key": UUID,
            "sent_at": TS,
            "sender": "box",
            "sealed_payload": { "alg": "ML-KEM-768+AES-256-GCM", "kem_ct": "AQID", "nonce": "AQIDBAUGBwgJCgsM", "ct": "AQID" },
            "signature": signature()
        })
    }

    pub fn consent_update() -> Value {
        json!({
            "pseudonym": HEX64,
            "consent_seq": 3,
            "tier": 0,
            "switches": { "doubleclick.net": { "egress": true, "capture": false, "refine_and_sell": false } },
            "changed_at": TS
        })
    }

    pub fn anchor_record() -> Value {
        json!({ "pseudonym": HEX64, "chain_length": 3, "head_hash": HEX64, "signed_at": TS, "head_signature": signature() })
    }

    pub fn audit_event() -> Value {
        json!({ "seq": 1, "ts": TS, "event_type": "switch.changed", "payload": { "class": "example.com" }, "prev_hash": "0".repeat(64), "hash": HEX64 })
    }

    pub fn agent_message() -> Value {
        json!({ "pseudonym": HEX64, "product_ref": "privacy-education", "body": { "question": "hi" } })
    }

    pub fn service_reply() -> Value {
        json!({ "transaction_id": UUID, "body": { "answer": "hello" } })
    }

    pub fn telemetry_feed() -> Value {
        json!({
            "window_start": TS,
            "window_end": TS,
            "metrics": [
                { "name": "connections_total", "value": 3.0, "privacy_class": "per-class-count", "labels": { "class": "example.com" } },
                { "name": "bytes_total", "value": 1024.5, "privacy_class": "aggregate-k" }
            ]
        })
    }

    pub fn orecart_row() -> Value {
        json!({ "ts_start": TS, "ts_end": TS, "dst_host": "www.example.com", "dst_port": 443, "bytes_up": 10, "bytes_down": 20, "protocol": "connect", "class": "example.com", "schema_version": 1 })
    }

    pub fn miner_manifest() -> Value {
        json!({ "miner_type": "tier0-connection-metadata", "miner_version": "0.1.0", "schema_version": 1, "products": ["connection-metadata"] })
    }

    pub fn migration_bundle() -> Value {
        json!({
            "bundle_version": 1,
            "bundle_id": UUID,
            "created_at": TS,
            "pseudonym_hash": HEX64,
            "files": {
                "identity.json": "eyJ9",
                "mailbox_session.json": null,
                "switchboard.json": "eyJ9",
                "orecart.db": "U1FMaXRlIGZvcm1hdCAzAA==",
                "audit.db": "U1FMaXRlIGZvcm1hdCAzAA==",
                "outbox.db": "U1FMaXRlIGZvcm1hdCAzAA=="
            },
            "audit_head": { "chain_length": 3, "head_hash": HEX64 }
        })
    }

    pub fn example_for(schema: super::Schema) -> Value {
        use super::Schema::*;
        match schema {
            Envelope => envelope(),
            ConsentUpdate => consent_update(),
            AnchorRecord => anchor_record(),
            AuditEvent => audit_event(),
            AgentMessage => agent_message(),
            ServiceReply => service_reply(),
            TelemetryFeed => telemetry_feed(),
            OrecartRow => orecart_row(),
            MinerManifest => miner_manifest(),
            MigrationBundle => migration_bundle(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::examples::*;
    use super::*;
    use serde_json::json;

    #[test]
    fn every_schema_compiles_and_has_id_title_description_and_is_closed() {
        for schema in Schema::ALL {
            let v: Value = serde_json::from_str(schema.source()).expect("json");
            assert!(v["$id"].as_str().is_some_and(|s| s.ends_with(schema.contract_path().rsplit('/').next().unwrap_or(""))), "{schema:?} $id");
            assert!(v["title"].is_string(), "{schema:?} title");
            assert!(v["description"].as_str().is_some_and(|d| d.contains('R')), "{schema:?} description cites rulings");
            assert_eq!(v["additionalProperties"], json!(false), "{schema:?} closed");
            let _ = schema.validator();
        }
    }

    #[test]
    fn valid_example_passes_each_schema() {
        for schema in Schema::ALL {
            validate(schema, &example_for(schema)).unwrap_or_else(|e| panic!("{schema:?}: {e}"));
        }
    }

    #[test]
    fn extra_top_level_field_fails_each_schema() {
        for schema in Schema::ALL {
            let mut v = example_for(schema);
            v["unexpected_extra"] = json!(1);
            let err = validate(schema, &v).expect_err("closed schema must reject an extra field");
            assert!(err.to_string().contains(schema.name()), "{err}");
        }
    }

    #[test]
    fn nested_objects_are_closed_too() {
        let mut v = envelope();
        v["signature"]["extra"] = json!(true);
        assert!(validate_envelope(&v).is_err());
        let mut v = envelope();
        v["sealed_payload"]["extra"] = json!(true);
        assert!(validate_envelope(&v).is_err());
        let mut v = consent_update();
        v["switches"]["doubleclick.net"]["extra"] = json!(true);
        assert!(validate_consent_update(&v).is_err());
        let mut v = telemetry_feed();
        v["metrics"][0]["labels"]["host"] = json!("www.example.com");
        assert!(validate_telemetry_feed(&v).is_err(), "a host label must never be accepted (R43)");
        let mut v = anchor_record();
        v["head_signature"]["extra"] = json!(1);
        assert!(validate_anchor_record(&v).is_err());
    }

    #[test]
    fn missing_required_field_fails() {
        for schema in Schema::ALL {
            let mut v = example_for(schema);
            let first_key = v.as_object().and_then(|o| o.keys().next().cloned()).expect("object");
            v.as_object_mut().map(|o| o.remove(&first_key));
            assert!(validate(schema, &v).is_err(), "{schema:?} without {first_key}");
        }
    }

    #[test]
    fn envelope_enums_and_patterns_are_enforced() {
        let mut v = envelope();
        v["message_type"] = json!("vault.backup");
        assert!(validate_envelope(&v).is_err());
        let mut v = envelope();
        v["sender"] = json!("layer2");
        assert!(validate_envelope(&v).is_err());
        let mut v = envelope();
        v["mailbox_id"] = json!("mailbox-1");
        assert!(validate_envelope(&v).is_err());
        let mut v = envelope();
        v["sent_at"] = json!("2026-11-12 03:04:05");
        assert!(validate_envelope(&v).is_err());
        let mut v = envelope();
        v["signature"]["alg"] = json!("Ed25519");
        assert!(validate_envelope(&v).is_err(), "no classical scheme (R27)");
        let mut v = envelope();
        v["sealed_payload"]["alg"] = json!("RSA-OAEP+AES-256-GCM");
        assert!(validate_envelope(&v).is_err(), "no classical scheme (R27)");
        let mut v = envelope();
        v["envelope_version"] = json!(2);
        assert!(validate_envelope(&v).is_err());
    }

    #[test]
    fn consent_update_pins_refine_and_sell_false_and_tier_zero() {
        let mut v = consent_update();
        v["switches"]["doubleclick.net"]["refine_and_sell"] = json!(true);
        assert!(validate_consent_update(&v).is_err(), "R1: Tier 0 does not sell");
        let mut v = consent_update();
        v["tier"] = json!(1);
        assert!(validate_consent_update(&v).is_err());
        let mut v = consent_update();
        v["consent_seq"] = json!(-1);
        assert!(validate_consent_update(&v).is_err());
    }

    #[test]
    fn audit_event_type_is_a_closed_registry() {
        let mut v = audit_event();
        v["event_type"] = json!("events.deleted");
        assert!(validate_audit_event(&v).is_err());
        for t in [
            "switch.changed", "notice.raised", "egress.refused", "consent.sent", "anchor.local", "anchor.sent",
            "telemetry.sent", "token.rotated", "undo", "hosting.purge", "restore", "bundle.exported",
        ] {
            let mut v = audit_event();
            v["event_type"] = json!(t);
            validate_audit_event(&v).unwrap_or_else(|e| panic!("{t}: {e}"));
        }
    }

    #[test]
    fn telemetry_privacy_class_is_an_enum_and_local_only_is_representable() {
        let mut v = telemetry_feed();
        v["metrics"][0]["privacy_class"] = json!("per-device-local-only");
        validate_telemetry_feed(&v).expect("representable so the sink can refuse it (R43)");
        v["metrics"][0]["privacy_class"] = json!("public");
        assert!(validate_telemetry_feed(&v).is_err());
    }

    #[test]
    fn orecart_row_rejects_paths_and_bad_ports() {
        let mut v = orecart_row();
        v["path"] = json!("/secret");
        assert!(validate_orecart_row(&v).is_err(), "R21: never a path");
        let mut v = orecart_row();
        v["dst_port"] = json!(70000);
        assert!(validate_orecart_row(&v).is_err());
        let mut v = orecart_row();
        v["protocol"] = json!("tls");
        assert!(validate_orecart_row(&v).is_err());
    }

    #[test]
    fn migration_bundle_is_closed_versioned_and_hides_the_pseudonym() {
        let mut v = migration_bundle();
        v["bundle_version"] = json!(2);
        assert!(validate_migration_bundle(&v).is_err());
        let mut v = migration_bundle();
        v["files"]["identity.json"] = json!("not base64!");
        assert!(validate_migration_bundle(&v).is_err());
        let mut v = migration_bundle();
        v["files"]["mailbox_session.json"] = json!("AQID");
        validate_migration_bundle(&v).expect("a session file is base64 too");
        let mut v = migration_bundle();
        v["files"]["local-anchors.jsonl"] = json!("AQID");
        assert!(validate_migration_bundle(&v).is_err(), "files is closed");
        let mut v = migration_bundle();
        v["pseudonym"] = json!(HEX64);
        assert!(validate_migration_bundle(&v).is_err(), "R24: the manifest carries a hash, never the pseudonym");
        let mut v = migration_bundle();
        v["audit_head"]["head_hash"] = json!("abc");
        assert!(validate_migration_bundle(&v).is_err());
        let mut v = migration_bundle();
        v["audit_head"]["signed"] = json!(true);
        assert!(validate_migration_bundle(&v).is_err(), "audit_head is closed");
    }

    #[test]
    fn error_message_names_the_path() {
        let mut v = consent_update();
        v["consent_seq"] = json!("three");
        let err = validate_consent_update(&v).expect_err("err");
        assert!(err.to_string().contains("/consent_seq"), "{err}");
    }
}
