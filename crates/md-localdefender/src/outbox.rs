//! The outbox: messages the box could not drop into the mailbox, kept in
//! `$MD_DATA_DIR/outbox.db` until delivered (BRIEF "Consent projection":
//! "on failure, queue in outbox.db and retry").
//!
//! R25: the box is the source of truth; a `consent.update` is never lost
//! because the mailbox was down — it is queued with the `consent_seq` it was
//! given and delivered in order. R5: the purge empties the outbox. The
//! schema goes through `md_core::migrations` (additive-only); deletes run
//! from code, never from a migration.

use md_core::migrations::{self, Migration, MigrationError};
use md_core::time::now_rfc3339;
use md_core::MessageType;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use std::path::Path;

/// Migration 1: the `outbox` table.
const OUTBOX_SQL_V1: &str = "
CREATE TABLE IF NOT EXISTS outbox (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    message_type    TEXT    NOT NULL,
    payload_json    TEXT    NOT NULL,
    idempotency_key TEXT    NOT NULL UNIQUE,
    created_at      TEXT    NOT NULL,
    attempts        INTEGER NOT NULL DEFAULT 0,
    last_error      TEXT
);
";

/// Typed errors of the outbox.
#[derive(Debug, thiserror::Error)]
pub enum OutboxError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Migration failed.
    #[error(transparent)]
    Migration(#[from] MigrationError),
    /// Serialisation failure.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// A stored message_type is not a Phase 1 type.
    #[error("unknown message type {0:?} in outbox")]
    UnknownType(String),
}

/// A raw `outbox` row: `(id, message_type, payload_json, idempotency_key, created_at, attempts, last_error)`.
type RawRow = (i64, String, String, String, String, u32, Option<String>);

/// One queued message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxEntry {
    /// Row id (delivery order).
    pub id: i64,
    /// The message type.
    pub message_type: MessageType,
    /// The plaintext payload (sealed only at send time, to the current
    /// Layer-1 key).
    pub payload: Value,
    /// Fixed per logical message so a retry is replay-safe at the mailbox.
    pub idempotency_key: String,
    /// RFC 3339 time of queuing.
    pub created_at: String,
    /// Delivery attempts so far.
    pub attempts: u32,
    /// Last failure reason.
    pub last_error: Option<String>,
}

/// The outbox store.
pub struct Outbox {
    conn: Connection,
}

impl std::fmt::Debug for Outbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Outbox").finish_non_exhaustive()
    }
}

