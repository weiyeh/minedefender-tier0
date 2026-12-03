//! The portal's own database, `$MD_DATA_DIR/portal.db` (R116: "a logged-in customer UI
//! with its own database, separate from the data containers"), with additive-only
//! migrations through [`md_core::migrations`].
//!
//! What it holds: accounts, sessions, plans, subscriptions, payments, the
//! account→container mapping (host, port, proxy username, hosting customer id), the
//! onboarding step, invite codes and a small audit trail of portal actions.
//!
//! What it never holds (hard rule 4; R24 — the identified side of the hosting layer
//! must not learn the pseudonymous side): no proxy password, no management token, no
//! mailbox id, no pseudonym, no migration key, no bundle, no card data (there is none).
//! Session ids are stored only as their SHA3-256, so a copy of the database yields no
//! usable cookie (same rule as the mailbox's tokens, R67).

use md_core::migrations::{self, Migration, MigrationError};
use md_core::pq::sha3_256_hex;
use md_core::time::{now_rfc3339, parse_rfc3339, to_rfc3339};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;
use std::sync::{Arc, Mutex, MutexGuard};

/// Schema migration 1 (additive-only; the runner refuses DROP / RENAME / DELETE / TRUNCATE).
pub const MIGRATION_1: &str = "
CREATE TABLE IF NOT EXISTS users (
    id            TEXT PRIMARY KEY,
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('customer', 'admin')),
    created_at    TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
    id         TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id),
    csrf_token TEXT NOT NULL,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_by_user ON sessions(user_id);
