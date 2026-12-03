//! The mailbox store: rusqlite `$MD_DATA_DIR/mailbox.db` (BRIEF "I19 mailbox
//! service": tables mailboxes, setup_codes, tokens, messages) with
//! additive-only migrations through [`md_core::migrations`].
//!
//! R67: tokens are stored only as their SHA3-256 hash, so a copy of the
//! database does not yield a usable token. R105: the mailbox_id is held here
//! and in Layer-1's lookup table only.

use md_core::migrations::{self, Migration, MigrationError};
use md_core::time::{now_rfc3339, parse_rfc3339};
use rusqlite::{params, Connection, OptionalExtension};

/// Schema migration 1. Additive-only: the runner refuses DROP / RENAME /
/// DELETE / TRUNCATE tokens, so later changes can only add tables, columns
/// and indexes (TOPOLOGY §3 `data-schema`).
pub const MIGRATION_1: &str = "
CREATE TABLE IF NOT EXISTS mailboxes (
    mailbox_id     TEXT PRIMARY KEY,
    box_sig_pubkey TEXT NOT NULL,
    box_kem_pubkey TEXT NOT NULL,
    created_at     TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS setup_codes (
    code        TEXT PRIMARY KEY,
    consumed_at TEXT,
    mailbox_id  TEXT
);
CREATE TABLE IF NOT EXISTS tokens (
    token_hash    TEXT PRIMARY KEY,
    mailbox_id    TEXT NOT NULL REFERENCES mailboxes(mailbox_id),
    issued_at     TEXT NOT NULL,
    expires_at    TEXT NOT NULL,
    superseded_at TEXT
);
CREATE INDEX IF NOT EXISTS tokens_by_mailbox ON tokens(mailbox_id);
CREATE TABLE IF NOT EXISTS messages (
    receipt_id      TEXT PRIMARY KEY,
    mailbox_id      TEXT NOT NULL REFERENCES mailboxes(mailbox_id),
    direction       TEXT NOT NULL CHECK (direction IN ('to_layer1', 'to_box')),
    idempotency_key TEXT NOT NULL,
    envelope_json   TEXT NOT NULL,
    received_at     TEXT NOT NULL,
    acked_at        TEXT,
    UNIQUE (mailbox_id, idempotency_key)
);
CREATE INDEX IF NOT EXISTS messages_pending ON messages(direction, acked_at, mailbox_id);
";

/// Schema migration 2 (additive): nonces presented to
/// `POST /v1/mailboxes/{id}/reauth`, kept until `expires_at` so a captured
/// re-authentication cannot be replayed (R67, R68). Rows are purged from
/// code, never from a migration.
pub const MIGRATION_2: &str = "
CREATE TABLE IF NOT EXISTS reauth_nonces (
    mailbox_id TEXT NOT NULL,
    nonce      TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    PRIMARY KEY (mailbox_id, nonce)
);
";

/// The ordered migrations of this store.
pub fn migrations() -> Vec<Migration> {
    vec![Migration::new(1, MIGRATION_1), Migration::new(2, MIGRATION_2)]
}

/// Apply every pending migration; returns the schema version.
pub fn migrate(conn: &Connection) -> Result<u32, MigrationError> {
    migrations::apply(conn, &migrations())
}

/// Which way a message travels through the mailbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Dropped by the box, picked up by Layer-1.
    ToLayer1,
    /// Dropped by Layer-1, picked up by the box.
    ToBox,
}

impl Direction {
    /// The stored column value.
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::ToLayer1 => "to_layer1",
            Direction::ToBox => "to_box",
        }
    }
}

/// One registered mailbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MailboxRow {
    /// `mbx_<uuid v4>`.
    pub mailbox_id: String,
    /// Base64 ML-DSA-65 verifying key registered at setup.
    pub box_sig_pubkey: String,
    /// Base64 ML-KEM-768 public key registered at setup.
    pub box_kem_pubkey: String,
    /// RFC 3339 UTC.
    pub created_at: String,
}

