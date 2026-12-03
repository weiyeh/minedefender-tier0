//! The hosting store: rusqlite `$MD_DATA_DIR/hosting.db` with additive-only
//! migrations run by `md_core::migrations` (BRIEF2 §4, Store).
//!
//! One table, `customers` — **the only account→container mapping** (R24,
//! R116 "the hosting controller holds the only account→container mapping
//! and never reads a container's identity or data"). It holds the portal's
//! `customer_ref`, the container and volume names, the runtime handle, the
//! published proxy port, the proxy credentials (A-14) and the container's
//! management token (R85). It holds **no** pseudonym, mailbox id, setup
//! code, migration key or bundle: `setup_code_used` is a flag, and the
//! export passes through the controller without touching the store.
//!
//! Status words: `provisioning | running | healthy | purging | purged | error`.
//! A purged row keeps its port number for history but releases it for
//! allocation; its password and token are blanked (R5: after the audited
//! purge nothing of the customer's hosted copy remains here).

use crate::runtime::RuntimeHandle;
use md_core::migrations::{self, Migration, MigrationError};
use md_core::time::now_rfc3339;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Migration 1: the `customers` table of the brief. Additive-only
/// (`md_core::migrations::apply` enforces it).
pub const MIGRATION_1: &str = "
CREATE TABLE IF NOT EXISTS customers (
    id              TEXT    PRIMARY KEY,
    customer_ref    TEXT    NOT NULL UNIQUE,
    status          TEXT    NOT NULL,
    container_name  TEXT    NOT NULL,
    volume_name     TEXT    NOT NULL,
    handle          TEXT,
    proxy_port      INTEGER NOT NULL,
    proxy_username  TEXT    NOT NULL,
    proxy_password  TEXT    NOT NULL,
    mgmt_token      TEXT    NOT NULL,
    setup_code_used INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT    NOT NULL,
    purged_at       TEXT
);
CREATE INDEX IF NOT EXISTS customers_status_port ON customers (status, proxy_port);
";

/// Migration 2: the customer's site container (`contracts/site/README.md`).
/// Every column is nullable: rows created before the site existed, or whose
/// site was never created, have `NULL` in all five.
pub const MIGRATION_2: &str = "
ALTER TABLE customers ADD COLUMN site_container_name TEXT;
ALTER TABLE customers ADD COLUMN site_volume_name TEXT;
ALTER TABLE customers ADD COLUMN site_token TEXT;
ALTER TABLE customers ADD COLUMN site_status TEXT;
ALTER TABLE customers ADD COLUMN site_handle TEXT;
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
    /// Every port of `MD_PROXY_PORT_RANGE` is taken by a live customer.
    #[error("no free proxy port in the configured range")]
    NoFreePort,
    /// A row with this `customer_ref` already exists.
    #[error("customer_ref already exists")]
    Conflict,
    /// The number of non-purged customers has reached the configured maximum.
    #[error("customer capacity reached")]
    AtCapacity,
    /// A stored status word is not one of the six.
    #[error("unknown status word in store: {0}")]
    BadStatus(String),
}

/// The lifecycle of a hosted customer (BRIEF2 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CustomerStatus {
    /// Row written, container being created or not yet running.
    Provisioning,
    /// The container runs; health not confirmed.
    Running,
    /// The container runs and its healthcheck passes.
    Healthy,
    /// A purge is in progress (box purge called, removal pending).
    Purging,
    /// Purged: the box's `hosting.purge` was audited, container and volume removed (R5).
    Purged,
    /// The runtime failed to create the container, or reports it stopped or missing.
    Error,
}

impl CustomerStatus {
    /// The wire and store spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Provisioning => "provisioning",
            Self::Running => "running",
            Self::Healthy => "healthy",
            Self::Purging => "purging",
            Self::Purged => "purged",
            Self::Error => "error",
        }
    }

    /// Parse the store spelling.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "provisioning" => Self::Provisioning,
            "running" => Self::Running,
            "healthy" => Self::Healthy,
            "purging" => Self::Purging,
            "purged" => Self::Purged,
            "error" => Self::Error,
            _ => return None,
        })
    }
}

