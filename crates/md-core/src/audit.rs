//! The append-only, hash-chained audit log C02 (TOPOLOGY I10;
//! `contracts/I10/schema/audit_event.schema.json`, `anchor_record.schema.json`).
//!
//! R46: the chain head is anchored (signed with the box's ML-DSA key) to the
//! customer's app and, pseudonymously, to Layer-1. R10: every switch change
//! and revocation leaves a record. R40 / R41: the recent-activity panel and
//! `undo` read from here; an undo appends, never deletes.
//!
//! `hash = SHA3-256(prev_hash_hex || canonical_json(event without hash))`,
//! genesis `prev_hash` = 64 zeros. The store is append-only: this module
//! issues no UPDATE or DELETE against `events` (a unit test scans this file),
//! and the schema installs triggers that abort either statement as a second
//! line of defence. [`AuditChain::verify_chain`] recomputes every hash.

use crate::canon::canonical_bytes;
use crate::messages::AnchorRecord;
use crate::migrations::{self, Migration, MigrationError};
use crate::pq::{sha3_256_hex, PqError, SigningKey};
use crate::time::now_rfc3339;
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fmt;
use std::path::Path;
use std::str::FromStr;

/// `prev_hash` of the first event.
pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Migration 1 of the audit store: the `events` table.
const AUDIT_SQL_V1: &str = "
CREATE TABLE IF NOT EXISTS events (
    seq          INTEGER PRIMARY KEY,
    ts           TEXT    NOT NULL,
    event_type   TEXT    NOT NULL,
    payload_json TEXT    NOT NULL,
    prev_hash    TEXT    NOT NULL,
    hash         TEXT    NOT NULL UNIQUE
);
";

/// Append-only guards, installed (idempotently) at every open, outside the
/// migration runner: they are a defence, not schema evolution, and the
/// additive-only scanner would otherwise flag the `DELETE` token.
const AUDIT_GUARDS_SQL: &str = "
CREATE TRIGGER IF NOT EXISTS events_append_only_no_update
    BEFORE UPDATE ON events
BEGIN
    SELECT RAISE(ABORT, 'audit events are append-only (R46)');
END;
CREATE TRIGGER IF NOT EXISTS events_append_only_no_delete
    BEFORE DELETE ON events
BEGIN
    SELECT RAISE(ABORT, 'audit events are append-only (R46)');
END;
";

/// Typed errors of the audit chain.
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Migration failed.
    #[error(transparent)]
    Migration(#[from] MigrationError),
    /// An event payload must be a JSON object.
    #[error("audit event payload must be a JSON object")]
    PayloadNotObject,
    /// Serialisation failure.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// Signing the head failed.
    #[error(transparent)]
    Pq(#[from] PqError),
    /// A stored row's hash does not match its recomputation.
    #[error("audit chain broken at seq {seq}: stored hash {found}, recomputed {expected}")]
    ChainBroken {
        /// The first bad row.
        seq: u64,
        /// The hash recomputed from the row.
        expected: String,
        /// The hash stored.
        found: String,
    },
    /// A row's prev_hash does not equal the previous row's hash.
    #[error("audit chain broken at seq {seq}: prev_hash {found} does not match previous hash {expected}")]
    PrevHashMismatch {
        /// The row.
        seq: u64,
        /// The previous row's hash.
        expected: String,
        /// The prev_hash stored.
        found: String,
    },
    /// Sequence numbers are not contiguous from 1.
    #[error("audit chain has a gap: expected seq {expected}, found {found}")]
    SeqGap {
        /// Expected seq.
        expected: u64,
        /// Found seq.
        found: u64,
    },
    /// A stored event_type is not in the registry.
    #[error("unknown audit event type {0:?} in store")]
    UnknownEventType(String),
}

/// The closed event registry (BRIEF "Audit chain"). `BundleExported` and
/// `Restore` carry the Tier 0 → Tier 1 migration of R116 (I11, R6):
/// the exporting box records `bundle.exported`, the importing box
/// continues the same chain from a `restore` entry (R81).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventType {
    /// R7 / R40: a switch was changed by the customer.
    #[serde(rename = "switch.changed")]
    SwitchChanged,
    /// R41: a new class was seen and a notice raised.
    #[serde(rename = "notice.raised")]
    NoticeRaised,
    /// R8: egress was refused for a class whose switch is off.
    #[serde(rename = "egress.refused")]
    EgressRefused,
    /// I15: a consent.update was dropped into the mailbox.
    #[serde(rename = "consent.sent")]
    ConsentSent,
    /// R46: the head was anchored locally (mailbox unreachable).
    #[serde(rename = "anchor.local")]
    AnchorLocal,
    /// R46: the head was anchored to Layer-1.
    #[serde(rename = "anchor.sent")]
    AnchorSent,
    /// I8: a telemetry feed was sent.
    #[serde(rename = "telemetry.sent")]
    TelemetrySent,
    /// R67: the mailbox token was rotated.
    #[serde(rename = "token.rotated")]
    TokenRotated,
    /// R41: a switch change was undone (never deleted).
    #[serde(rename = "undo")]
    Undo,
    /// R5: the customer purged the hosted data.
    #[serde(rename = "hosting.purge")]
    HostingPurge,
    /// R81: a restored box continues the chain from the imported head
    /// (`{ restored_from_head, chain_length_before, bundle_id }`).
    #[serde(rename = "restore")]
    Restore,
    /// R116 / I11 (R6, R26 stand-in A-15): a migration bundle was exported
    /// (`{ bundle_id, chain_length }`). Additive, build increment 2.
    #[serde(rename = "bundle.exported")]
    BundleExported,
}

