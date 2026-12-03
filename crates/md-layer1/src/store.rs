//! The Layer-1 store: rusqlite `$MD_DATA_DIR/layer1.db` with additive-only
//! migrations run by `md_core::migrations` (BRIEF "Layer-1 spine", Stores).
//!
//! Tables:
//! * `consent_projection(pseudonym PK, consent_seq, switches_json, updated_at)` — I15, R25.
//! * `anchors(id, pseudonym, chain_length, head_hash, signed_at, key_id, sig, received_at)` — I10, R46.
//! * `transactions(transaction_id PK, customer_id UNIQUE, mailbox_id, pseudonym, product_ref, body_json, received_at)`
//!   — the per-transaction lookup table (R24, R105): THE named threat-model
//!   surface; the only place a `customer_id` meets a `mailbox_id`.
//! * `metrics(id, window_start, window_end, name, value, privacy_class, labels_json, received_at)` — I8, R43.
//! * `refused(id, receipt_id, message_type, reason, at)` — every message that failed a check.
//! * `counters(name PK, value)` — small operational counters (`consent_ignored`, …).
//! * `pseudonym_bindings(pseudonym PK, key_id, mailbox_id, bound_at)` — migration 2:
//!   the signing key and mailbox that first used a pseudonym; a later message
//!   for that pseudonym from another key or mailbox is refused (R24, R27).

use md_core::consent::Switches;
use md_core::messages::{
    AgentMessage, AnchorRecord, ConsentUpdate, MetricLabels, PrivacyClass, TelemetryFeed,
};
use md_core::migrations::{self, Migration, MigrationError};
use md_core::pq::SignatureBlock;
use md_core::time::now_rfc3339;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Migration 1: the five tables of the brief plus `counters`. Additive-only
/// (no DROP/RENAME/DELETE/TRUNCATE; `md_core::migrations::apply` enforces it).
pub const MIGRATION_1: &str = "
CREATE TABLE IF NOT EXISTS consent_projection (
    pseudonym     TEXT    PRIMARY KEY,
    consent_seq   INTEGER NOT NULL,
    switches_json TEXT    NOT NULL,
    updated_at    TEXT    NOT NULL
);
CREATE TABLE IF NOT EXISTS anchors (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    pseudonym    TEXT    NOT NULL,
    chain_length INTEGER NOT NULL,
    head_hash    TEXT    NOT NULL,
    signed_at    TEXT    NOT NULL,
    key_id       TEXT    NOT NULL,
    sig          TEXT    NOT NULL,
    received_at  TEXT    NOT NULL
);
CREATE INDEX IF NOT EXISTS anchors_pseudonym ON anchors (pseudonym, id);
CREATE TABLE IF NOT EXISTS transactions (
    transaction_id TEXT PRIMARY KEY,
    customer_id    TEXT NOT NULL UNIQUE,
    mailbox_id     TEXT NOT NULL,
    pseudonym      TEXT NOT NULL,
    product_ref    TEXT NOT NULL,
    body_json      TEXT NOT NULL,
    received_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS transactions_customer ON transactions (customer_id);
CREATE TABLE IF NOT EXISTS metrics (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    window_start  TEXT NOT NULL,
    window_end    TEXT NOT NULL,
    name          TEXT NOT NULL,
    value         REAL NOT NULL,
    privacy_class TEXT NOT NULL,
    labels_json   TEXT NOT NULL,
    received_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS metrics_name ON metrics (name, id);
CREATE TABLE IF NOT EXISTS refused (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    receipt_id   TEXT NOT NULL,
    message_type TEXT,
    reason       TEXT NOT NULL,
    at           TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS counters (
    name  TEXT    PRIMARY KEY,
    value INTEGER NOT NULL
);
";

/// Migration 2 (additive): the pseudonym → (key_id, mailbox_id) binding.
/// R24 / R27: a pseudonym belongs to the box whose registered key first
/// used it; nobody else may write consent, anchors or messages under it.
pub const MIGRATION_2: &str = "
CREATE TABLE IF NOT EXISTS pseudonym_bindings (
    pseudonym  TEXT PRIMARY KEY,
    key_id     TEXT NOT NULL,
    mailbox_id TEXT NOT NULL,
    bound_at   TEXT NOT NULL
);
";

/// The ordered migration list of this store.
pub fn migrations() -> Vec<Migration> {
    vec![Migration::new(1, MIGRATION_1), Migration::new(2, MIGRATION_2)]
}

/// Typed errors of the store.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A migration was refused or failed.
    #[error("migration: {0}")]
    Migration(#[from] MigrationError),
    /// A stored JSON column does not parse (corrupt row).
    #[error("stored json: {0}")]
    Json(#[from] serde_json::Error),
    /// Filesystem failure creating the data directory.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

/// A row of `consent_projection`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentRow {
    /// The box's pseudonym (hex).
    pub pseudonym: String,
    /// Highest `consent_seq` applied.
    pub consent_seq: u64,
    /// Per-class switches as last applied.
    pub switches: BTreeMap<String, Switches>,
    /// When the projection was last updated (RFC 3339).
    pub updated_at: String,
}

/// Result of applying a `consent.update` (R25).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsentOutcome {
    /// `consent_seq` was greater than the stored one; the projection changed.
    Applied,
    /// `consent_seq` was not greater than `stored`; nothing changed.
    Stale {
        /// The `consent_seq` the projection holds.
        stored: u64,
    },
}

/// A row of `anchors`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorRow {
    /// The box's pseudonym (hex).
    pub pseudonym: String,
    /// Chain length at signing time.
    pub chain_length: u64,
    /// Head hash (sha3-256 hex).
    pub head_hash: String,
    /// When the box signed the head.
    pub signed_at: String,
    /// The box's head signature block.
    pub head_signature: SignatureBlock,
    /// When Layer-1 stored it.
    pub received_at: String,
}

/// Result of inserting an `anchor.record` (R46).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorOutcome {
    /// Stored (chain_length ≥ the last stored one).
    Stored,
    /// Refused: chain_length is below `stored`.
    Regressed {
        /// Last stored chain length for the pseudonym.
        stored: u64,
    },
}

/// A row of `transactions` (R105). Internal only: the `/v2` views are built
/// from explicit field lists and never serialise this struct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionRow {
    /// UUID v4 assigned by Layer-1.
    pub transaction_id: String,
    /// UUID v4 assigned by Layer-1, fresh per transaction.
    pub customer_id: String,
    /// The originating mailbox (never leaves Layer-1).
    pub mailbox_id: String,
    /// The box's pseudonym (never leaves Layer-1).
    pub pseudonym: String,
    /// Which Layer-2 product the message addresses.
    pub product_ref: String,
    /// The message body (≤ 64 KiB canonical).
    pub body: Value,
    /// RFC 3339.
    pub received_at: String,
}