CREATE TABLE IF NOT EXISTS plans (
    code        INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    tier        INTEGER NOT NULL,
    summary     TEXT NOT NULL,
    price_cents INTEGER NOT NULL,
    period      TEXT NOT NULL CHECK (period IN ('monthly', 'one_time')),
    placeholder INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS subscriptions (
    id                  TEXT PRIMARY KEY,
    user_id             TEXT NOT NULL REFERENCES users(id),
    plan_code           INTEGER NOT NULL REFERENCES plans(code),
    status              TEXT NOT NULL CHECK (status IN ('pending_payment', 'active', 'cancelled', 'migrated')),
    checkout_session_id TEXT UNIQUE,
    payment_ref         TEXT,
    activated_at        TEXT,
    cancelled_at        TEXT,
    created_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS subscriptions_by_user ON subscriptions(user_id);
CREATE TABLE IF NOT EXISTS payments (
    id              TEXT PRIMARY KEY,
    subscription_id TEXT NOT NULL REFERENCES subscriptions(id),
    session_id      TEXT NOT NULL UNIQUE,
    payment_ref     TEXT NOT NULL,
    amount_cents    INTEGER NOT NULL,
    currency        TEXT NOT NULL,
    source          TEXT NOT NULL CHECK (source IN ('webhook', 'return')),
    received_at     TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS containers (
    id                  TEXT PRIMARY KEY,
    user_id             TEXT NOT NULL REFERENCES users(id),
    subscription_id     TEXT NOT NULL REFERENCES subscriptions(id),
    hosting_customer_id TEXT NOT NULL,
    status              TEXT NOT NULL,
    proxy_host          TEXT NOT NULL,
    proxy_port          INTEGER NOT NULL,
    proxy_username      TEXT NOT NULL,
    created_at          TEXT NOT NULL,
    purged_at           TEXT
);
CREATE INDEX IF NOT EXISTS containers_by_user ON containers(user_id);
CREATE TABLE IF NOT EXISTS onboarding (
    user_id    TEXT PRIMARY KEY REFERENCES users(id),
    step       INTEGER NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS invites (
    code    TEXT PRIMARY KEY,
    used_by TEXT,
    used_at TEXT
);
CREATE TABLE IF NOT EXISTS portal_audit (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT,
    event   TEXT NOT NULL,
    detail  TEXT,
    at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS portal_audit_by_user ON portal_audit(user_id, id);
";

/// Content editors (portal migration 3). `users.role` is constrained to `customer | admin`
/// and migrations are additive only, so the editor capability is a row here, not a role.
pub const MIGRATION_3: &str = "
CREATE TABLE IF NOT EXISTS content_editors (
    user_id    TEXT PRIMARY KEY,
    granted_at TEXT NOT NULL,
    granted_by TEXT NOT NULL
);
";

/// LocalDefender orders (portal migration 4). The delivery fields are personal data of the
/// identified side and live in this database only. At most one order per subscription: the
/// unique index is what keeps the return page and the webhook from creating two.
pub const MIGRATION_4: &str = "
CREATE TABLE IF NOT EXISTS orders (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id         TEXT NOT NULL REFERENCES users(id),
    plan_code       INTEGER NOT NULL REFERENCES plans(code),
    subscription_id TEXT REFERENCES subscriptions(id),
    status          TEXT NOT NULL CHECK (status IN ('draft', 'placed', 'shipped', 'delivered', 'cancelled')),
    full_name       TEXT NOT NULL DEFAULT '',
    line1           TEXT NOT NULL DEFAULT '',
    line2           TEXT NOT NULL DEFAULT '',
    city            TEXT NOT NULL DEFAULT '',
    region          TEXT NOT NULL DEFAULT '',
    postal_code     TEXT NOT NULL DEFAULT '',
    country         TEXT NOT NULL DEFAULT '',
    phone           TEXT NOT NULL DEFAULT '',
    tracking_ref    TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL,
    placed_at       TEXT,
    shipped_at      TEXT,
    delivered_at    TEXT
);
CREATE INDEX IF NOT EXISTS orders_by_user ON orders(user_id, id);
CREATE UNIQUE INDEX IF NOT EXISTS orders_one_per_subscription ON orders(subscription_id) WHERE subscription_id IS NOT NULL;
";

/// Test payments (portal migration 5): the sessions of the built-in payment stub
/// (`MD_PAYMENTS_MODE=stub`). Holds no card data (there is none): the plan, the amount, the
/// owner's id and the two return URLs of the checkout request, and the state.
pub const MIGRATION_5: &str = "
CREATE TABLE IF NOT EXISTS stub_payments (
    id           TEXT PRIMARY KEY,
    user_ref     TEXT NOT NULL,
    plan_code    INTEGER NOT NULL,
    amount_cents INTEGER NOT NULL,
    currency     TEXT NOT NULL,
    status       TEXT NOT NULL CHECK (status IN ('open', 'paid', 'cancelled')),
    success_url  TEXT NOT NULL,
    cancel_url   TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    completed_at TEXT
);
";

/// The ordered migrations of this store.
pub fn migrations() -> Vec<Migration> {
    vec![
        Migration::new(1, MIGRATION_1),
        Migration::new(2, crate::content::MIGRATION_2),
        Migration::new(3, MIGRATION_3),
        Migration::new(4, MIGRATION_4),
        Migration::new(5, MIGRATION_5),
        Migration::new(6, crate::verify::MIGRATION_6),
    ]
}

/// Apply every pending migration; returns the schema version.
pub fn migrate(conn: &Connection) -> Result<u32, MigrationError> {
    migrations::apply(conn, &migrations())
}

/// Typed store errors (never carry a secret).
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// SQLite failed.
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Migration failed.
    #[error("migration: {0}")]
    Migration(#[from] MigrationError),
    /// The mutex around the connection was poisoned.
    #[error("store unavailable")]
    Poisoned,
    /// The email is already registered.
    #[error("email already registered")]
    DuplicateEmail,
}

/// The seeded plans (A-12: placeholders marked as such, Q118): code, name, tier, summary,
/// price_cents, period.
pub const SEED_PLANS: [(i64, &str, i64, &str, i64, &str); 3] = [
    (0, "Hosted", 0, "Tier 0. A MineDefender-hosted container of your own: connection metadata only, the switchboard, notices, lessons. Nothing is collected until you switch a class on. Cancel or migrate any time.", 900, "monthly"),
    (1, "LocalDefender", 1, "Tier 1. The box in your home. Everything the hosted container gathered migrates onto it; the hosted copy is purged with an audited event. One-time price; 0 per month after.", 24900, "one_time"),
    (2, "LocalDefender Plus", 1, "Upper hardware tier of the LocalDefender (more memory, GPU) with voice, push-to-talk first (R39). One-time price.", 39900, "one_time"),
];

/// An account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct User {
    pub id: String,
    pub email: String,
    /// argon2id PHC string; never rendered.
    #[serde(skip)]
    pub password_hash: String,
    /// `customer` | `admin`.
    pub role: String,
    pub created_at: String,
    /// Whether an administrator made this account a content editor (a row in
    /// `content_editors`); an admin can edit content without it.
    #[serde(skip)]
    pub content_editor: bool,
}

impl User {
    /// Whether the account has the admin role.
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    /// Whether the account may use the content editor: administrators and content editors.
    pub fn can_edit_content(&self) -> bool {
        self.is_admin() || self.content_editor
    }
}

/// A session row (the id column holds the SHA3-256 of the cookie value).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRow {
    pub id: String,
    pub user_id: String,
    pub csrf_token: String,
    pub created_at: String,
    pub expires_at: String,
}

/// A plan row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub code: i64,
    pub name: String,
    pub tier: i64,
    pub summary: String,
    pub price_cents: i64,
    /// `monthly` | `one_time`.
    pub period: String,
    pub placeholder: bool,
}

impl Plan {
    /// `9.00 USD / month` or `249.00 USD once`.
    pub fn price_label(&self) -> String {
        let per = if self.period == "monthly" { "/ month" } else { "once" };
        format!("{}.{:02} USD {per}", self.price_cents / 100, self.price_cents % 100)
    }
}

/// A subscription row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Subscription {
    pub id: String,
    pub user_id: String,
    pub plan_code: i64,
    /// `pending_payment` | `active` | `cancelled` | `migrated`.
    pub status: String,
    pub checkout_session_id: Option<String>,
    pub payment_ref: Option<String>,
    pub activated_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub created_at: String,
}

/// A container row — the account→container mapping without any secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Container {
    pub id: String,
    pub user_id: String,
    pub subscription_id: String,
    pub hosting_customer_id: String,
    pub status: String,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub proxy_username: String,
    pub created_at: String,
    pub purged_at: Option<String>,
}