impl EventType {
    /// Every kind, in registry order.
    pub const ALL: [EventType; 12] = [
        EventType::SwitchChanged,
        EventType::NoticeRaised,
        EventType::EgressRefused,
        EventType::ConsentSent,
        EventType::AnchorLocal,
        EventType::AnchorSent,
        EventType::TelemetrySent,
        EventType::TokenRotated,
        EventType::Undo,
        EventType::HostingPurge,
        EventType::Restore,
        EventType::BundleExported,
    ];

    /// The dotted wire/store name.
    pub fn as_str(self) -> &'static str {
        match self {
            EventType::SwitchChanged => "switch.changed",
            EventType::NoticeRaised => "notice.raised",
            EventType::EgressRefused => "egress.refused",
            EventType::ConsentSent => "consent.sent",
            EventType::AnchorLocal => "anchor.local",
            EventType::AnchorSent => "anchor.sent",
            EventType::TelemetrySent => "telemetry.sent",
            EventType::TokenRotated => "token.rotated",
            EventType::Undo => "undo",
            EventType::HostingPurge => "hosting.purge",
            EventType::Restore => "restore",
            EventType::BundleExported => "bundle.exported",
        }
    }
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EventType {
    type Err = AuditError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        EventType::ALL.into_iter().find(|t| t.as_str() == s).ok_or_else(|| AuditError::UnknownEventType(s.to_string()))
    }
}

/// One audit event, exactly `audit_event.schema.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// 1-based position.
    pub seq: u64,
    /// RFC 3339 UTC.
    pub ts: String,
    /// Registry kind.
    pub event_type: EventType,
    /// Event-specific object.
    pub payload: Value,
    /// Hash of the previous event or [`GENESIS_HASH`].
    pub prev_hash: String,
    /// This event's hash.
    pub hash: String,
}

/// The chain head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    /// Number of events.
    pub chain_length: u64,
    /// Hash of the last event.
    pub head_hash: String,
}

/// `SHA3-256(prev_hash_hex || canonical_json({seq, ts, event_type, payload, prev_hash}))`.
pub fn event_hash(seq: u64, ts: &str, event_type: EventType, payload: &Value, prev_hash: &str) -> String {
    let without_hash = json!({
        "seq": seq,
        "ts": ts,
        "event_type": event_type.as_str(),
        "payload": payload,
        "prev_hash": prev_hash,
    });
    let mut input = prev_hash.as_bytes().to_vec();
    input.extend_from_slice(&canonical_bytes(&without_hash));
    sha3_256_hex(&input)
}

