//! The Tier 0 OreCart C01 (TOPOLOGY I1 `data-schema`;
//! `contracts/I1/schema/orecart_tier0.sql` + `.schema.json`).
//!
//! R4: never TLS interception. R21: Tier 0 collects connection metadata only
//! — host, port, bytes, timing, protocol, class — never a path, query, header,
//! body or SNI; the [`ConnectionMetadata`] struct has exactly those fields and
//! [`OreCart::insert`] validates every row against the closed JSON schema.
//! R41 / R48: the caller writes a row only while the class's `capture` switch
//! is on. R2: the rows are the customer's own data ([`OreCart::rows`]) and
//! [`OreCart::purge`] deletes them all on request (R5).
//! Migrations are additive-only ([`crate::migrations`]).

use crate::migrations::{self, Migration, MigrationError};
use crate::schemas::{self, SchemaError};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The embedded I1 migration file.
pub const ORECART_TIER0_SQL: &str = include_str!("../../../contracts/I1/schema/orecart_tier0.sql");

/// Schema version written into every row and the manifest.
pub const SCHEMA_VERSION: u32 = 1;
/// The Phase 1 miner type.
pub const MINER_TYPE: &str = "tier0-connection-metadata";
/// The Phase 1 miner's only product.
pub const PRODUCT_CONNECTION_METADATA: &str = "connection-metadata";

/// Typed errors of the OreCart.
#[derive(Debug, thiserror::Error)]
pub enum OreCartError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Migration failed or was refused.
    #[error(transparent)]
    Migration(#[from] MigrationError),
    /// A row does not satisfy `orecart_tier0.schema.json`.
    #[error(transparent)]
    Schema(#[from] SchemaError),
    /// Serialisation failure.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// A stored value is not one of the enum's variants.
    #[error("unknown protocol {0:?} in store")]
    UnknownProtocol(String),
}

/// How the proxy handled the connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// `CONNECT host:port` spliced byte-for-byte.
    Connect,
    /// Absolute-form plain HTTP forwarded.
    Http,
}

impl Protocol {
    /// Wire/store name.
    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::Connect => "connect",
            Protocol::Http => "http",
        }
    }

    fn parse(s: &str) -> Result<Self, OreCartError> {
        match s {
            "connect" => Ok(Protocol::Connect),
            "http" => Ok(Protocol::Http),
            other => Err(OreCartError::UnknownProtocol(other.to_string())),
        }
    }
}

/// One connection_metadata row — exactly the fields of the brief, nothing
/// else (R21).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectionMetadata {
    /// RFC 3339 UTC.
    pub ts_start: String,
    /// RFC 3339 UTC.
    pub ts_end: String,
    /// Destination host as the client named it (lowercase).
    pub dst_host: String,
    /// Destination port.
    pub dst_port: u16,
    /// Bytes client → destination.
    pub bytes_up: u64,
    /// Bytes destination → client.
    pub bytes_down: u64,
    /// CONNECT tunnel or forwarded HTTP.
    pub protocol: Protocol,
    /// The connection class (switchboard key).
    pub class: String,
    /// Always [`SCHEMA_VERSION`].
    pub schema_version: u32,
}

/// One line of `GET /v1/orecart/summary`: counts per class, never a host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassSummary {
    /// The class.
    pub class: String,
    /// Number of rows.
    pub connections: u64,
    /// Sum of bytes_up.
    pub bytes_up: u64,
    /// Sum of bytes_down.
    pub bytes_down: u64,
    /// Earliest ts_start.
    pub first_seen: String,
    /// Latest ts_end.
    pub last_seen: String,
}

/// The miner manifest (`contracts/I1/schema/miner_manifest.schema.json`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinerManifest {
    /// Always [`MINER_TYPE`].
    pub miner_type: String,
    /// The md-core crate version.
    pub miner_version: String,
    /// Always [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// Always `["connection-metadata"]`.
    pub products: Vec<String>,
}