/// A payment row of the account's own subscriptions (the data download).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PaymentRow {
    pub subscription_id: String,
    pub payment_ref: String,
    pub amount_cents: i64,
    pub currency: String,
    pub source: String,
    pub received_at: String,
}

/// A portal audit row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AuditRow {
    pub id: i64,
    pub user_id: Option<String>,
    pub event: String,
    pub detail: Option<String>,
    pub at: String,
}

/// The delivery fields of an order. Empty strings stand for "not given".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub full_name: String,
    pub line1: String,
    pub line2: String,
    pub city: String,
    pub region: String,
    pub postal_code: String,
    pub country: String,
    pub phone: String,
}

impl Address {
    /// Whether every required delivery field is filled (a box can be shipped).
    pub fn is_complete(&self) -> bool {
        [&self.full_name, &self.line1, &self.city, &self.postal_code, &self.country].iter().all(|f| !f.is_empty())
    }
}

/// A LocalDefender order: `draft` (address given, not paid) | `placed` | `shipped` |
/// `delivered` | `cancelled`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: i64,
    pub user_id: String,
    pub plan_code: i64,
    pub subscription_id: Option<String>,
    pub status: String,
    pub address: Address,
    pub tracking_ref: String,
    pub created_at: String,
    pub placed_at: Option<String>,
    pub shipped_at: Option<String>,
    pub delivered_at: Option<String>,
}

const ORDER_COLS: &str = "id, user_id, plan_code, subscription_id, status, full_name, line1, line2, city, region, postal_code, country, phone, tracking_ref, created_at, placed_at, shipped_at, delivered_at";

fn order_from_row(r: &Row<'_>) -> rusqlite::Result<Order> {
    Ok(Order {
        id: r.get(0)?,
        user_id: r.get(1)?,
        plan_code: r.get(2)?,
        subscription_id: r.get(3)?,
        status: r.get(4)?,
        address: Address { full_name: r.get(5)?, line1: r.get(6)?, line2: r.get(7)?, city: r.get(8)?, region: r.get(9)?, postal_code: r.get(10)?, country: r.get(11)?, phone: r.get(12)? },
        tracking_ref: r.get(13)?,
        created_at: r.get(14)?,
        placed_at: r.get(15)?,
        shipped_at: r.get(16)?,
        delivered_at: r.get(17)?,
    })
}

fn user_from_row(r: &Row<'_>) -> rusqlite::Result<User> {
    Ok(User { id: r.get(0)?, email: r.get(1)?, password_hash: r.get(2)?, role: r.get(3)?, created_at: r.get(4)?, content_editor: r.get(5)? })
}

fn subscription_from_row(r: &Row<'_>) -> rusqlite::Result<Subscription> {
    Ok(Subscription {
        id: r.get(0)?,
        user_id: r.get(1)?,
        plan_code: r.get(2)?,
        status: r.get(3)?,
        checkout_session_id: r.get(4)?,
        payment_ref: r.get(5)?,
        activated_at: r.get(6)?,
        cancelled_at: r.get(7)?,
        created_at: r.get(8)?,
    })
}

fn container_from_row(r: &Row<'_>) -> rusqlite::Result<Container> {
    Ok(Container {
        id: r.get(0)?,
        user_id: r.get(1)?,
        subscription_id: r.get(2)?,
        hosting_customer_id: r.get(3)?,
        status: r.get(4)?,
        proxy_host: r.get(5)?,
        proxy_port: r.get(6)?,
        proxy_username: r.get(7)?,
        created_at: r.get(8)?,
        purged_at: r.get(9)?,
    })
}

const USER_COLS: &str = "id, email, password_hash, role, created_at, EXISTS (SELECT 1 FROM content_editors e WHERE e.user_id = users.id)";
const SUB_COLS: &str = "id, user_id, plan_code, status, checkout_session_id, payment_ref, activated_at, cancelled_at, created_at";
const CONTAINER_COLS: &str = "id, user_id, subscription_id, hosting_customer_id, status, proxy_host, proxy_port, proxy_username, created_at, purged_at";

/// The store: one SQLite connection behind a mutex. Every method locks for the duration
/// of one short statement sequence and never across an `await`.
pub struct Store {
    conn: Arc<Mutex<Connection>>,
}

impl Clone for Store {
    /// Another handle on the same connection (the test-payment stub keeps one).
    fn clone(&self) -> Self {
        Self { conn: Arc::clone(&self.conn) }
    }
}

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
    }
}