/// The audit chain store.
pub struct AuditChain {
    conn: Connection,
}

impl fmt::Debug for AuditChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuditChain").finish_non_exhaustive()
    }
}

impl AuditChain {
    /// Open (creating and migrating) the chain at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AuditError> {
        Self::open_with_pragmas(path, "")
    }

    /// Open the chain at `path` and run `pragmas` (for example
    /// `PRAGMA synchronous = OFF;` for test fixtures on hosts where fsync is
    /// slow) after the store's own `journal_mode = WAL; synchronous = NORMAL`
    /// setup. Added by md-localdefender (see its report).
    pub fn open_with_pragmas(path: impl AsRef<Path>, pragmas: &str) -> Result<Self, AuditError> {
        Self::init(Connection::open(path)?, pragmas)
    }

    /// An in-memory chain (tests, simulators).
    pub fn open_in_memory() -> Result<Self, AuditError> {
        Self::init(Connection::open_in_memory()?, "")
    }

    fn init(conn: Connection, pragmas: &str) -> Result<Self, AuditError> {
        // synchronous = OFF while switching the journal mode (a fresh file would
        // otherwise pay two fsyncs for the header write), then WAL + NORMAL: the
        // log is synced only at checkpoints (durable against process crash).
        // Added by md-localdefender, see its report.
        conn.execute_batch("PRAGMA synchronous = OFF; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        if !pragmas.trim().is_empty() {
            conn.execute_batch(pragmas)?;
        }
        migrations::apply(&conn, &[Migration::new(1, AUDIT_SQL_V1)])?;
        conn.execute_batch(AUDIT_GUARDS_SQL)?;
        Ok(Self { conn })
    }

    /// Append an event (payload must be a JSON object); returns the stored
    /// row. Atomic: the head is read and the row written in one immediate
    /// transaction.
    pub fn append(&self, event_type: EventType, payload: Value) -> Result<Event, AuditError> {
        if !payload.is_object() {
            return Err(AuditError::PayloadNotObject);
        }
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let head = Self::head_in(&tx)?;
        let (seq, prev_hash) = match head {
            Some(h) => (h.chain_length + 1, h.head_hash),
            None => (1, GENESIS_HASH.to_string()),
        };
        let ts = now_rfc3339();
        let hash = event_hash(seq, &ts, event_type, &payload, &prev_hash);
        tx.execute(
            "INSERT INTO events (seq, ts, event_type, payload_json, prev_hash, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![seq, ts, event_type.as_str(), serde_json::to_string(&payload)?, prev_hash, hash],
        )?;
        tx.commit()?;
        Ok(Event { seq, ts, event_type, payload, prev_hash, hash })
    }

    fn head_in(conn: &Connection) -> Result<Option<Head>, AuditError> {
        Ok(conn
            .query_row("SELECT seq, hash FROM events ORDER BY seq DESC LIMIT 1", [], |r| {
                Ok(Head { chain_length: r.get(0)?, head_hash: r.get(1)? })
            })
            .optional()?)
    }

    /// The head, or `None` for an empty chain.
    pub fn head(&self) -> Result<Option<Head>, AuditError> {
        Self::head_in(&self.conn)
    }

    /// Number of events.
    pub fn len(&self) -> Result<u64, AuditError> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?)
    }

    /// True when no event has been appended.
    pub fn is_empty(&self) -> Result<bool, AuditError> {
        Ok(self.len()? == 0)
    }

    fn row_to_event(r: &rusqlite::Row<'_>) -> rusqlite::Result<(u64, String, String, String, String, String)> {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
    }

    fn decode(raw: (u64, String, String, String, String, String)) -> Result<Event, AuditError> {
        let (seq, ts, event_type, payload_json, prev_hash, hash) = raw;
        Ok(Event {
            seq,
            ts,
            event_type: event_type.parse()?,
            payload: serde_json::from_str(&payload_json)?,
            prev_hash,
            hash,
        })
    }

    /// Events with `seq >= from`, ascending, at most `limit`.
    pub fn events(&self, from: u64, limit: usize) -> Result<Vec<Event>, AuditError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT seq, ts, event_type, payload_json, prev_hash, hash FROM events WHERE seq >= ?1 ORDER BY seq ASC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![from, limit], Self::row_to_event)?;
        rows.map(|r| Self::decode(r?)).collect()
    }

    /// The most recent `limit` events, newest first (R40 recent-activity panel).
    pub fn recent(&self, limit: usize) -> Result<Vec<Event>, AuditError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT seq, ts, event_type, payload_json, prev_hash, hash FROM events ORDER BY seq DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], Self::row_to_event)?;
        rows.map(|r| Self::decode(r?)).collect()
    }

    /// One event by `seq`.
    pub fn event(&self, seq: u64) -> Result<Option<Event>, AuditError> {
        let raw = self
            .conn
            .query_row(
                "SELECT seq, ts, event_type, payload_json, prev_hash, hash FROM events WHERE seq = ?1",
                params![seq],
                Self::row_to_event,
            )
            .optional()?;
        raw.map(Self::decode).transpose()
    }

    /// Recompute every hash and link from genesis; returns the chain length.
    pub fn verify_chain(&self) -> Result<u64, AuditError> {
        let mut stmt =
            self.conn.prepare("SELECT seq, ts, event_type, payload_json, prev_hash, hash FROM events ORDER BY seq ASC")?;
        let rows = stmt.query_map([], Self::row_to_event)?;
        let mut expected_seq = 1u64;
        let mut expected_prev = GENESIS_HASH.to_string();
        for raw in rows {
            let ev = Self::decode(raw?)?;
            if ev.seq != expected_seq {
                return Err(AuditError::SeqGap { expected: expected_seq, found: ev.seq });
            }
            if ev.prev_hash != expected_prev {
                return Err(AuditError::PrevHashMismatch { seq: ev.seq, expected: expected_prev, found: ev.prev_hash });
            }
            let recomputed = event_hash(ev.seq, &ev.ts, ev.event_type, &ev.payload, &ev.prev_hash);
            if recomputed != ev.hash {
                return Err(AuditError::ChainBroken { seq: ev.seq, expected: recomputed, found: ev.hash });
            }
            expected_prev = ev.hash;
            expected_seq += 1;
        }
        Ok(expected_seq - 1)
    }

    /// Sign the current head (or the genesis state for an empty chain) with
    /// the box's key as an I10 anchor record (R46).
    pub fn signed_head(&self, key: &SigningKey, pseudonym: &str) -> Result<AnchorRecord, AuditError> {
        let head = self.head()?.unwrap_or(Head { chain_length: 0, head_hash: GENESIS_HASH.to_string() });
        Ok(AnchorRecord::sign(key, pseudonym, head.chain_length, &head.head_hash, &now_rfc3339())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::validate_audit_event;

    /// BRIEF "Audit chain": append-only — no UPDATE or DELETE on `events`
    /// anywhere in this module.
    #[test]
    fn source_never_updates_or_deletes_events() {
        let src = include_str!("audit.rs").to_ascii_lowercase();
        // The needles are assembled so this test's own text cannot match them.
        let update_needle = ["update", "events"].join(" ");
        let delete_needle = ["delete", "from", "events"].join(" ");
        assert!(!src.contains(&update_needle), "audit.rs must never {update_needle}");
        assert!(!src.contains(&delete_needle), "audit.rs must never {delete_needle}");
        assert!(src.contains("insert into events"), "sanity: the scan sees the real SQL");
    }

    #[test]
    fn event_types_round_trip_and_registry_is_closed() {
        assert_eq!(EventType::ALL.len(), 12);
        assert_eq!(EventType::BundleExported.as_str(), "bundle.exported");
        for t in EventType::ALL {
            assert_eq!(serde_json::to_value(t).expect("ser"), json!(t.as_str()));
            assert_eq!(t.as_str().parse::<EventType>().expect("parse"), t);
        }
        assert!(matches!("events.deleted".parse::<EventType>(), Err(AuditError::UnknownEventType(_))));
    }

    #[test]
    fn append_links_hashes_and_chain_verifies() {
        let chain = AuditChain::open_in_memory().expect("open");
        assert!(chain.head().expect("head").is_none());
        assert_eq!(chain.verify_chain().expect("verify empty"), 0);
        let e1 = chain.append(EventType::NoticeRaised, json!({ "class": "example.com" })).expect("append");
        let e2 = chain.append(EventType::SwitchChanged, json!({ "class": "example.com", "egress": true })).expect("append");
        let e3 = chain.append(EventType::Undo, json!({ "of_seq": 2 })).expect("append");
        assert_eq!((e1.seq, e2.seq, e3.seq), (1, 2, 3));
        assert_eq!(e1.prev_hash, GENESIS_HASH);
        assert_eq!(e2.prev_hash, e1.hash);
        assert_eq!(e3.prev_hash, e2.hash);
        assert_eq!(e1.hash, event_hash(1, &e1.ts, EventType::NoticeRaised, &e1.payload, GENESIS_HASH));
        assert_eq!(chain.head().expect("head"), Some(Head { chain_length: 3, head_hash: e3.hash.clone() }));
        assert_eq!(chain.verify_chain().expect("verify"), 3);
        assert_eq!(chain.len().expect("len"), 3);
        for e in chain.events(1, 10).expect("events") {
            validate_audit_event(&serde_json::to_value(&e).expect("ser")).expect("schema");
        }
        assert_eq!(chain.events(2, 1).expect("events"), vec![e2.clone()]);
        assert_eq!(chain.recent(2).expect("recent"), vec![e3.clone(), e2.clone()]);
        assert_eq!(chain.event(3).expect("event"), Some(e3));
        assert_eq!(chain.event(4).expect("event"), None);
    }

    #[test]
    fn payload_must_be_an_object() {
        let chain = AuditChain::open_in_memory().expect("open");
        assert!(matches!(chain.append(EventType::Undo, json!("text")), Err(AuditError::PayloadNotObject)));
        assert!(chain.is_empty().expect("empty"));
    }

    #[test]
    fn signed_head_verifies_and_fails_with_another_key() {
        let chain = AuditChain::open_in_memory().expect("open");
        let key = SigningKey::generate().expect("gen");
        let pseudonym = "ab".repeat(32);
        let genesis = chain.signed_head(&key, &pseudonym).expect("sign empty");
        assert_eq!(genesis.chain_length, 0);
        assert_eq!(genesis.head_hash, GENESIS_HASH);
        genesis.verify(&key.verifying_key()).expect("verify");
        chain.append(EventType::TokenRotated, json!({})).expect("append");
        chain.append(EventType::AnchorSent, json!({ "chain_length": 1 })).expect("append");
        let rec = chain.signed_head(&key, &pseudonym).expect("sign");
        assert_eq!(rec.chain_length, 2);
        assert_eq!(rec.head_hash, chain.head().expect("head").expect("some").head_hash);
        assert_eq!(rec.pseudonym, pseudonym);
        rec.verify(&key.verifying_key()).expect("verify");
        crate::schemas::validate_anchor_record(&serde_json::to_value(&rec).expect("ser")).expect("schema");
        let other = SigningKey::generate().expect("gen");
        assert!(rec.verify(&other.verifying_key()).is_err());
        let mut forged = rec.clone();
        forged.chain_length = 9;
        assert!(forged.verify(&key.verifying_key()).is_err());
    }

    #[test]
    fn file_backed_chain_persists_across_reopen() {
        let dir = crate::test_support::TestDir::new("audit");
        let path = dir.join("audit.db");
        let head = {
            let chain = AuditChain::open(&path).expect("open");
            chain.append(EventType::HostingPurge, json!({})).expect("append");
            chain.head().expect("head")
        };
        let chain = AuditChain::open(&path).expect("reopen");
        assert_eq!(chain.head().expect("head"), head);
        assert_eq!(chain.verify_chain().expect("verify"), 1);
        drop(chain);
    }
}