/// A row of `metrics`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetricRow {
    /// Window start (RFC 3339).
    pub window_start: String,
    /// Window end (RFC 3339).
    pub window_end: String,
    /// Metric name.
    pub name: String,
    /// Value.
    pub value: f64,
    /// Declared privacy class (never `per-device-local-only`: refused before storing, R43).
    pub privacy_class: PrivacyClass,
    /// Labels, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<MetricLabels>,
    /// When Layer-1 stored it.
    pub received_at: String,
}

/// A row of `refused`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedRow {
    /// The mailbox receipt of the refused envelope.
    pub receipt_id: String,
    /// Its declared message type, if the envelope parsed that far.
    pub message_type: Option<String>,
    /// Why it was refused.
    pub reason: String,
    /// When (RFC 3339).
    pub at: String,
}

/// A row of `pseudonym_bindings`. Internal only (operators via
/// `/internal/bindings/{pseudonym}`, `layer1Token`); never on the `/v2` side.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingRow {
    /// The pseudonym.
    pub pseudonym: String,
    /// The `key_id` of the box signing key that first used it.
    pub key_id: String,
    /// The mailbox that first used it.
    pub mailbox_id: String,
    /// When the binding was recorded (RFC 3339).
    pub bound_at: String,
}

/// Result of checking a message's `(key_id, mailbox_id)` against the binding
/// of its pseudonym.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingCheck {
    /// No binding yet: the first accepted message will record one.
    Unbound,
    /// Bound to exactly this key and mailbox.
    Matches,
    /// Bound to another key or another mailbox: refuse.
    Other,
}

/// The store handle (cheap to clone; one connection behind a mutex).
#[derive(Clone)]
pub struct Store {
    conn: Arc<Mutex<Connection>>,
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
    }
}

fn privacy_class_str(pc: PrivacyClass) -> &'static str {
    match pc {
        PrivacyClass::AggregateK => "aggregate-k",
        PrivacyClass::PerClassCount => "per-class-count",
        PrivacyClass::PerDeviceLocalOnly => "per-device-local-only",
    }
}