impl Outbox {
    /// Open (creating and migrating) the outbox at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, OutboxError> {
        Self::open_with_pragmas(path, "")
    }

    /// Open the outbox at `path` and run `pragmas` after the WAL/NORMAL setup
    /// (`PRAGMA synchronous = OFF;` for test fixtures on slow-fsync hosts).
    pub fn open_with_pragmas(path: impl AsRef<Path>, pragmas: &str) -> Result<Self, OutboxError> {
        Self::init(Connection::open(path)?, pragmas)
    }

    /// An in-memory outbox (tests).
    pub fn open_in_memory() -> Result<Self, OutboxError> {
        Self::init(Connection::open_in_memory()?, "")
    }

    fn init(conn: Connection, pragmas: &str) -> Result<Self, OutboxError> {
        // synchronous = OFF only while switching the journal mode (a fresh file
        // would otherwise pay two fsyncs), then WAL + NORMAL.
        conn.execute_batch("PRAGMA synchronous = OFF; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        if !pragmas.trim().is_empty() {
            conn.execute_batch(pragmas)?;
        }
        migrations::apply(&conn, &[Migration::new(1, OUTBOX_SQL_V1)])?;
        Ok(Self { conn })
    }

    /// Queue a message; returns the stored entry.
    pub fn enqueue(&self, message_type: MessageType, payload: &Value, idempotency_key: &str) -> Result<OutboxEntry, OutboxError> {
        let created_at = now_rfc3339();
        let payload_json = serde_json::to_string(payload)?;
        self.conn.execute(
            "INSERT INTO outbox (message_type, payload_json, idempotency_key, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![message_type.as_str(), payload_json, idempotency_key, created_at],
        )?;
        Ok(OutboxEntry {
            id: self.conn.last_insert_rowid(),
            message_type,
            payload: payload.clone(),
            idempotency_key: idempotency_key.to_string(),
            created_at,
            attempts: 0,
            last_error: None,
        })
    }

    fn decode(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawRow> {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?))
    }

    fn to_entry(raw: RawRow) -> Result<OutboxEntry, OutboxError> {
        let (id, message_type, payload_json, idempotency_key, created_at, attempts, last_error) = raw;
        Ok(OutboxEntry {
            id,
            message_type: message_type.parse().map_err(|_| OutboxError::UnknownType(message_type.clone()))?,
            payload: serde_json::from_str(&payload_json)?,
            idempotency_key,
            created_at,
            attempts,
            last_error,
        })
    }

    /// Queued messages in delivery order, at most `limit`.
    pub fn pending(&self, limit: usize) -> Result<Vec<OutboxEntry>, OutboxError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT id, message_type, payload_json, idempotency_key, created_at, attempts, last_error FROM outbox ORDER BY id ASC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], Self::decode)?;
        rows.map(|r| Self::to_entry(r?)).collect()
    }

    /// Record a failed delivery attempt.
    pub fn record_failure(&self, id: i64, error: &str) -> Result<(), OutboxError> {
        self.conn.execute(
            "UPDATE outbox SET attempts = attempts + 1, last_error = ?2 WHERE id = ?1",
            params![id, error],
        )?;
        Ok(())
    }

    /// Remove a delivered (or permanently refused) message.
    pub fn remove(&self, id: i64) -> Result<bool, OutboxError> {
        Ok(self.conn.execute("DELETE FROM outbox WHERE id = ?1", params![id])? > 0)
    }

    /// Number of queued messages, optionally of one type.
    pub fn count(&self, message_type: Option<MessageType>) -> Result<u64, OutboxError> {
        let n: u64 = match message_type {
            Some(t) => self.conn.query_row("SELECT COUNT(*) FROM outbox WHERE message_type = ?1", params![t.as_str()], |r| r.get(0))?,
            None => self.conn.query_row("SELECT COUNT(*) FROM outbox", [], |r| r.get(0))?,
        };
        Ok(n)
    }

    /// Delete every queued message (R5 purge); returns the number deleted.
    pub fn purge(&self) -> Result<u64, OutboxError> {
        Ok(self.conn.execute("DELETE FROM outbox", [])? as u64)
    }

    /// The entry with `id`, if queued.
    pub fn get(&self, id: i64) -> Result<Option<OutboxEntry>, OutboxError> {
        let raw = self
            .conn
            .query_row(
                "SELECT id, message_type, payload_json, idempotency_key, created_at, attempts, last_error FROM outbox WHERE id = ?1",
                params![id],
                Self::decode,
            )
            .optional()?;
        raw.map(Self::to_entry).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn enqueue_pending_failure_remove_purge() {
        let ob = Outbox::open_in_memory().expect("open");
        let a = ob.enqueue(MessageType::ConsentUpdate, &json!({ "consent_seq": 1 }), "k1").expect("enqueue");
        let b = ob.enqueue(MessageType::ConsentUpdate, &json!({ "consent_seq": 2 }), "k2").expect("enqueue");
        assert_eq!(ob.count(Some(MessageType::ConsentUpdate)).expect("count"), 2);
        assert_eq!(ob.count(Some(MessageType::AnchorRecord)).expect("count"), 0);
        let p = ob.pending(10).expect("pending");
        assert_eq!(p.iter().map(|e| e.id).collect::<Vec<_>>(), vec![a.id, b.id], "delivery order");
        ob.record_failure(a.id, "unreachable").expect("fail");
        let got = ob.get(a.id).expect("get").expect("some");
        assert_eq!(got.attempts, 1);
        assert_eq!(got.last_error.as_deref(), Some("unreachable"));
        assert!(ob.remove(a.id).expect("remove"));
        assert!(!ob.remove(a.id).expect("remove again"));
        assert_eq!(ob.purge().expect("purge"), 1);
        assert_eq!(ob.count(None).expect("count"), 0);
        assert!(ob.enqueue(MessageType::ConsentUpdate, &json!({}), "k2").is_ok(), "key reusable after purge");
    }
}