/// A row of `customers`. Its `Debug` redacts the password and the token
/// (hard rule 4), so a row can be logged without leaking them.
#[derive(Clone, PartialEq, Eq)]
pub struct CustomerRow {
    /// UUID v4, the hosting controller's id of the customer.
    pub id: String,
    /// The portal's reference (its user id); unique.
    pub customer_ref: String,
    /// Lifecycle status.
    pub status: CustomerStatus,
    /// `md-customer-<id>`.
    pub container_name: String,
    /// `md-customer-<id>-data`.
    pub volume_name: String,
    /// The runtime's handle once the container was created.
    pub handle: Option<RuntimeHandle>,
    /// The published host port of the customer's proxy.
    pub proxy_port: u16,
    /// Proxy username (`md-<8 hex>`).
    pub proxy_username: String,
    /// Proxy password (blank once purged). Returned only to the owner
    /// (hard rule 4).
    pub proxy_password: String,
    /// The container's management token (blank once purged). Never
    /// returned to anyone.
    pub mgmt_token: String,
    /// Whether a one-time setup code was allocated and handed to the container.
    pub setup_code_used: bool,
    /// RFC 3339.
    pub created_at: String,
    /// RFC 3339, set when purged.
    pub purged_at: Option<String>,
    /// `md-customer-<id>-site`; `None` for a row without a site.
    pub site_container_name: Option<String>,
    /// `md-customer-<id>-site-data`; `None` for a row without a site.
    pub site_volume_name: Option<String>,
    /// The site's `X-MD-Site-Token` (blank once purged). Never returned to anyone.
    pub site_token: Option<String>,
    /// `starting | healthy | unhealthy`; `None` for a row without a site.
    pub site_status: Option<String>,
    /// The runtime's handle of the site container.
    pub site_handle: Option<RuntimeHandle>,
}

impl std::fmt::Debug for CustomerRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomerRow")
            .field("id", &self.id)
            .field("customer_ref", &self.customer_ref)
            .field("status", &self.status)
            .field("container_name", &self.container_name)
            .field("volume_name", &self.volume_name)
            .field("handle", &self.handle)
            .field("proxy_port", &self.proxy_port)
            .field("proxy_username", &self.proxy_username)
            .field("proxy_password", &"<redacted>")
            .field("mgmt_token", &"<redacted>")
            .field("setup_code_used", &self.setup_code_used)
            .field("created_at", &self.created_at)
            .field("purged_at", &self.purged_at)
            .field("site_container_name", &self.site_container_name)
            .field("site_volume_name", &self.site_volume_name)
            .field("site_token", &self.site_token.as_ref().map(|_| "<redacted>"))
            .field("site_status", &self.site_status)
            .field("site_handle", &self.site_handle)
            .finish()
    }
}

impl CustomerRow {
    fn from_row(r: &Row<'_>) -> Result<Self, StoreError> {
        let status: String = r.get("status")?;
        let handle: Option<String> = r.get("handle")?;
        let port: i64 = r.get("proxy_port")?;
        let used: i64 = r.get("setup_code_used")?;
        let site_handle: Option<String> = r.get("site_handle")?;
        Ok(Self {
            id: r.get("id")?,
            customer_ref: r.get("customer_ref")?,
            status: CustomerStatus::parse(&status).ok_or(StoreError::BadStatus(status))?,
            container_name: r.get("container_name")?,
            volume_name: r.get("volume_name")?,
            handle: handle.map(|h| serde_json::from_str(&h)).transpose()?,
            proxy_port: u16::try_from(port).unwrap_or(0),
            proxy_username: r.get("proxy_username")?,
            proxy_password: r.get("proxy_password")?,
            mgmt_token: r.get("mgmt_token")?,
            setup_code_used: used != 0,
            created_at: r.get("created_at")?,
            purged_at: r.get("purged_at")?,
            site_container_name: r.get("site_container_name")?,
            site_volume_name: r.get("site_volume_name")?,
            site_token: r.get("site_token")?,
            site_status: r.get("site_status")?,
            site_handle: site_handle.map(|h| serde_json::from_str(&h)).transpose()?,
        })
    }
}

/// What provisioning writes before the container exists.
#[derive(Clone, Debug)]
pub struct NewCustomer {
    /// UUID v4.
    pub id: String,
    /// The portal's reference.
    pub customer_ref: String,
    /// `md-customer-<id>`.
    pub container_name: String,
    /// `md-customer-<id>-data`.
    pub volume_name: String,
    /// Proxy username.
    pub proxy_username: String,
    /// Proxy password.
    pub proxy_password: String,
    /// Management token.
    pub mgmt_token: String,
}

const SELECT: &str = "SELECT id, customer_ref, status, container_name, volume_name, handle, proxy_port,
    proxy_username, proxy_password, mgmt_token, setup_code_used, created_at, purged_at,
    site_container_name, site_volume_name, site_token, site_status, site_handle FROM customers";