impl Store {
    /// Open (creating directories and the file as needed) and migrate.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        Self::init(conn)
    }

    /// An in-memory store for tests and the acceptance suite.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        migrations::apply(&conn, &migrations())?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    fn with<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let guard = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        f(&guard)
    }

    // ---- consent projection (I15, R25) ------------------------------------

    /// The projection for `pseudonym`, if any.
    pub fn consent(&self, pseudonym: &str) -> Result<Option<ConsentRow>, StoreError> {
        self.with(|c| {
            let row: Option<(String, u64, String, String)> = c
                .query_row(
                    "SELECT pseudonym, consent_seq, switches_json, updated_at FROM consent_projection WHERE pseudonym = ?1",
                    params![pseudonym],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            row.map(|(pseudonym, consent_seq, switches_json, updated_at)| {
                Ok(ConsentRow { pseudonym, consent_seq, switches: serde_json::from_str(&switches_json)?, updated_at })
            })
            .transpose()
        })
    }

    /// R25: apply `update` only if its `consent_seq` is greater than the
    /// stored one; older or equal leaves the projection untouched.
    pub fn apply_consent(&self, update: &ConsentUpdate) -> Result<ConsentOutcome, StoreError> {
        let switches_json = serde_json::to_string(&update.switches)?;
        self.with(|c| {
            let tx = c.unchecked_transaction()?;
            let stored: Option<u64> = tx
                .query_row("SELECT consent_seq FROM consent_projection WHERE pseudonym = ?1", params![update.pseudonym], |r| r.get(0))
                .optional()?;
            if let Some(stored) = stored {
                if update.consent_seq <= stored {
                    return Ok(ConsentOutcome::Stale { stored });
                }
            }
            tx.execute(
                "INSERT INTO consent_projection (pseudonym, consent_seq, switches_json, updated_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(pseudonym) DO UPDATE SET consent_seq = excluded.consent_seq, switches_json = excluded.switches_json, updated_at = excluded.updated_at",
                params![update.pseudonym, update.consent_seq, switches_json, now_rfc3339()],
            )?;
            tx.commit()?;
            Ok(ConsentOutcome::Applied)
        })
    }

    // ---- anchors (I10, R46) ------------------------------------------------

    /// The last stored chain length for `pseudonym`.
    pub fn last_chain_length(&self, pseudonym: &str) -> Result<Option<u64>, StoreError> {
        self.with(|c| {
            Ok(c.query_row(
                "SELECT MAX(chain_length) FROM anchors WHERE pseudonym = ?1",
                params![pseudonym],
                |r| r.get::<_, Option<u64>>(0),
            )?)
        })
    }

    /// R46: store the anchor if `chain_length` is ≥ the last stored one for the
    /// pseudonym (equal = bounded-interval re-anchor); refuse a regression.
    /// The caller has already verified `head_signature`.
    pub fn insert_anchor(&self, record: &AnchorRecord) -> Result<AnchorOutcome, StoreError> {
        self.with(|c| {
            let tx = c.unchecked_transaction()?;
            let stored: Option<u64> =
                tx.query_row("SELECT MAX(chain_length) FROM anchors WHERE pseudonym = ?1", params![record.pseudonym], |r| r.get(0))?;
            if let Some(stored) = stored {
                if record.chain_length < stored {
                    return Ok(AnchorOutcome::Regressed { stored });
                }
            }
            tx.execute(
                "INSERT INTO anchors (pseudonym, chain_length, head_hash, signed_at, key_id, sig, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    record.pseudonym,
                    record.chain_length,
                    record.head_hash,
                    record.signed_at,
                    record.head_signature.key_id,
                    record.head_signature.sig,
                    now_rfc3339()
                ],
            )?;
            tx.commit()?;
            Ok(AnchorOutcome::Stored)
        })
    }

    /// Every anchor stored for `pseudonym`, oldest first.
    pub fn anchors(&self, pseudonym: &str) -> Result<Vec<AnchorRow>, StoreError> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT pseudonym, chain_length, head_hash, signed_at, key_id, sig, received_at FROM anchors WHERE pseudonym = ?1 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map(params![pseudonym], |r| {
                Ok(AnchorRow {
                    pseudonym: r.get(0)?,
                    chain_length: r.get(1)?,
                    head_hash: r.get(2)?,
                    signed_at: r.get(3)?,
                    head_signature: SignatureBlock { alg: md_core::pq::SIG_ALG.to_owned(), key_id: r.get(4)?, sig: r.get(5)? },
                    received_at: r.get(6)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    // ---- transactions (I14, R24, R105) -------------------------------------

    /// R105: assign a fresh `transaction_id` and a fresh `customer_id` (both
    /// UUID v4, never derived from the mailbox or the pseudonym) and keep the
    /// mapping to `mailbox_id` here, and only here.
    pub fn insert_transaction(
        &self,
        mailbox_id: &str,
        msg: &AgentMessage,
    ) -> Result<TransactionRow, StoreError> {
        let row = TransactionRow {
            transaction_id: uuid::Uuid::new_v4().to_string(),
            customer_id: uuid::Uuid::new_v4().to_string(),
            mailbox_id: mailbox_id.to_owned(),
            pseudonym: msg.pseudonym.clone(),
            product_ref: msg.product_ref.clone(),
            body: msg.body.clone(),
            received_at: now_rfc3339(),
        };
        let body_json = serde_json::to_string(&row.body)?;
        self.with(|c| {
            c.execute(
                "INSERT INTO transactions (transaction_id, customer_id, mailbox_id, pseudonym, product_ref, body_json, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![row.transaction_id, row.customer_id, row.mailbox_id, row.pseudonym, row.product_ref, body_json, row.received_at],
            )?;
            Ok(())
        })?;
        Ok(row)
    }

    fn map_transaction(r: &rusqlite::Row<'_>) -> rusqlite::Result<(TransactionRow, String)> {
        Ok((
            TransactionRow {
                transaction_id: r.get(0)?,
                customer_id: r.get(1)?,
                mailbox_id: r.get(2)?,
                pseudonym: r.get(3)?,
                product_ref: r.get(4)?,
                body: Value::Null,
                received_at: r.get(6)?,
            },
            r.get(5)?,
        ))
    }

    const TRANSACTION_COLUMNS: &'static str =
        "transaction_id, customer_id, mailbox_id, pseudonym, product_ref, body_json, received_at";

    /// The newest `limit` transactions, newest first.
    pub fn transactions(&self, limit: usize) -> Result<Vec<TransactionRow>, StoreError> {
        self.with(|c| {
            let mut stmt = c.prepare(&format!(
                "SELECT {} FROM transactions ORDER BY rowid DESC LIMIT ?1",
                Self::TRANSACTION_COLUMNS
            ))?;
            let rows = stmt.query_map(params![limit], Self::map_transaction)?;
            let mut out = Vec::new();
            for r in rows {
                let (mut row, body_json) = r?;
                row.body = serde_json::from_str(&body_json)?;
                out.push(row);
            }
            Ok(out)
        })
    }

    /// Look a transaction up by its `customer_id` (R106 routing).
    pub fn transaction_by_customer(
        &self,
        customer_id: &str,
    ) -> Result<Option<TransactionRow>, StoreError> {
        self.with(|c| {
            let found = c
                .query_row(
                    &format!(
                        "SELECT {} FROM transactions WHERE customer_id = ?1",
                        Self::TRANSACTION_COLUMNS
                    ),
                    params![customer_id],
                    Self::map_transaction,
                )
                .optional()?;
            found
                .map(|(mut row, body_json)| {
                    row.body = serde_json::from_str(&body_json)?;
                    Ok(row)
                })
                .transpose()
        })
    }

    // ---- metrics (I8, R43) ---------------------------------------------------

    /// Store every metric of an accepted feed; returns how many. The caller
    /// has already refused feeds carrying `per-device-local-only` (R43).
    pub fn insert_metrics(&self, feed: &TelemetryFeed) -> Result<usize, StoreError> {
        let now = now_rfc3339();
        self.with(|c| {
            let tx = c.unchecked_transaction()?;
            for m in &feed.metrics {
                let labels_json = serde_json::to_string(&m.labels)?;
                tx.execute(
                    "INSERT INTO metrics (window_start, window_end, name, value, privacy_class, labels_json, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![feed.window_start, feed.window_end, m.name, m.value, privacy_class_str(m.privacy_class), labels_json, now],
                )?;
            }
            tx.commit()?;
            Ok(feed.metrics.len())
        })
    }

    /// Metrics, optionally filtered by `name`, oldest first, at most `limit`.
    pub fn metrics(&self, name: Option<&str>, limit: usize) -> Result<Vec<MetricRow>, StoreError> {
        self.with(|c| {
            let sql = match name {
                Some(_) => "SELECT window_start, window_end, name, value, privacy_class, labels_json, received_at FROM metrics WHERE name = ?1 ORDER BY id ASC LIMIT ?2",
                None => "SELECT window_start, window_end, name, value, privacy_class, labels_json, received_at FROM metrics WHERE ?1 IS NULL ORDER BY id ASC LIMIT ?2",
            };
            let mut stmt = c.prepare(sql)?;
            let rows = stmt.query_map(params![name, limit], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })?;
            let mut out = Vec::new();
            for r in rows {
                let (window_start, window_end, name, value, pc, labels_json, received_at) = r?;
                out.push(MetricRow {
                    window_start,
                    window_end,
                    name,
                    value,
                    privacy_class: serde_json::from_value(Value::String(pc))?,
                    labels: serde_json::from_str(&labels_json)?,
                    received_at,
                });
            }
            Ok(out)
        })
    }

    // ---- refused ------------------------------------------------------------

    /// Record a refused envelope (BRIEF: "recorded in a `refused` table with
    /// the reason and acked; never retried").
    pub fn record_refused(
        &self,
        receipt_id: &str,
        message_type: Option<&str>,
        reason: &str,
    ) -> Result<(), StoreError> {
        self.with(|c| {
            c.execute(
                "INSERT INTO refused (receipt_id, message_type, reason, at) VALUES (?1, ?2, ?3, ?4)",
                params![receipt_id, message_type, reason, now_rfc3339()],
            )?;
            Ok(())
        })
    }

    /// The refused list, oldest first, at most `limit`.
    pub fn refused(&self, limit: usize) -> Result<Vec<RefusedRow>, StoreError> {
        self.with(|c| {
            let mut stmt = c.prepare(
                "SELECT receipt_id, message_type, reason, at FROM refused ORDER BY id ASC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit], |r| {
                Ok(RefusedRow {
                    receipt_id: r.get(0)?,
                    message_type: r.get(1)?,
                    reason: r.get(2)?,
                    at: r.get(3)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    // ---- pseudonym bindings (R24, R27) ------------------------------------------

    /// The binding of `pseudonym`, if any.
    pub fn binding(&self, pseudonym: &str) -> Result<Option<BindingRow>, StoreError> {
        self.with(|c| {
            Ok(c.query_row(
                "SELECT pseudonym, key_id, mailbox_id, bound_at FROM pseudonym_bindings WHERE pseudonym = ?1",
                params![pseudonym],
                |r| Ok(BindingRow { pseudonym: r.get(0)?, key_id: r.get(1)?, mailbox_id: r.get(2)?, bound_at: r.get(3)? }),
            )
            .optional()?)
        })
    }

    /// Compare a sender's `(key_id, mailbox_id)` with the binding of
    /// `pseudonym` (the caller has already verified the envelope signature,
    /// so `key_id` is the registered key of `mailbox_id`).
    pub fn check_binding(
        &self,
        pseudonym: &str,
        key_id: &str,
        mailbox_id: &str,
    ) -> Result<BindingCheck, StoreError> {
        Ok(match self.binding(pseudonym)? {
            None => BindingCheck::Unbound,
            Some(b) if b.key_id == key_id && b.mailbox_id == mailbox_id => BindingCheck::Matches,
            Some(_) => BindingCheck::Other,
        })
    }

    /// Record the binding of `pseudonym` to `(key_id, mailbox_id)` unless one
    /// exists already; returns `true` when this call created it.
    pub fn bind_pseudonym(
        &self,
        pseudonym: &str,
        key_id: &str,
        mailbox_id: &str,
    ) -> Result<bool, StoreError> {
        self.with(|c| {
            let n = c.execute(
                "INSERT OR IGNORE INTO pseudonym_bindings (pseudonym, key_id, mailbox_id, bound_at) VALUES (?1, ?2, ?3, ?4)",
                params![pseudonym, key_id, mailbox_id, now_rfc3339()],
            )?;
            Ok(n == 1)
        })
    }

    // ---- counters -------------------------------------------------------------

    /// Increment the named counter by one.
    pub fn bump(&self, name: &str) -> Result<(), StoreError> {
        self.with(|c| {
            c.execute(
                "INSERT INTO counters (name, value) VALUES (?1, 1) ON CONFLICT(name) DO UPDATE SET value = value + 1",
                params![name],
            )?;
            Ok(())
        })
    }

    /// Every counter.
    pub fn counters(&self) -> Result<BTreeMap<String, u64>, StoreError> {
        self.with(|c| {
            let mut stmt = c.prepare("SELECT name, value FROM counters ORDER BY name ASC")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)))?;
            Ok(rows.collect::<Result<BTreeMap<_, _>, _>>()?)
        })
    }
}