impl Store {
    /// Wrap an open connection: migrate and seed the plans.
    pub fn new(conn: Connection) -> Result<Self, StoreError> {
        migrate(&conn)?;
        Self::seed_plans(&conn)?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    /// Lock the connection; a poisoned lock is a 500.
    pub fn conn(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.conn.lock().map_err(|_| StoreError::Poisoned)
    }

    fn seed_plans(conn: &Connection) -> Result<(), StoreError> {
        for (code, name, tier, summary, price, period) in SEED_PLANS {
            conn.execute(
                "INSERT OR IGNORE INTO plans (code, name, tier, summary, price_cents, period, placeholder) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                params![code, name, tier, summary, price, period],
            )?;
        }
        Ok(())
    }

    // ----- users --------------------------------------------------------------------

    /// Create an account; `DuplicateEmail` when the (lower-cased) email exists.
    pub fn create_user(&self, email: &str, password_hash: &str, role: &str) -> Result<User, StoreError> {
        let conn = self.conn()?;
        let id = uuid::Uuid::new_v4().to_string();
        let now = now_rfc3339();
        match conn.execute(
            "INSERT INTO users (id, email, password_hash, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, email, password_hash, role, now],
        ) {
            Ok(_) => {}
            Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::ConstraintViolation => {
                return Err(StoreError::DuplicateEmail)
            }
            Err(e) => return Err(e.into()),
        }
        Ok(User { id, email: email.to_owned(), password_hash: password_hash.to_owned(), role: role.to_owned(), created_at: now, content_editor: false })
    }

    /// Look up by email.
    pub fn user_by_email(&self, email: &str) -> Result<Option<User>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(&format!("SELECT {USER_COLS} FROM users WHERE email = ?1"), params![email], user_from_row)
            .optional()?)
    }

    /// Look up by id.
    pub fn user_by_id(&self, id: &str) -> Result<Option<User>, StoreError> {
        let conn = self.conn()?;
        Ok(conn.query_row(&format!("SELECT {USER_COLS} FROM users WHERE id = ?1"), params![id], user_from_row).optional()?)
    }

    /// Grant (`on`) or revoke the content-editor capability of `user_id`; `by` is the granting
    /// administrator's id. Granting twice changes nothing.
    pub fn set_content_editor(&self, user_id: &str, on: bool, by: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        if on {
            conn.execute("INSERT OR IGNORE INTO content_editors (user_id, granted_at, granted_by) VALUES (?1, ?2, ?3)", params![user_id, now_rfc3339(), by])?;
        } else {
            conn.execute("DELETE FROM content_editors WHERE user_id = ?1", params![user_id])?;
        }
        Ok(())
    }

    /// Every account, oldest first (admin page).
    pub fn list_users(&self) -> Result<Vec<User>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {USER_COLS} FROM users ORDER BY created_at, id"))?;
        let rows = stmt.query_map([], user_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // ----- sessions -----------------------------------------------------------------

    /// Create a session for `user_id` living `ttl_secs`; returns `(cookie_value, csrf_token)`.
    /// The cookie value is 32 random bytes as hex; only its SHA3-256 is stored.
    pub fn create_session(&self, user_id: &str, ttl_secs: u64) -> Result<(String, String), StoreError> {
        let cookie_value = crate::auth::random_hex_32()?;
        let csrf = crate::auth::random_hex_32()?;
        let now = md_core::time::now();
        let ttl = chrono::Duration::try_seconds(i64::try_from(ttl_secs).unwrap_or(i64::MAX)).unwrap_or_else(chrono::Duration::zero);
        let expires = now + ttl;
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO sessions (id, user_id, csrf_token, created_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![sha3_256_hex(cookie_value.as_bytes()), user_id, csrf, to_rfc3339(&now), to_rfc3339(&expires)],
        )?;
        Ok((cookie_value, csrf))
    }

    /// Resolve a cookie value to its live session and user; expired rows are removed and
    /// answer `None`.
    pub fn session_by_cookie(&self, cookie_value: &str) -> Result<Option<(SessionRow, User)>, StoreError> {
        let key = sha3_256_hex(cookie_value.as_bytes());
        let conn = self.conn()?;
        let row: Option<SessionRow> = conn
            .query_row(
                "SELECT id, user_id, csrf_token, created_at, expires_at FROM sessions WHERE id = ?1",
                params![key],
                |r| Ok(SessionRow { id: r.get(0)?, user_id: r.get(1)?, csrf_token: r.get(2)?, created_at: r.get(3)?, expires_at: r.get(4)? }),
            )
            .optional()?;
        let Some(session) = row else { return Ok(None) };
        let expired = parse_rfc3339(&session.expires_at).map(|t| t <= md_core::time::now()).unwrap_or(true);
        if expired {
            conn.execute("DELETE FROM sessions WHERE id = ?1", params![session.id])?;
            return Ok(None);
        }
        let user = conn
            .query_row(&format!("SELECT {USER_COLS} FROM users WHERE id = ?1"), params![session.user_id], user_from_row)
            .optional()?;
        Ok(user.map(|u| (session, u)))
    }

    /// Replace the password hash of a user.
    pub fn set_password_hash(&self, user_id: &str, password_hash: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute("UPDATE users SET password_hash = ?2 WHERE id = ?1", params![user_id, password_hash])?;
        Ok(())
    }

    /// Delete every session of a user except `keep_session_id` (a row id); returns how many went.
    pub fn delete_other_sessions(&self, user_id: &str, keep_session_id: &str) -> Result<usize, StoreError> {
        let conn = self.conn()?;
        Ok(conn.execute("DELETE FROM sessions WHERE user_id = ?1 AND id <> ?2", params![user_id, keep_session_id])?)
    }

    /// Remove a session by its row id (the hash).
    pub fn delete_session(&self, session_id: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
        Ok(())
    }

    // ----- plans --------------------------------------------------------------------

    /// Every plan by code.
    pub fn list_plans(&self) -> Result<Vec<Plan>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare("SELECT code, name, tier, summary, price_cents, period, placeholder FROM plans ORDER BY code")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Plan {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    tier: r.get(2)?,
                    summary: r.get(3)?,
                    price_cents: r.get(4)?,
                    period: r.get(5)?,
                    placeholder: r.get::<_, i64>(6)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// One plan.
    pub fn plan(&self, code: i64) -> Result<Option<Plan>, StoreError> {
        Ok(self.list_plans()?.into_iter().find(|p| p.code == code))
    }

    // ----- subscriptions ------------------------------------------------------------

    /// A pending subscription bound to a processor checkout session.
    pub fn create_subscription(&self, user_id: &str, plan_code: i64, checkout_session_id: &str) -> Result<Subscription, StoreError> {
        let conn = self.conn()?;
        let id = uuid::Uuid::new_v4().to_string();
        let now = now_rfc3339();
        conn.execute(
            "INSERT INTO subscriptions (id, user_id, plan_code, status, checkout_session_id, created_at) VALUES (?1, ?2, ?3, 'pending_payment', ?4, ?5)",
            params![id, user_id, plan_code, checkout_session_id, now],
        )?;
        Ok(Subscription {
            id,
            user_id: user_id.to_owned(),
            plan_code,
            status: "pending_payment".to_owned(),
            checkout_session_id: Some(checkout_session_id.to_owned()),
            payment_ref: None,
            activated_at: None,
            cancelled_at: None,
            created_at: now,
        })
    }

    /// The subscription bound to a checkout session.
    pub fn subscription_by_checkout(&self, checkout_session_id: &str) -> Result<Option<Subscription>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(&format!("SELECT {SUB_COLS} FROM subscriptions WHERE checkout_session_id = ?1"), params![checkout_session_id], subscription_from_row)
            .optional()?)
    }

    /// One subscription by id.
    pub fn subscription(&self, id: &str) -> Result<Option<Subscription>, StoreError> {
        let conn = self.conn()?;
        Ok(conn.query_row(&format!("SELECT {SUB_COLS} FROM subscriptions WHERE id = ?1"), params![id], subscription_from_row).optional()?)
    }

    /// A user's subscriptions, newest first.
    pub fn subscriptions_for_user(&self, user_id: &str) -> Result<Vec<Subscription>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {SUB_COLS} FROM subscriptions WHERE user_id = ?1 ORDER BY created_at DESC, id"))?;
        let rows = stmt.query_map(params![user_id], subscription_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every subscription, newest first (admin page).
    pub fn list_subscriptions(&self) -> Result<Vec<Subscription>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {SUB_COLS} FROM subscriptions ORDER BY created_at DESC, id"))?;
        let rows = stmt.query_map([], subscription_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Mark a pending subscription active; `Ok(false)` when it was not pending (idempotent
    /// between the webhook and the return path).
    pub fn activate_subscription(&self, id: &str, payment_ref: &str) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute(
            "UPDATE subscriptions SET status = 'active', payment_ref = ?2, activated_at = ?3 WHERE id = ?1 AND status = 'pending_payment'",
            params![id, payment_ref, now_rfc3339()],
        )?;
        Ok(n == 1)
    }

    /// Set a subscription's status (`cancelled` stamps `cancelled_at`).
    pub fn set_subscription_status(&self, id: &str, status: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        if status == "cancelled" {
            conn.execute("UPDATE subscriptions SET status = 'cancelled', cancelled_at = ?2 WHERE id = ?1", params![id, now_rfc3339()])?;
        } else {
            conn.execute("UPDATE subscriptions SET status = ?2 WHERE id = ?1", params![id, status])?;
        }
        Ok(())
    }

    /// Record a payment once per checkout session (`Ok(false)` when already recorded).
    pub fn record_payment(&self, subscription_id: &str, session_id: &str, payment_ref: &str, amount_cents: i64, currency: &str, source: &str) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute(
            "INSERT OR IGNORE INTO payments (id, subscription_id, session_id, payment_ref, amount_cents, currency, source, received_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![uuid::Uuid::new_v4().to_string(), subscription_id, session_id, payment_ref, amount_cents, currency, source, now_rfc3339()],
        )?;
        Ok(n == 1)
    }

    /// The payments of a user's subscriptions, oldest first.
    pub fn payments_for_user(&self, user_id: &str) -> Result<Vec<PaymentRow>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT p.subscription_id, p.payment_ref, p.amount_cents, p.currency, p.source, p.received_at
             FROM payments p JOIN subscriptions s ON s.id = p.subscription_id WHERE s.user_id = ?1 ORDER BY p.received_at, p.id",
        )?;
        let rows = stmt
            .query_map(params![user_id], |r| {
                Ok(PaymentRow { subscription_id: r.get(0)?, payment_ref: r.get(1)?, amount_cents: r.get(2)?, currency: r.get(3)?, source: r.get(4)?, received_at: r.get(5)? })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Number of payment rows (tests).
    pub fn payment_count(&self) -> Result<i64, StoreError> {
        let conn = self.conn()?;
        Ok(conn.query_row("SELECT COUNT(*) FROM payments", [], |r| r.get(0))?)
    }

    // ----- containers ---------------------------------------------------------------

    /// Record the account→container mapping (no password, no token).
    #[allow(clippy::too_many_arguments)]
    pub fn create_container(
        &self,
        user_id: &str,
        subscription_id: &str,
        hosting_customer_id: &str,
        status: &str,
        proxy_host: &str,
        proxy_port: u16,
        proxy_username: &str,
    ) -> Result<Container, StoreError> {
        let conn = self.conn()?;
        let id = uuid::Uuid::new_v4().to_string();
        let now = now_rfc3339();
        conn.execute(
            "INSERT INTO containers (id, user_id, subscription_id, hosting_customer_id, status, proxy_host, proxy_port, proxy_username, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![id, user_id, subscription_id, hosting_customer_id, status, proxy_host, proxy_port, proxy_username, now],
        )?;
        Ok(Container {
            id,
            user_id: user_id.to_owned(),
            subscription_id: subscription_id.to_owned(),
            hosting_customer_id: hosting_customer_id.to_owned(),
            status: status.to_owned(),
            proxy_host: proxy_host.to_owned(),
            proxy_port,
            proxy_username: proxy_username.to_owned(),
            created_at: now,
            purged_at: None,
        })
    }

    /// The user's live (not purged) container, newest first.
    pub fn live_container_for_user(&self, user_id: &str) -> Result<Option<Container>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(
                &format!("SELECT {CONTAINER_COLS} FROM containers WHERE user_id = ?1 AND purged_at IS NULL ORDER BY created_at DESC LIMIT 1"),
                params![user_id],
                container_from_row,
            )
            .optional()?)
    }

    /// Every container of a user, newest first (purged ones included).
    pub fn containers_for_user(&self, user_id: &str) -> Result<Vec<Container>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {CONTAINER_COLS} FROM containers WHERE user_id = ?1 ORDER BY created_at DESC, id"))?;
        let rows = stmt.query_map(params![user_id], container_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every container, newest first (admin page).
    pub fn list_containers(&self) -> Result<Vec<Container>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {CONTAINER_COLS} FROM containers ORDER BY created_at DESC, id"))?;
        let rows = stmt.query_map([], container_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Refresh the status word.
    pub fn update_container_status(&self, id: &str, status: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute("UPDATE containers SET status = ?2 WHERE id = ?1", params![id, status])?;
        Ok(())
    }

    /// Mark purged (status `purged`, `purged_at` stamped with hosting's time).
    pub fn mark_container_purged(&self, id: &str, purged_at: &str) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute("UPDATE containers SET status = 'purged', purged_at = ?2 WHERE id = ?1", params![id, purged_at])?;
        Ok(())
    }

    // ----- onboarding ---------------------------------------------------------------

    /// Current step (1 when never set).
    pub fn onboarding_step(&self, user_id: &str) -> Result<i64, StoreError> {
        let conn = self.conn()?;
        let step: Option<i64> = conn.query_row("SELECT step FROM onboarding WHERE user_id = ?1", params![user_id], |r| r.get(0)).optional()?;
        Ok(step.unwrap_or(1))
    }

    /// Set the step.
    pub fn set_onboarding_step(&self, user_id: &str, step: i64) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO onboarding (user_id, step, updated_at) VALUES (?1, ?2, ?3) ON CONFLICT(user_id) DO UPDATE SET step = excluded.step, updated_at = excluded.updated_at",
            params![user_id, step, now_rfc3339()],
        )?;
        Ok(())
    }

    // ----- invites ------------------------------------------------------------------

    /// Seed invite codes (existing rows untouched); returns how many were added.
    pub fn seed_invites(&self, codes: &[String]) -> Result<usize, StoreError> {
        let conn = self.conn()?;
        let mut added = 0;
        for code in codes {
            added += conn.execute("INSERT OR IGNORE INTO invites (code) VALUES (?1)", params![code])?;
        }
        Ok(added)
    }

    /// Consume an unused invite for `user_id`; `Ok(false)` when unknown or used.
    pub fn consume_invite(&self, code: &str, user_id: &str) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute(
            "UPDATE invites SET used_by = ?2, used_at = ?3 WHERE code = ?1 AND used_by IS NULL",
            params![code, user_id, now_rfc3339()],
        )?;
        Ok(n == 1)
    }

    /// Whether an invite exists and is unused (checked before creating the account).
    pub fn invite_available(&self, code: &str) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM invites WHERE code = ?1 AND used_by IS NULL", params![code], |r| r.get(0))?;
        Ok(n == 1)
    }

    // ----- orders -------------------------------------------------------------------

    /// One order by id.
    pub fn order(&self, id: i64) -> Result<Option<Order>, StoreError> {
        let conn = self.conn()?;
        Ok(conn.query_row(&format!("SELECT {ORDER_COLS} FROM orders WHERE id = ?1"), params![id], order_from_row).optional()?)
    }

    /// Create or update the user's draft order for `plan_code` with this address.
    pub fn upsert_draft_order(&self, user_id: &str, plan_code: i64, a: &Address) -> Result<Order, StoreError> {
        let conn = self.conn()?;
        let existing: Option<i64> = conn
            .query_row("SELECT id FROM orders WHERE user_id = ?1 AND plan_code = ?2 AND status = 'draft' ORDER BY id DESC LIMIT 1", params![user_id, plan_code], |r| r.get(0))
            .optional()?;
        let id = match existing {
            Some(id) => {
                conn.execute(
                    "UPDATE orders SET full_name = ?2, line1 = ?3, line2 = ?4, city = ?5, region = ?6, postal_code = ?7, country = ?8, phone = ?9 WHERE id = ?1",
                    params![id, a.full_name, a.line1, a.line2, a.city, a.region, a.postal_code, a.country, a.phone],
                )?;
                id
            }
            None => {
                conn.execute(
                    "INSERT INTO orders (user_id, plan_code, status, full_name, line1, line2, city, region, postal_code, country, phone, created_at) VALUES (?1, ?2, 'draft', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![user_id, plan_code, a.full_name, a.line1, a.line2, a.city, a.region, a.postal_code, a.country, a.phone, now_rfc3339()],
                )?;
                conn.last_insert_rowid()
            }
        };
        Ok(conn.query_row(&format!("SELECT {ORDER_COLS} FROM orders WHERE id = ?1"), params![id], order_from_row)?)
    }

    /// The user's draft order for a plan, if any.
    pub fn draft_order(&self, user_id: &str, plan_code: i64) -> Result<Option<Order>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(
                &format!("SELECT {ORDER_COLS} FROM orders WHERE user_id = ?1 AND plan_code = ?2 AND status = 'draft' ORDER BY id DESC LIMIT 1"),
                params![user_id, plan_code],
                order_from_row,
            )
            .optional()?)
    }

    /// The order a paid subscription of a box plan stands for, created once: the order already
    /// linked to the subscription (nothing changes, `None`); else the user's draft for that plan
    /// becomes `placed` and is linked; else a `placed` order with empty delivery fields is made.
    /// Returns the order only when this call placed it. The whole sequence runs under the
    /// connection lock and `orders_one_per_subscription` refuses a second order per subscription.
    pub fn place_order_for_subscription(&self, sub: &Subscription) -> Result<Option<Order>, StoreError> {
        let conn = self.conn()?;
        let linked: i64 = conn.query_row("SELECT COUNT(*) FROM orders WHERE subscription_id = ?1", params![sub.id], |r| r.get(0))?;
        if linked > 0 {
            return Ok(None);
        }
        let now = now_rfc3339();
        let draft: Option<i64> = conn
            .query_row("SELECT id FROM orders WHERE user_id = ?1 AND plan_code = ?2 AND status = 'draft' ORDER BY id DESC LIMIT 1", params![sub.user_id, sub.plan_code], |r| r.get(0))
            .optional()?;
        let id = match draft {
            Some(id) => {
                conn.execute("UPDATE orders SET status = 'placed', subscription_id = ?2, placed_at = ?3 WHERE id = ?1 AND status = 'draft'", params![id, sub.id, now])?;
                id
            }
            None => {
                conn.execute(
                    "INSERT INTO orders (user_id, plan_code, subscription_id, status, created_at, placed_at) VALUES (?1, ?2, ?3, 'placed', ?4, ?4)",
                    params![sub.user_id, sub.plan_code, sub.id, now],
                )?;
                conn.last_insert_rowid()
            }
        };
        Ok(Some(conn.query_row(&format!("SELECT {ORDER_COLS} FROM orders WHERE id = ?1"), params![id], order_from_row)?))
    }

    /// The user's most recent order that is not a draft.
    pub fn latest_order_for_user(&self, user_id: &str) -> Result<Option<Order>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(&format!("SELECT {ORDER_COLS} FROM orders WHERE user_id = ?1 AND status <> 'draft' ORDER BY id DESC LIMIT 1"), params![user_id], order_from_row)
            .optional()?)
    }

    /// Every order of a user, drafts included, oldest first (the data download).
    pub fn orders_for_user(&self, user_id: &str) -> Result<Vec<Order>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(&format!("SELECT {ORDER_COLS} FROM orders WHERE user_id = ?1 ORDER BY id"))?;
        let rows = stmt.query_map(params![user_id], order_from_row)?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every order that is not a draft with its customer's email, newest first (admin page).
    pub fn list_orders(&self) -> Result<Vec<(Order, String)>, StoreError> {
        let conn = self.conn()?;
        let cols = ORDER_COLS.split(", ").map(|c| format!("o.{c}")).collect::<Vec<_>>().join(", ");
        let mut stmt = conn.prepare(&format!("SELECT {cols}, u.email FROM orders o JOIN users u ON u.id = o.user_id WHERE o.status <> 'draft' ORDER BY o.id DESC"))?;
        let rows = stmt.query_map([], |r| Ok((order_from_row(r)?, r.get::<_, String>(18)?)))?.collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Replace the delivery fields of a `placed` order; `Ok(false)` when it is no longer placed.
    pub fn update_order_address(&self, id: i64, a: &Address) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute(
            "UPDATE orders SET full_name = ?2, line1 = ?3, line2 = ?4, city = ?5, region = ?6, postal_code = ?7, country = ?8, phone = ?9 WHERE id = ?1 AND status = 'placed'",
            params![id, a.full_name, a.line1, a.line2, a.city, a.region, a.postal_code, a.country, a.phone],
        )?;
        Ok(n == 1)
    }

    /// `placed` to `shipped` (only with complete delivery fields); `Ok(false)` otherwise.
    pub fn ship_order(&self, id: i64, tracking_ref: &str) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute(
            "UPDATE orders SET status = 'shipped', tracking_ref = ?2, shipped_at = ?3 WHERE id = ?1 AND status = 'placed'
             AND full_name <> '' AND line1 <> '' AND city <> '' AND postal_code <> '' AND country <> ''",
            params![id, tracking_ref, now_rfc3339()],
        )?;
        Ok(n == 1)
    }

    /// `shipped` to `delivered`; `Ok(false)` otherwise.
    pub fn deliver_order(&self, id: i64) -> Result<bool, StoreError> {
        let conn = self.conn()?;
        let n = conn.execute("UPDATE orders SET status = 'delivered', delivered_at = ?2 WHERE id = ?1 AND status = 'shipped'", params![id, now_rfc3339()])?;
        Ok(n == 1)
    }

    // ----- audit --------------------------------------------------------------------

    /// Append a portal audit row. `detail` must never carry a secret.
    pub fn audit(&self, user_id: Option<&str>, event: &str, detail: Option<&str>) -> Result<(), StoreError> {
        let conn = self.conn()?;
        conn.execute("INSERT INTO portal_audit (user_id, event, detail, at) VALUES (?1, ?2, ?3, ?4)", params![user_id, event, detail, now_rfc3339()])?;
        Ok(())
    }

    /// A user's audit rows, newest first.
    pub fn audit_for_user(&self, user_id: &str, limit: usize) -> Result<Vec<AuditRow>, StoreError> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare("SELECT id, user_id, event, detail, at FROM portal_audit WHERE user_id = ?1 ORDER BY id DESC LIMIT ?2")?;
        let rows = stmt
            .query_map(params![user_id, i64::try_from(limit).unwrap_or(i64::MAX)], |r| {
                Ok(AuditRow { id: r.get(0)?, user_id: r.get(1)?, event: r.get(2)?, detail: r.get(3)?, at: r.get(4)? })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The newest audit row of a user with this event name.
    pub fn last_audit_event(&self, user_id: &str, event: &str) -> Result<Option<AuditRow>, StoreError> {
        let conn = self.conn()?;
        Ok(conn
            .query_row(
                "SELECT id, user_id, event, detail, at FROM portal_audit WHERE user_id = ?1 AND event = ?2 ORDER BY id DESC LIMIT 1",
                params![user_id, event],
                |r| Ok(AuditRow { id: r.get(0)?, user_id: r.get(1)?, event: r.get(2)?, detail: r.get(3)?, at: r.get(4)? }),
            )
            .optional()?)
    }

    /// Dump every text column of every table into one string (tests: "the password is
    /// absent from the DB").
    pub fn dump_text(&self) -> Result<String, StoreError> {
        let conn = self.conn()?;
        let mut out = String::new();
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?
            .query_map([], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        for t in tables {
            let mut stmt = conn.prepare(&format!("SELECT * FROM \"{t}\""))?;
            let n = stmt.column_count();
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                for i in 0..n {
                    if let Ok(v) = row.get::<_, rusqlite::types::Value>(i) {
                        match v {
                            rusqlite::types::Value::Text(s) => {
                                out.push_str(&s);
                                out.push('\n');
                            }
                            rusqlite::types::Value::Integer(i) => {
                                out.push_str(&i.to_string());
                                out.push('\n');
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