/// `hosting.db` behind one connection (cheap to clone).
#[derive(Clone)]
pub struct Store {
    conn: Arc<Mutex<Connection>>,
    /// Test hook: the name of the next write that fails (`set_handle`, `set_site`).
    #[cfg(test)]
    pub(crate) fail_next: Arc<Mutex<Option<&'static str>>>,
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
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
            #[cfg(test)]
            fail_next: Arc::new(Mutex::new(None)),
        })
    }

    fn with<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let guard = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        f(&guard)
    }

    /// The customer with hosting id `id`.
    pub fn customer(&self, id: &str) -> Result<Option<CustomerRow>, StoreError> {
        self.with(|c| {
            c.query_row(&format!("{SELECT} WHERE id = ?1"), params![id], |r| {
                Ok(CustomerRow::from_row(r))
            })
            .optional()?
            .transpose()
        })
    }

    /// The customer with the portal's `customer_ref`.
    pub fn customer_by_ref(&self, customer_ref: &str) -> Result<Option<CustomerRow>, StoreError> {
        self.with(|c| {
            c.query_row(
                &format!("{SELECT} WHERE customer_ref = ?1"),
                params![customer_ref],
                |r| Ok(CustomerRow::from_row(r)),
            )
            .optional()?
            .transpose()
        })
    }

    /// Every customer, oldest first.
    pub fn customers(&self) -> Result<Vec<CustomerRow>, StoreError> {
        self.with(|c| {
            let mut st = c.prepare(&format!("{SELECT} ORDER BY created_at, id"))?;
            let rows = st.query_map([], |r| Ok(CustomerRow::from_row(r)))?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r??);
            }
            Ok(out)
        })
    }

    /// Ports held by customers that are not purged, ascending.
    pub fn used_ports(&self) -> Result<Vec<u16>, StoreError> {
        self.with(Self::used_ports_on)
    }

    fn used_ports_on(c: &Connection) -> Result<Vec<u16>, StoreError> {
        let mut st = c.prepare(
            "SELECT proxy_port FROM customers WHERE status != 'purged' ORDER BY proxy_port",
        )?;
        let rows = st.query_map([], |r| r.get::<_, i64>(0))?;
        let mut out = Vec::new();
        for r in rows {
            if let Ok(p) = u16::try_from(r?) {
                out.push(p);
            }
        }
        Ok(out)
    }

    /// The lowest port of `range` (inclusive) not held by a live customer.
    pub fn lowest_free_port(used: &[u16], range: (u16, u16)) -> Option<u16> {
        (range.0..=range.1).find(|p| !used.contains(p))
    }

    /// Insert a `provisioning` row, picking the lowest free port of `range`
    /// under the store lock (so two provisions cannot pick the same port).
    /// `Conflict` when the `customer_ref` exists; `NoFreePort` when the
    /// range is exhausted.
    pub fn insert_provisioning(
        &self,
        new: &NewCustomer,
        range: (u16, u16),
    ) -> Result<CustomerRow, StoreError> {
        self.insert_provisioning_capped(new, range, None)
    }

    /// Number of customers that are not purged.
    pub fn live_count(&self) -> Result<u32, StoreError> {
        self.with(|c| {
            let n: i64 =
                c.query_row("SELECT COUNT(*) FROM customers WHERE status != 'purged'", [], |r| {
                    r.get(0)
                })?;
            Ok(u32::try_from(n).unwrap_or(u32::MAX))
        })
    }

    /// [`insert_provisioning`](Self::insert_provisioning) that also refuses
    /// (`AtCapacity`) when `max` non-purged customers already exist, decided
    /// under the same lock and transaction as the insert.
    pub fn insert_provisioning_capped(
        &self,
        new: &NewCustomer,
        range: (u16, u16),
        max: Option<u32>,
    ) -> Result<CustomerRow, StoreError> {
        self.with(|c| {
            let tx = c.unchecked_transaction()?;
            let exists: Option<String> = tx
                .query_row(
                    "SELECT id FROM customers WHERE customer_ref = ?1",
                    params![new.customer_ref],
                    |r| r.get(0),
                )
                .optional()?;
            if exists.is_some() {
                return Err(StoreError::Conflict);
            }
            if let Some(max) = max {
                let n: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM customers WHERE status != 'purged'",
                    [],
                    |r| r.get(0),
                )?;
                if n >= i64::from(max) {
                    return Err(StoreError::AtCapacity);
                }
            }
            let used = Self::used_ports_on(&tx)?;
            let port = Self::lowest_free_port(&used, range).ok_or(StoreError::NoFreePort)?;
            let created_at = now_rfc3339();
            tx.execute(
                "INSERT INTO customers (id, customer_ref, status, container_name, volume_name, handle,
                    proxy_port, proxy_username, proxy_password, mgmt_token, setup_code_used, created_at, purged_at)
                 VALUES (?1, ?2, 'provisioning', ?3, ?4, NULL, ?5, ?6, ?7, ?8, 1, ?9, NULL)",
                params![
                    new.id,
                    new.customer_ref,
                    new.container_name,
                    new.volume_name,
                    i64::from(port),
                    new.proxy_username,
                    new.proxy_password,
                    new.mgmt_token,
                    created_at,
                ],
            )?;
            tx.commit()?;
            Ok(CustomerRow {
                id: new.id.clone(),
                customer_ref: new.customer_ref.clone(),
                status: CustomerStatus::Provisioning,
                container_name: new.container_name.clone(),
                volume_name: new.volume_name.clone(),
                handle: None,
                proxy_port: port,
                proxy_username: new.proxy_username.clone(),
                proxy_password: new.proxy_password.clone(),
                mgmt_token: new.mgmt_token.clone(),
                setup_code_used: true,
                created_at,
                purged_at: None,
                site_container_name: None,
                site_volume_name: None,
                site_token: None,
                site_status: None,
                site_handle: None,
            })
        })
    }

    /// Record the runtime handle and the status after `create_and_start`.
    pub fn set_handle(
        &self,
        id: &str,
        handle: &RuntimeHandle,
        status: CustomerStatus,
    ) -> Result<(), StoreError> {
        self.injected("set_handle")?;
        let json = serde_json::to_string(handle)?;
        self.with(|c| {
            c.execute(
                "UPDATE customers SET handle = ?2, status = ?3 WHERE id = ?1",
                params![id, json, status.as_str()],
            )?;
            Ok(())
        })
    }

    /// Record the site container of a customer (all five columns at once).
    pub fn set_site(
        &self,
        id: &str,
        container_name: &str,
        volume_name: &str,
        token: &str,
        status: &str,
        handle: &RuntimeHandle,
    ) -> Result<(), StoreError> {
        self.injected("set_site")?;
        let json = serde_json::to_string(handle)?;
        self.with(|c| {
            c.execute(
                "UPDATE customers SET site_container_name = ?2, site_volume_name = ?3,
                    site_token = ?4, site_status = ?5, site_handle = ?6 WHERE id = ?1",
                params![id, container_name, volume_name, token, status, json],
            )?;
            Ok(())
        })
    }

    /// Set the site status word (`starting | healthy | unhealthy`).
    pub fn set_site_status(&self, id: &str, status: &str) -> Result<(), StoreError> {
        self.with(|c| {
            c.execute(
                "UPDATE customers SET site_status = ?2 WHERE id = ?1",
                params![id, status],
            )?;
            Ok(())
        })
    }

    /// Remove the row of a provision that failed (its resources were
    /// removed first): releases its port and its `customer_ref`.
    pub fn delete_failed(&self, id: &str) -> Result<(), StoreError> {
        self.with(|c| {
            c.execute(
                "DELETE FROM customers WHERE id = ?1",
                params![id],
            )?;
            Ok(())
        })
    }

    #[cfg(test)]
    fn injected(&self, op: &'static str) -> Result<(), StoreError> {
        let mut g = self.fail_next.lock().unwrap_or_else(|e| e.into_inner());
        if *g == Some(op) {
            *g = None;
            return Err(StoreError::Sqlite(rusqlite::Error::InvalidQuery));
        }
        Ok(())
    }

    #[cfg(not(test))]
    fn injected(&self, _op: &'static str) -> Result<(), StoreError> {
        Ok(())
    }

    /// Set the status.
    pub fn set_status(&self, id: &str, status: CustomerStatus) -> Result<(), StoreError> {
        self.with(|c| {
            c.execute(
                "UPDATE customers SET status = ?2 WHERE id = ?1",
                params![id, status.as_str()],
            )?;
            Ok(())
        })
    }

    /// Mark purged: status, `purged_at`, and the password and token blanked.
    /// The port is released by the `status != 'purged'` rule of
    /// [`used_ports`](Self::used_ports).
    pub fn mark_purged(&self, id: &str) -> Result<String, StoreError> {
        let purged_at = now_rfc3339();
        self.with(|c| {
            c.execute(
                "UPDATE customers SET status = 'purged', purged_at = ?2, proxy_password = '', mgmt_token = '',
                    site_token = CASE WHEN site_token IS NULL THEN NULL ELSE '' END
                 WHERE id = ?1",
                params![id, purged_at],
            )?;
            Ok(purged_at.clone())
        })
    }
}