impl MinerManifest {
    /// The Phase 1 manifest.
    pub fn tier0() -> Self {
        Self {
            miner_type: MINER_TYPE.to_string(),
            miner_version: crate::VERSION.to_string(),
            schema_version: SCHEMA_VERSION,
            products: vec![PRODUCT_CONNECTION_METADATA.to_string()],
        }
    }
}

/// The migrations embedded from `contracts/I1/schema/orecart_tier0.sql`.
pub fn embedded_migrations() -> Result<Vec<Migration>, MigrationError> {
    migrations::parse_sql_file(ORECART_TIER0_SQL)
}

/// The Tier 0 OreCart store.
pub struct OreCart {
    conn: Connection,
}

impl std::fmt::Debug for OreCart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OreCart").finish_non_exhaustive()
    }
}

impl OreCart {
    /// Open (creating and migrating) the OreCart at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, OreCartError> {
        Self::open_with_pragmas(path, "")
    }

    /// Open the OreCart at `path` and run `pragmas` (for example
    /// `PRAGMA synchronous = OFF;` for test fixtures on hosts where fsync is
    /// slow) after the store's own `journal_mode = WAL; synchronous = NORMAL`
    /// setup. Added by md-localdefender (see its report).
    pub fn open_with_pragmas(path: impl AsRef<Path>, pragmas: &str) -> Result<Self, OreCartError> {
        Self::init(Connection::open(path)?, pragmas)
    }

    /// An in-memory OreCart (tests, simulators).
    pub fn open_in_memory() -> Result<Self, OreCartError> {
        Self::init(Connection::open_in_memory()?, "")
    }

    fn init(conn: Connection, pragmas: &str) -> Result<Self, OreCartError> {
        // synchronous = OFF only while switching the journal mode (see audit.rs).
        conn.execute_batch(
            "PRAGMA synchronous = OFF; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )?;
        if !pragmas.trim().is_empty() {
            conn.execute_batch(pragmas)?;
        }
        migrations::apply(&conn, &embedded_migrations()?)?;
        let manifest = MinerManifest::tier0();
        conn.execute(
            "INSERT OR REPLACE INTO miner_manifest (miner_type, miner_version, schema_version, products_json) VALUES (?1, ?2, ?3, ?4)",
            params![manifest.miner_type, manifest.miner_version, manifest.schema_version, serde_json::to_string(&manifest.products)?],
        )?;
        Ok(Self { conn })
    }

    /// The applied schema version.
    pub fn schema_version(&self) -> Result<u32, OreCartError> {
        Ok(migrations::current_version(&self.conn)?)
    }

    /// Insert one row after validating it against the closed schema (R21);
    /// returns its rowid.
    pub fn insert(&self, row: &ConnectionMetadata) -> Result<i64, OreCartError> {
        schemas::validate_orecart_row(&serde_json::to_value(row)?)?;
        self.conn.execute(
            "INSERT INTO connection_metadata (ts_start, ts_end, dst_host, dst_port, bytes_up, bytes_down, protocol, class, schema_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                row.ts_start,
                row.ts_end,
                row.dst_host,
                row.dst_port,
                row.bytes_up,
                row.bytes_down,
                row.protocol.as_str(),
                row.class,
                row.schema_version
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Number of rows.
    pub fn count(&self) -> Result<u64, OreCartError> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM connection_metadata", [], |r| r.get(0))?)
    }

    /// Counts and byte totals per class, alphabetically.
    pub fn summary_by_class(&self) -> Result<Vec<ClassSummary>, OreCartError> {
        let mut stmt = self.conn.prepare(
            "SELECT class, COUNT(*), COALESCE(SUM(bytes_up), 0), COALESCE(SUM(bytes_down), 0), MIN(ts_start), MAX(ts_end)
             FROM connection_metadata GROUP BY class ORDER BY class",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ClassSummary {
                class: r.get(0)?,
                connections: r.get(1)?,
                bytes_up: r.get(2)?,
                bytes_down: r.get(3)?,
                first_seen: r.get(4)?,
                last_seen: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// The customer's own rows (R2), newest first, optionally for one class.
    pub fn rows(&self, class: Option<&str>, limit: usize) -> Result<Vec<ConnectionMetadata>, OreCartError> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let map = |r: &rusqlite::Row<'_>| -> rusqlite::Result<(ConnectionMetadata, String)> {
            let protocol: String = r.get(6)?;
            Ok((
                ConnectionMetadata {
                    ts_start: r.get(0)?,
                    ts_end: r.get(1)?,
                    dst_host: r.get(2)?,
                    dst_port: r.get(3)?,
                    bytes_up: r.get(4)?,
                    bytes_down: r.get(5)?,
                    protocol: Protocol::Connect,
                    class: r.get(7)?,
                    schema_version: r.get(8)?,
                },
                protocol,
            ))
        };
        const COLS: &str = "ts_start, ts_end, dst_host, dst_port, bytes_up, bytes_down, protocol, class, schema_version";
        let raw: Vec<(ConnectionMetadata, String)> = match class {
            Some(c) => {
                let mut stmt = self.conn.prepare(&format!(
                    "SELECT {COLS} FROM connection_metadata WHERE class = ?1 ORDER BY id DESC LIMIT ?2"
                ))?;
                let rows = stmt.query_map(params![c, limit], map)?;
                rows.collect::<Result<Vec<_>, _>>()?
            }
            None => {
                let mut stmt =
                    self.conn.prepare(&format!("SELECT {COLS} FROM connection_metadata ORDER BY id DESC LIMIT ?1"))?;
                let rows = stmt.query_map(params![limit], map)?;
                rows.collect::<Result<Vec<_>, _>>()?
            }
        };
        raw.into_iter()
            .map(|(mut row, protocol)| {
                row.protocol = Protocol::parse(&protocol)?;
                Ok(row)
            })
            .collect()
    }

    /// Delete every row (R5 purge, R2 the customer's choice); returns the
    /// number deleted.
    pub fn purge(&self) -> Result<u64, OreCartError> {
        let n = self.conn.execute("DELETE FROM connection_metadata", [])?;
        Ok(n as u64)
    }

    /// The miner manifest as stored.
    pub fn miner_manifest(&self) -> Result<MinerManifest, OreCartError> {
        let (miner_type, miner_version, schema_version, products_json): (String, String, u32, String) = self.conn.query_row(
            "SELECT miner_type, miner_version, schema_version, products_json FROM miner_manifest WHERE miner_type = ?1",
            params![MINER_TYPE],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        Ok(MinerManifest { miner_type, miner_version, schema_version, products: serde_json::from_str(&products_json)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrations::check_additive;

    fn row(host: &str, class: &str, up: u64, down: u64) -> ConnectionMetadata {
        ConnectionMetadata {
            ts_start: "2026-11-12T03:04:05.000Z".into(),
            ts_end: "2026-11-12T03:04:06.000Z".into(),
            dst_host: host.into(),
            dst_port: 443,
            bytes_up: up,
            bytes_down: down,
            protocol: Protocol::Connect,
            class: class.into(),
            schema_version: SCHEMA_VERSION,
        }
    }

    #[test]
    fn embedded_migrations_are_additive_only_and_numbered_from_one() {
        let ms = embedded_migrations().expect("parse");
        assert!(!ms.is_empty());
        assert_eq!(ms[0].version, 1);
        for m in &ms {
            check_additive(m.version, &m.sql).unwrap_or_else(|e| panic!("{e}"));
            let upper = m.sql.to_ascii_uppercase();
            assert!(!upper.contains("DROP COLUMN"));
            assert!(!upper.contains("DROP TABLE"));
            assert!(!(upper.contains("ALTER TABLE") && upper.contains(" DROP")));
        }
    }

    #[test]
    fn open_migrates_and_writes_manifest() {
        let cart = OreCart::open_in_memory().expect("open");
        assert_eq!(cart.schema_version().expect("v"), SCHEMA_VERSION);
        let m = cart.miner_manifest().expect("manifest");
        assert_eq!(m, MinerManifest::tier0());
        assert_eq!(m.miner_type, "tier0-connection-metadata");
        assert_eq!(m.products, vec!["connection-metadata"]);
        schemas::validate_miner_manifest(&serde_json::to_value(&m).expect("ser")).expect("schema");
    }

    #[test]
    fn insert_summary_rows_and_purge() {
        let cart = OreCart::open_in_memory().expect("open");
        cart.insert(&row("a.example.com", "example.com", 10, 100)).expect("insert");
        cart.insert(&row("b.example.com", "example.com", 5, 50)).expect("insert");
        cart.insert(&row("ad.doubleclick.net", "doubleclick.net", 1, 2)).expect("insert");
        assert_eq!(cart.count().expect("count"), 3);
        let s = cart.summary_by_class().expect("summary");
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].class, "doubleclick.net");
        assert_eq!(s[1], ClassSummary {
            class: "example.com".into(),
            connections: 2,
            bytes_up: 15,
            bytes_down: 150,
            first_seen: "2026-11-12T03:04:05.000Z".into(),
            last_seen: "2026-11-12T03:04:06.000Z".into(),
        });
        let rows = cart.rows(Some("example.com"), 10).expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].dst_host, "b.example.com", "newest first");
        assert_eq!(cart.rows(None, 1).expect("rows").len(), 1);
        assert_eq!(cart.rows(None, 10).expect("rows").len(), 3);
        assert_eq!(cart.purge().expect("purge"), 3);
        assert_eq!(cart.count().expect("count"), 0);
        assert!(cart.summary_by_class().expect("summary").is_empty());
        assert_eq!(cart.miner_manifest().expect("manifest").schema_version, 1, "purge keeps the manifest");
    }

    #[test]
    fn insert_refuses_rows_outside_the_contract() {
        let cart = OreCart::open_in_memory().expect("open");
        let mut r = row("x.com", "x.com", 1, 1);
        r.schema_version = 2;
        assert!(matches!(cart.insert(&r), Err(OreCartError::Schema(_))));
        let mut r = row("x.com", "x.com", 1, 1);
        r.ts_start = "yesterday".into();
        assert!(matches!(cart.insert(&r), Err(OreCartError::Schema(_))));
        let mut r = row("x.com", "x.com", 1, 1);
        r.dst_host = String::new();
        assert!(matches!(cart.insert(&r), Err(OreCartError::Schema(_))));
        assert_eq!(cart.count().expect("count"), 0);
    }

    #[test]
    fn row_struct_has_exactly_the_contract_fields() {
        let v = serde_json::to_value(row("x.com", "x.com", 1, 1)).expect("ser");
        let keys: Vec<&String> = v.as_object().expect("obj").keys().collect();
        assert_eq!(keys, ["bytes_down", "bytes_up", "class", "dst_host", "dst_port", "protocol", "schema_version", "ts_end", "ts_start"]);
        assert!(serde_json::from_str::<ConnectionMetadata>(r#"{"path": "/x"}"#).is_err());
    }

    #[test]
    fn file_backed_open_persists() {
        let dir = crate::test_support::TestDir::new("orecart");
        let path = dir.join("orecart.db");
        {
            let cart = OreCart::open(&path).expect("open");
            cart.insert(&row("x.com", "x.com", 1, 1)).expect("insert");
        }
        let cart = OreCart::open(&path).expect("reopen");
        assert_eq!(cart.count().expect("count"), 1);
        drop(cart);
    }
}