/// One issued token (hash only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenRow {
    /// The mailbox the token is bound to.
    pub mailbox_id: String,
    /// RFC 3339 UTC.
    pub issued_at: String,
    /// RFC 3339 UTC; the token is refused from this instant on.
    pub expires_at: String,
    /// RFC 3339 UTC when a rotation replaced it; `None` while current.
    pub superseded_at: Option<String>,
}

impl TokenRow {
    /// R67 "rotated": a token is valid while it has not expired and, once
    /// rotated out, only for `grace_secs` after the rotation.
    pub fn is_valid_at(&self, now: &chrono::DateTime<chrono::Utc>, grace_secs: u64) -> bool {
        let Ok(expires) = parse_rfc3339(&self.expires_at) else { return false };
        if *now >= expires {
            return false;
        }
        match &self.superseded_at {
            None => true,
            Some(s) => match parse_rfc3339(s) {
                Ok(at) => *now < at + chrono::Duration::seconds(i64::try_from(grace_secs).unwrap_or(i64::MAX)),
                Err(_) => false,
            },
        }
    }
}

/// A pending message as handed to a pickup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingMessage {
    /// The receipt the drop returned; used to ack.
    pub receipt_id: String,
    /// The envelope exactly as dropped.
    pub envelope_json: String,
}

/// Insert-or-ignore the configured setup codes (`MD_SETUP_CODES`; A-4 stand-in
/// for factory-pressed keys R68 and the setup protocol Q105).
pub fn seed_setup_codes(conn: &Connection, codes: &[String]) -> Result<usize, rusqlite::Error> {
    let mut inserted = 0;
    for code in codes.iter().map(|c| c.trim()).filter(|c| !c.is_empty()) {
        inserted += conn.execute("INSERT OR IGNORE INTO setup_codes (code) VALUES (?1)", params![code])?;
    }
    Ok(inserted)
}

/// Record a freshly allocated one-time setup code (`POST /v1/admin/setup-codes`,
/// R116; A-4): `true` when it was new, `false` when the code already exists
/// (the caller then draws another one).
pub fn allocate_setup_code(conn: &Connection, code: &str) -> Result<bool, rusqlite::Error> {
    let changed = conn.execute("INSERT OR IGNORE INTO setup_codes (code) VALUES (?1)", params![code])?;
    Ok(changed == 1)
}

/// Consume a setup code exactly once: `true` when this call consumed it,
/// `false` when it is unknown or already consumed (both answer 409).
pub fn consume_setup_code(conn: &Connection, code: &str, mailbox_id: &str) -> Result<bool, rusqlite::Error> {
    let changed = conn.execute(
        "UPDATE setup_codes SET consumed_at = ?1, mailbox_id = ?2 WHERE code = ?3 AND consumed_at IS NULL",
        params![now_rfc3339(), mailbox_id, code],
    )?;
    Ok(changed == 1)
}

/// Register a mailbox.
pub fn insert_mailbox(conn: &Connection, row: &MailboxRow) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO mailboxes (mailbox_id, box_sig_pubkey, box_kem_pubkey, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![row.mailbox_id, row.box_sig_pubkey, row.box_kem_pubkey, row.created_at],
    )?;
    Ok(())
}

/// Look a mailbox up.
pub fn mailbox(conn: &Connection, mailbox_id: &str) -> Result<Option<MailboxRow>, rusqlite::Error> {
    conn.query_row(
        "SELECT mailbox_id, box_sig_pubkey, box_kem_pubkey, created_at FROM mailboxes WHERE mailbox_id = ?1",
        params![mailbox_id],
        |r| Ok(MailboxRow { mailbox_id: r.get(0)?, box_sig_pubkey: r.get(1)?, box_kem_pubkey: r.get(2)?, created_at: r.get(3)? }),
    )
    .optional()
}

