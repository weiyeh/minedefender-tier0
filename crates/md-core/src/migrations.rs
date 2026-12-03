//! Additive-only migration runner for every rusqlite store (TOPOLOGY §3
//! `data-schema`: "with its additive-only migration rule"; BRIEF: "a
//! migration that drops or alters a column is rejected").
//!
//! A [`Migration`] is a numbered SQL block. [`apply`] runs the blocks whose
//! version exceeds what the `migrations` table records, each inside a
//! transaction, and refuses — before touching the database — any block that
//! is not additive ([`check_additive`]): no `DROP`, `RENAME`, `DELETE`,
//! `TRUNCATE`, no `ALTER TABLE … DROP`. A migration that was already applied
//! must still have the same SHA3-256, so history cannot be rewritten.

use crate::pq::sha3_256_hex;
use crate::time::now_rfc3339;
use rusqlite::{params, Connection, OptionalExtension};
use std::borrow::Cow;

/// Typed errors of the migration runner.
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A migration contains a non-additive statement.
    #[error("migration {version} is not additive: contains `{keyword}`")]
    NotAdditive {
        /// The offending migration.
        version: u32,
        /// The forbidden keyword found.
        keyword: &'static str,
    },
    /// Versions must be strictly ascending from 1.
    #[error("migration versions must be strictly ascending from 1; found {found} after {previous}")]
    BadSequence {
        /// Version before the offending one (0 for none).
        previous: u32,
        /// The offending version.
        found: u32,
    },
    /// An applied migration's SQL differs from what was recorded.
    #[error("migration {version} was applied with a different SQL (recorded {recorded}, now {now})")]
    HistoryRewritten {
        /// The migration.
        version: u32,
        /// SHA3-256 recorded at apply time.
        recorded: String,
        /// SHA3-256 of the SQL presented now.
        now: String,
    },
    /// A `-- migration: <n>` marker could not be parsed.
    #[error("bad migration marker at line {line}: {text}")]
    BadMarker {
        /// 1-based line number.
        line: usize,
        /// The line text.
        text: String,
    },
}

/// One numbered, additive-only migration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migration {
    /// 1-based, strictly ascending.
    pub version: u32,
    /// The SQL block (several statements allowed).
    pub sql: Cow<'static, str>,
}

impl Migration {
    /// Construct from a static or owned SQL string.
    pub fn new(version: u32, sql: impl Into<Cow<'static, str>>) -> Self {
        Self { version, sql: sql.into() }
    }
}

const FORBIDDEN: &[&str] = &["DROP", "RENAME", "DELETE", "TRUNCATE"];

/// Strip `--` line comments so prose cannot trip the keyword scan.
fn strip_comments(sql: &str) -> String {
    sql.lines().map(|l| l.split("--").next().unwrap_or("")).collect::<Vec<_>>().join("\n")
}

/// Reject a non-additive SQL block: any `DROP`, `RENAME`, `DELETE` or
/// `TRUNCATE` token (which covers `DROP TABLE`, `DROP COLUMN`, `ALTER TABLE …
/// DROP`, `ALTER TABLE … RENAME`). Tokens are whole words, so a column named
/// `dropped_at` is fine.
pub fn check_additive(version: u32, sql: &str) -> Result<(), MigrationError> {
    let text = strip_comments(sql).to_ascii_uppercase();
    for token in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if let Some(keyword) = FORBIDDEN.iter().find(|k| **k == token) {
            return Err(MigrationError::NotAdditive { version, keyword });
        }
    }
    Ok(())
}

/// Split a `.sql` contract file into migrations on `-- migration: <n>`
/// marker lines; text before the first marker is ignored (file header).
pub fn parse_sql_file(text: &str) -> Result<Vec<Migration>, MigrationError> {
    let mut out: Vec<Migration> = Vec::new();
    let mut current: Option<(u32, String)> = None;
    for (i, line) in text.lines().enumerate() {
        if let Some(rest) = line.trim().strip_prefix("-- migration:") {
            let version: u32 = rest
                .trim()
                .parse()
                .map_err(|_| MigrationError::BadMarker { line: i + 1, text: line.to_string() })?;
            if let Some((v, sql)) = current.take() {
                out.push(Migration::new(v, sql));
            }
            current = Some((version, String::new()));
        } else if let Some((_, sql)) = current.as_mut() {
            sql.push_str(line);
            sql.push('\n');
        }
    }
    if let Some((v, sql)) = current.take() {
        out.push(Migration::new(v, sql));
    }
    Ok(out)
}