/// Record an issued token by hash.
pub fn insert_token(conn: &Connection, token_hash: &str, row: &TokenRow) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO tokens (token_hash, mailbox_id, issued_at, expires_at, superseded_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![token_hash, row.mailbox_id, row.issued_at, row.expires_at, row.superseded_at],
    )?;
    Ok(())
}

/// Mark every current token of a mailbox as superseded now (R67 rotation);
/// returns how many were rotated out.
pub fn supersede_tokens(conn: &Connection, mailbox_id: &str) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "UPDATE tokens SET superseded_at = ?1 WHERE mailbox_id = ?2 AND superseded_at IS NULL",
        params![now_rfc3339(), mailbox_id],
    )
}

/// Look a token up by hash.
pub fn token(conn: &Connection, token_hash: &str) -> Result<Option<TokenRow>, rusqlite::Error> {
    conn.query_row(
        "SELECT mailbox_id, issued_at, expires_at, superseded_at FROM tokens WHERE token_hash = ?1",
        params![token_hash],
        |r| Ok(TokenRow { mailbox_id: r.get(0)?, issued_at: r.get(1)?, expires_at: r.get(2)?, superseded_at: r.get(3)? }),
    )
    .optional()
}

/// Remember a re-authentication nonce until `expires_at`: `true` when it was
/// new, `false` when `(mailbox_id, nonce)` was presented before (a replay).
pub fn record_nonce(conn: &Connection, mailbox_id: &str, nonce: &str, expires_at: &str) -> Result<bool, rusqlite::Error> {
    let changed = conn.execute(
        "INSERT OR IGNORE INTO reauth_nonces (mailbox_id, nonce, expires_at) VALUES (?1, ?2, ?3)",
        params![mailbox_id, nonce, expires_at],
    )?;
    Ok(changed == 1)
}

/// Forget nonces whose `expires_at` is at or before `now` (RFC 3339 strings
/// of one format compare chronologically); returns how many went.
pub fn purge_expired_nonces(conn: &Connection, now: &str) -> Result<usize, rusqlite::Error> {
    conn.execute("DELETE FROM reauth_nonces WHERE expires_at <= ?1", params![now])
}

/// The receipt previously issued for `(mailbox_id, idempotency_key)`, if any.
pub fn receipt_for(conn: &Connection, mailbox_id: &str, idempotency_key: &str) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT receipt_id FROM messages WHERE mailbox_id = ?1 AND idempotency_key = ?2",
        params![mailbox_id, idempotency_key],
        |r| r.get(0),
    )
    .optional()
}

/// Store a message; the UNIQUE(mailbox_id, idempotency_key) index guarantees
/// no duplicate even under a concurrent replay.
pub fn insert_message(
    conn: &Connection,
    receipt_id: &str,
    mailbox_id: &str,
    direction: Direction,
    idempotency_key: &str,
    envelope_json: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO messages (receipt_id, mailbox_id, direction, idempotency_key, envelope_json, received_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![receipt_id, mailbox_id, direction.as_str(), idempotency_key, envelope_json, now_rfc3339()],
    )?;
    Ok(())
}

/// Not-yet-acked messages in `direction`, oldest first; `mailbox_id = None`
/// spans every mailbox (the Layer-1 pickup).
pub fn pending(
    conn: &Connection,
    direction: Direction,
    mailbox_id: Option<&str>,
    limit: usize,
) -> Result<Vec<PendingMessage>, rusqlite::Error> {
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let mut out = Vec::new();
    match mailbox_id {
        Some(id) => {
            let mut stmt = conn.prepare(
                "SELECT receipt_id, envelope_json FROM messages
                 WHERE direction = ?1 AND acked_at IS NULL AND mailbox_id = ?2
                 ORDER BY rowid LIMIT ?3",
            )?;
            let rows = stmt.query_map(params![direction.as_str(), id, limit], |r| {
                Ok(PendingMessage { receipt_id: r.get(0)?, envelope_json: r.get(1)? })
            })?;
            for row in rows {
                out.push(row?);
            }
        }
        None => {
            let mut stmt = conn.prepare(
                "SELECT receipt_id, envelope_json FROM messages
                 WHERE direction = ?1 AND acked_at IS NULL
                 ORDER BY rowid LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![direction.as_str(), limit], |r| {
                Ok(PendingMessage { receipt_id: r.get(0)?, envelope_json: r.get(1)? })
            })?;
            for row in rows {
                out.push(row?);
            }
        }
    }
    Ok(out)
}