/// Apply the migrations not yet recorded in the `migrations` table; returns
/// the current schema version (0 when nothing was applied).
pub fn apply(conn: &Connection, migrations: &[Migration]) -> Result<u32, MigrationError> {
    let mut previous = 0u32;
    for m in migrations {
        if m.version <= previous {
            return Err(MigrationError::BadSequence { previous, found: m.version });
        }
        check_additive(m.version, &m.sql)?;
        previous = m.version;
    }
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS migrations (
            version    INTEGER PRIMARY KEY,
            applied_at TEXT    NOT NULL,
            sql_sha3   TEXT    NOT NULL
        );",
    )?;
    let mut current = 0u32;
    for m in migrations {
        let digest = sha3_256_hex(m.sql.as_bytes());
        let recorded: Option<String> =
            conn.query_row("SELECT sql_sha3 FROM migrations WHERE version = ?1", params![m.version], |r| r.get(0)).optional()?;
        match recorded {
            Some(r) if r == digest => {}
            Some(r) => return Err(MigrationError::HistoryRewritten { version: m.version, recorded: r, now: digest }),
            None => {
                let tx = conn.unchecked_transaction()?;
                tx.execute_batch(&m.sql)?;
                tx.execute(
                    "INSERT INTO migrations (version, applied_at, sql_sha3) VALUES (?1, ?2, ?3)",
                    params![m.version, now_rfc3339(), digest],
                )?;
                tx.commit()?;
            }
        }
        current = m.version;
    }
    Ok(current)
}

/// The highest applied version recorded in `conn` (0 if none).
pub fn current_version(conn: &Connection) -> Result<u32, MigrationError> {
    let exists: Option<String> = conn
        .query_row("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'migrations'", [], |r| r.get(0))
        .optional()?;
    if exists.is_none() {
        return Ok(0);
    }
    let v: Option<u32> = conn.query_row("SELECT MAX(version) FROM migrations", [], |r| r.get(0))?;
    Ok(v.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_once_and_is_idempotent() {
        let conn = Connection::open_in_memory().expect("db");
        let ms = [Migration::new(1, "CREATE TABLE t (a INTEGER);"), Migration::new(2, "ALTER TABLE t ADD COLUMN b TEXT;")];
        assert_eq!(apply(&conn, &ms).expect("apply"), 2);
        assert_eq!(current_version(&conn).expect("v"), 2);
        assert_eq!(apply(&conn, &ms).expect("apply again"), 2);
        conn.execute("INSERT INTO t (a, b) VALUES (1, 'x')", []).expect("insert");
        let ms3 = [ms[0].clone(), ms[1].clone(), Migration::new(3, "CREATE INDEX i ON t (a);")];
        assert_eq!(apply(&conn, &ms3).expect("apply 3"), 3);
    }

    #[test]
    fn rejects_drop_column_drop_table_alter_drop_rename_delete() {
        for sql in [
            "ALTER TABLE t DROP COLUMN a;",
            "DROP TABLE t;",
            "ALTER TABLE t DROP a;",
            "alter table t drop column a",
            "ALTER TABLE t RENAME COLUMN a TO b;",
            "DELETE FROM t;",
            "DROP INDEX i;",
        ] {
            let err = check_additive(7, sql).expect_err(sql);
            assert!(matches!(err, MigrationError::NotAdditive { version: 7, .. }), "{sql}: {err}");
        }
        let conn = Connection::open_in_memory().expect("db");
        let err = apply(&conn, &[Migration::new(1, "CREATE TABLE t (a);"), Migration::new(2, "DROP TABLE t;")]).expect_err("rejected");
        assert!(matches!(err, MigrationError::NotAdditive { version: 2, keyword: "DROP" }));
        // Nothing was applied: the refusal happens before any statement runs.
        assert_eq!(current_version(&conn).expect("v"), 0);
    }

    #[test]
    fn additive_statements_and_comments_pass() {
        check_additive(1, "-- never drop a column\nCREATE TABLE t (dropped_at TEXT, deleted INTEGER);\nCREATE INDEX i ON t (dropped_at);").expect("ok");
        check_additive(1, "ALTER TABLE t ADD COLUMN c TEXT DEFAULT '';").expect("ok");
    }

    #[test]
    fn bad_sequence_and_history_rewrite_are_refused() {
        let conn = Connection::open_in_memory().expect("db");
        assert!(matches!(apply(&conn, &[Migration::new(0, "SELECT 1;")]), Err(MigrationError::BadSequence { previous: 0, found: 0 })));
        assert!(matches!(
            apply(&conn, &[Migration::new(2, "SELECT 1;"), Migration::new(2, "SELECT 1;")]),
            Err(MigrationError::BadSequence { previous: 2, found: 2 })
        ));
        apply(&conn, &[Migration::new(1, "CREATE TABLE t (a);")]).expect("apply");
        assert!(matches!(
            apply(&conn, &[Migration::new(1, "CREATE TABLE t (a, b);")]),
            Err(MigrationError::HistoryRewritten { version: 1, .. })
        ));
    }

    #[test]
    fn parses_sql_file_markers() {
        let text = "-- header\n-- migration: 1\nCREATE TABLE a (x);\n\n-- migration: 2\nCREATE TABLE b (y);\n";
        let ms = parse_sql_file(text).expect("parse");
        assert_eq!(ms.len(), 2);
        assert_eq!(ms[0].version, 1);
        assert_eq!(ms[0].sql.trim(), "CREATE TABLE a (x);");
        assert_eq!(ms[1].version, 2);
        assert!(matches!(parse_sql_file("-- migration: one\n"), Err(MigrationError::BadMarker { line: 1, .. })));
        assert!(parse_sql_file("no markers").expect("parse").is_empty());
    }
}