/// Ack receipts in `direction` (scoped to one mailbox for the box side);
/// receipts that are unknown, already acked or belong elsewhere are ignored.
/// Returns how many were newly acked.
pub fn ack(
    conn: &Connection,
    direction: Direction,
    mailbox_id: Option<&str>,
    receipt_ids: &[String],
) -> Result<usize, rusqlite::Error> {
    let now = now_rfc3339();
    let mut acked = 0;
    for receipt in receipt_ids {
        acked += match mailbox_id {
            Some(id) => conn.execute(
                "UPDATE messages SET acked_at = ?1
                 WHERE receipt_id = ?2 AND direction = ?3 AND mailbox_id = ?4 AND acked_at IS NULL",
                params![now, receipt, direction.as_str(), id],
            )?,
            None => conn.execute(
                "UPDATE messages SET acked_at = ?1
                 WHERE receipt_id = ?2 AND direction = ?3 AND acked_at IS NULL",
                params![now, receipt, direction.as_str()],
            )?,
        };
    }
    Ok(acked)
}

/// Total stored messages for a mailbox (acked or not); used by tests to show
/// a replay stored nothing.
pub fn message_count(conn: &Connection, mailbox_id: &str) -> Result<u64, rusqlite::Error> {
    conn.query_row("SELECT COUNT(*) FROM messages WHERE mailbox_id = ?1", params![mailbox_id], |r| r.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_core::time::{now, to_rfc3339};

    #[test]
    fn migration_is_additive_and_idempotent() {
        for m in migrations() {
            migrations::check_additive(m.version, &m.sql).expect("additive");
        }
        let conn = Connection::open_in_memory().expect("db");
        assert_eq!(migrate(&conn).expect("migrate"), 2);
        assert_eq!(migrate(&conn).expect("again"), 2);
    }

    #[test]
    fn reauth_nonces_are_single_use_until_they_expire() {
        let conn = Connection::open_in_memory().expect("db");
        migrate(&conn).expect("migrate");
        assert!(record_nonce(&conn, "mbx_a", "n1", "2026-11-12T03:05:00.000Z").expect("record"));
        assert!(!record_nonce(&conn, "mbx_a", "n1", "2026-11-12T03:09:00.000Z").expect("replay"), "same nonce, same mailbox");
        assert!(record_nonce(&conn, "mbx_b", "n1", "2026-11-12T03:05:00.000Z").expect("other mailbox"), "nonces are per mailbox");
        assert_eq!(purge_expired_nonces(&conn, "2026-11-12T03:04:59.000Z").expect("purge"), 0);
        assert_eq!(purge_expired_nonces(&conn, "2026-11-12T03:05:00.000Z").expect("purge"), 2);
        assert!(record_nonce(&conn, "mbx_a", "n1", "2026-11-12T03:10:00.000Z").expect("after expiry"));
    }

    #[test]
    fn setup_codes_seed_once_and_consume_once() {
        let conn = Connection::open_in_memory().expect("db");
        migrate(&conn).expect("migrate");
        assert_eq!(seed_setup_codes(&conn, &["a".into(), " b ".into(), "".into()]).expect("seed"), 2);
        assert_eq!(seed_setup_codes(&conn, &["a".into()]).expect("seed again"), 0);
        assert!(consume_setup_code(&conn, "a", "mbx_x").expect("consume"));
        assert!(!consume_setup_code(&conn, "a", "mbx_y").expect("second use"));
        assert!(!consume_setup_code(&conn, "unknown", "mbx_y").expect("unknown"));
        assert!(allocate_setup_code(&conn, "fresh").expect("allocate"));
        assert!(!allocate_setup_code(&conn, "fresh").expect("allocate again"), "a code exists once");
        assert!(!allocate_setup_code(&conn, "a").expect("consumed code"), "a consumed code is not re-issued");
        assert!(consume_setup_code(&conn, "fresh", "mbx_z").expect("consume allocated"));
        assert!(!consume_setup_code(&conn, "fresh", "mbx_w").expect("one-shot"));
    }

    #[test]
    fn token_validity_honours_expiry_and_grace() {
        let t = now();
        let fresh = TokenRow {
            mailbox_id: "m".into(),
            issued_at: to_rfc3339(&t),
            expires_at: to_rfc3339(&(t + chrono::Duration::seconds(60))),
            superseded_at: None,
        };
        assert!(fresh.is_valid_at(&t, 10));
        assert!(!fresh.is_valid_at(&(t + chrono::Duration::seconds(60)), 10), "expired at expires_at");
        let rotated = TokenRow { superseded_at: Some(to_rfc3339(&t)), ..fresh.clone() };
        assert!(rotated.is_valid_at(&(t + chrono::Duration::seconds(5)), 10), "inside grace");
        assert!(!rotated.is_valid_at(&(t + chrono::Duration::seconds(10)), 10), "grace over");
        assert!(!rotated.is_valid_at(&t, 0), "grace 0 refuses at once");
        let garbage = TokenRow { expires_at: "never".into(), ..fresh };
        assert!(!garbage.is_valid_at(&t, 10));
    }

    #[test]
    fn messages_are_scoped_by_direction_and_mailbox() {
        let conn = Connection::open_in_memory().expect("db");
        migrate(&conn).expect("migrate");
        for id in ["mbx_a", "mbx_b"] {
            insert_mailbox(&conn, &MailboxRow { mailbox_id: id.into(), box_sig_pubkey: "s".into(), box_kem_pubkey: "k".into(), created_at: now_rfc3339() })
                .expect("mailbox");
        }
        insert_message(&conn, "r1", "mbx_a", Direction::ToLayer1, "k1", "{}").expect("m1");
        insert_message(&conn, "r2", "mbx_b", Direction::ToLayer1, "k2", "{}").expect("m2");
        insert_message(&conn, "r3", "mbx_a", Direction::ToBox, "k3", "{}").expect("m3");
        assert!(insert_message(&conn, "r4", "mbx_a", Direction::ToLayer1, "k1", "{}").is_err(), "unique idempotency");
        assert_eq!(receipt_for(&conn, "mbx_a", "k1").expect("q"), Some("r1".into()));
        assert_eq!(pending(&conn, Direction::ToLayer1, None, 100).expect("q").len(), 2);
        assert_eq!(pending(&conn, Direction::ToLayer1, None, 1).expect("q").len(), 1);
        assert_eq!(pending(&conn, Direction::ToBox, Some("mbx_a"), 100).expect("q")[0].receipt_id, "r3");
        assert!(pending(&conn, Direction::ToBox, Some("mbx_b"), 100).expect("q").is_empty());
        // The box of mailbox b cannot ack a's message; layer1 cannot ack a to_box message.
        assert_eq!(ack(&conn, Direction::ToBox, Some("mbx_b"), &["r3".into()]).expect("ack"), 0);
        assert_eq!(ack(&conn, Direction::ToLayer1, None, &["r3".into()]).expect("ack"), 0);
        assert_eq!(ack(&conn, Direction::ToLayer1, None, &["r1".into(), "r2".into(), "nope".into()]).expect("ack"), 2);
        assert_eq!(ack(&conn, Direction::ToLayer1, None, &["r1".into()]).expect("ack again"), 0);
        assert!(pending(&conn, Direction::ToLayer1, None, 100).expect("q").is_empty());
        assert_eq!(message_count(&conn, "mbx_a").expect("count"), 2);
    }
}
