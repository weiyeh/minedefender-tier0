//! `md-portal` — the MineDefender landing page and customer UI (R116; port 8000).
//!
//! What R116 orders and where it lives here:
//! * a public **landing page** with the plans, sign-up, payment and activation —
//!   `/`, `/plans`, `/signup`, `/login`, `/checkout/{plan}`, `/checkout/return`,
//!   `POST /webhooks/payments`, `/activate` ([`handlers`]);
//! * a **logged-in customer UI with its own database** — `portal.db` ([`store`]), separate
//!   from the data containers: onboarding, switchboard, notices, activity with undo,
//!   tracker view, lessons, ask, account, upgrade (`/onboarding`, `/app`, `/account`);
//! * **no data gathering before login and activation** — a container is created only by
//!   `/activate`, after a paid subscription, and only for plan 0;
//! * **one container per customer, migratable** — `/account/migrate/export` shows the
//!   migration key once (A-15) and hands over the encrypted bundle; `/account/migrate/confirm`
//!   purges the hosted copy through hosting (`hosting.purge`, R5) and marks the subscription
//!   `migrated`.
//!
//! Stand-ins recorded in R116: A-10 Rust + htmx + SQLite (htmx is progressive enhancement
//! only — every action is a plain form POST + 303); A-11 a simulated processor behind the
//! [`adapters::Processor`] trait; A-12 placeholder plans and prices (Q118); A-13 sign-up mode
//! `invited` by default (R63, R114; Q117), `open` only in the dev compose; A-14 per-customer
//! proxy credentials, the password shown once; A-15 the migration key shown once.
//!
//! R24: this is the identified side of the hosting layer (accounts, billing, the
//! account→container mapping). It never sees a pseudonym, a mailbox id or a management
//! token; hosting talks to the box, the browser never talks to hosting.
//!
//! Library API in the house style: [`Config`] / [`Config::from_env`], [`AppState`],
//! [`router`], [`serve`], [`build_state`], [`in_memory_state`].

pub mod adapters;
pub mod auth;
pub mod content;
pub mod data;
pub mod error;
pub mod handlers;
pub mod hmac;
pub mod paystub;
pub mod private;
pub mod shop;
pub mod site;
pub mod start;
pub mod store;
pub mod verify;
pub mod views;

#[cfg(test)]
mod tests;

pub use error::AppError;
pub use handlers::router;

use adapters::{FakeHosting, FakeProcessor, Hosting, HttpHosting, Processor, SimProcessor};
use argon2::Argon2;
use auth::Argon2Params;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Arc;
use store::Store;
use tokio::net::TcpListener;

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-portal";
/// File name of the store under `MD_DATA_DIR`.
pub const DB_FILE: &str = "portal.db";
/// The htmx script, loaded as progressive enhancement only (A-10).
pub const HTMX_SRC: &str = "https://unpkg.com/htmx.org@2.0.4/dist/htmx.min.js";

/// `MD_SIGNUP_MODE` (A-13; R63, R114; Q117).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignupMode {
    /// Sign-up needs an unused invite code (default).
    Invited,
    /// Anyone may sign up (dev compose only).
    Open,
}

impl SignupMode {
    /// Parse the env value; anything but `open` is `invited`.
    pub fn parse(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("open") {
            Self::Open
        } else {
            Self::Invited
        }
    }

    /// The env word.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Open => "open",
        }
    }
}

/// Which payment processor the portal talks to (`MD_PAYMENTS_MODE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaymentsMode {
    /// The separate payment simulator service (`MD_PAYMENTS_URL`); the default.
    Sim,
    /// The portal's own test payments: no service, no money, no card ([`paystub`]).
    Stub,
}

impl PaymentsMode {
    /// `sim` | `stub` (case-insensitive); anything else is an error naming the allowed values.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "sim" => Ok(Self::Sim),
            "stub" => Ok(Self::Stub),
            other => Err(format!("MD_PAYMENTS_MODE must be `sim` or `stub`, not {other:?}")),
        }
    }

    /// The setting's word.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sim => "sim",
            Self::Stub => "stub",
        }
    }
}

/// Every `MD_*` environment variable of the portal as a field, with defaults.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    /// `MD_BIND`, default `0.0.0.0:8000`.
    pub bind: String,
    /// `MD_DATA_DIR`, default `/data`: holds `portal.db`.
    pub data_dir: PathBuf,
    /// `MD_PUBLIC_URL`, what the browser uses, default `http://localhost:8000`.
    pub public_url: String,
    /// `MD_SIGNUP_MODE`, `invited` (default) | `open`.
    pub signup_mode: SignupMode,
    /// `MD_INVITE_CODES`, comma-separated seed codes.
    pub invite_codes: Vec<String>,
    /// `MD_ADMIN_EMAIL`, seed admin (with `MD_ADMIN_PASSWORD`); empty = no admin seeded.
    pub admin_email: String,
    /// `MD_ADMIN_PASSWORD`.
    pub admin_password: String,
    /// `MD_HOSTING_URL`, default `http://hosting:8104`.
    pub hosting_url: String,
    /// `MD_HOSTING_TOKEN`, bearer for hosting.
    pub hosting_token: String,
    /// `MD_PAYMENTS_URL`, default `http://payments-sim:8103`.
    pub payments_url: String,
    /// `MD_PAYMENTS_API_KEY`, bearer for the processor API.
    pub payments_api_key: String,
    /// `MD_PAYMENTS_WEBHOOK_SECRET`, HMAC key of `POST /webhooks/payments`; empty = webhook closed.
    pub payments_webhook_secret: String,
    /// `MD_PAYMENTS_MODE`, `sim` (default) | `stub` (test payments inside the portal).
    pub payments_mode: PaymentsMode,
    /// `MD_COOKIE_SECURE`, `true` adds `Secure` to the session cookie (default false).
    pub cookie_secure: bool,
    /// Session lifetime; 7 days. Not read from the environment (tests shorten it).
    pub session_ttl_secs: u64,
    /// argon2id cost. Not read from the environment (tests lower it).
    pub argon2: Argon2Params,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("bind", &self.bind)
            .field("data_dir", &self.data_dir)
            .field("public_url", &self.public_url)
            .field("signup_mode", &self.signup_mode)
            .field("invite_codes", &self.invite_codes.len())
            .field("admin_email", &self.admin_email)
            .field("hosting_url", &self.hosting_url)
            .field("payments_url", &self.payments_url)
            .field("payments_mode", &self.payments_mode)
            .field("cookie_secure", &self.cookie_secure)
            .field("session_ttl_secs", &self.session_ttl_secs)
            .field("argon2", &self.argon2)
            .finish_non_exhaustive()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8000".to_owned(),
            data_dir: PathBuf::from("/data"),
            public_url: "http://localhost:8000".to_owned(),
            signup_mode: SignupMode::Invited,
            invite_codes: Vec::new(),
            admin_email: String::new(),
            admin_password: String::new(),
            hosting_url: "http://hosting:8104".to_owned(),
            hosting_token: String::new(),
            payments_url: "http://payments-sim:8103".to_owned(),
            payments_api_key: String::new(),
            payments_webhook_secret: String::new(),
            payments_mode: PaymentsMode::Sim,
            cookie_secure: false,
            session_ttl_secs: auth::SESSION_TTL_SECS,
            argon2: Argon2Params::default(),
        }
    }
}

impl Config {
    /// [`Config::try_from_env`], panicking with its message on a bad setting.
    pub fn from_env() -> Self {
        Self::try_from_env().unwrap_or_else(|e| panic!("{e}"))
    }

    /// Read the configuration from the `MD_*` environment, falling back to the defaults.
    /// An unknown `MD_PAYMENTS_MODE` is an error.
    pub fn try_from_env() -> Result<Self, String> {
        let d = Self::default();
        let var = |name: &str, default: String| std::env::var(name).unwrap_or(default);
        let truthy = |name: &str| std::env::var(name).map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes")).unwrap_or(false);
        let payments_mode = match std::env::var("MD_PAYMENTS_MODE") {
            Ok(v) => PaymentsMode::parse(&v)?,
            Err(_) => d.payments_mode,
        };
        Ok(Self {
            bind: var("MD_BIND", d.bind),
            data_dir: std::env::var_os("MD_DATA_DIR").map(PathBuf::from).unwrap_or(d.data_dir),
            public_url: var("MD_PUBLIC_URL", d.public_url).trim_end_matches('/').to_owned(),
            signup_mode: std::env::var("MD_SIGNUP_MODE").map(|s| SignupMode::parse(&s)).unwrap_or(d.signup_mode),
            invite_codes: std::env::var("MD_INVITE_CODES").map(|s| Self::parse_list(&s)).unwrap_or(d.invite_codes),
            admin_email: var("MD_ADMIN_EMAIL", d.admin_email),
            admin_password: var("MD_ADMIN_PASSWORD", d.admin_password),
            hosting_url: var("MD_HOSTING_URL", d.hosting_url),
            hosting_token: var("MD_HOSTING_TOKEN", d.hosting_token),
            payments_url: var("MD_PAYMENTS_URL", d.payments_url),
            payments_api_key: var("MD_PAYMENTS_API_KEY", d.payments_api_key),
            payments_webhook_secret: var("MD_PAYMENTS_WEBHOOK_SECRET", d.payments_webhook_secret),
            payments_mode,
            cookie_secure: truthy("MD_COOKIE_SECURE"),
            session_ttl_secs: d.session_ttl_secs,
            argon2: d.argon2,
        })
    }

    /// Split a comma-separated list, trimming and dropping empties.
    pub fn parse_list(s: &str) -> Vec<String> {
        s.split(',').map(str::trim).filter(|c| !c.is_empty()).map(str::to_owned).collect()
    }

    /// `$MD_DATA_DIR/portal.db`.
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE)
    }
}

struct Inner {
    cfg: Config,
    store: Store,
    hosting: Arc<dyn Hosting>,
    processor: Arc<dyn Processor>,
    hasher: Argon2<'static>,
}

/// Shared service state: the configuration, the store, the two adapters and the password
/// hasher. Cheap to clone (Arc).
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("cfg", &self.0.cfg).finish_non_exhaustive()
    }
}

impl AppState {
    /// Wrap an open connection: migrate, seed plans and invites, seed the admin account
    /// (when `MD_ADMIN_EMAIL` and `MD_ADMIN_PASSWORD` are set and no such user exists).
    pub fn new(cfg: Config, conn: Connection, hosting: Arc<dyn Hosting>, processor: Arc<dyn Processor>) -> anyhow::Result<Self> {
        let store = Store::new(conn)?;
        let seeded = store.seed_invites(&cfg.invite_codes)?;
        tracing::info!(seeded, mode = cfg.signup_mode.as_str(), "invite codes seeded");
        let hasher = cfg.argon2.hasher();
        if !cfg.admin_email.is_empty() && !cfg.admin_password.is_empty() {
            match auth::normalise_email(&cfg.admin_email) {
                Some(email) if store.user_by_email(&email)?.is_none() => {
                    if !auth::password_ok(&cfg.admin_password) {
                        tracing::warn!("MD_ADMIN_PASSWORD is shorter than the policy; seeding anyway (dev)");
                    }
                    let hash = auth::hash_password(&hasher, &cfg.admin_password)?;
                    store.create_user(&email, &hash, "admin")?;
                    store.audit(None, "admin.seeded", None)?;
                    tracing::info!("admin account seeded");
                }
                Some(_) => {}
                None => tracing::warn!("MD_ADMIN_EMAIL is not an email; no admin seeded"),
            }
        }
        if cfg.payments_webhook_secret.is_empty() {
            tracing::warn!("MD_PAYMENTS_WEBHOOK_SECRET is empty: every webhook will be refused");
        }
        if cfg.payments_mode == PaymentsMode::Stub {
            tracing::warn!("test payments are enabled: no money moves");
        }
        processor.bind(&store);
        Ok(Self(Arc::new(Inner { cfg, store, hosting, processor, hasher })))
    }

    /// The configuration.
    pub fn config(&self) -> &Config {
        &self.0.cfg
    }

    /// The store.
    pub fn store(&self) -> &Store {
        &self.0.store
    }

    /// The hosting adapter.
    pub fn hosting(&self) -> &dyn Hosting {
        self.0.hosting.as_ref()
    }

    /// The processor adapter.
    pub fn processor(&self) -> &dyn Processor {
        self.0.processor.as_ref()
    }

    /// The argon2id hasher.
    pub fn hasher(&self) -> &Argon2<'static> {
        &self.0.hasher
    }
}

/// Open the file store under `cfg.data_dir` (WAL, `synchronous = NORMAL`, foreign keys on)
/// and wire the production adapters [`HttpHosting`] and [`SimProcessor`].
pub async fn build_state(cfg: &Config) -> anyhow::Result<AppState> {
    std::fs::create_dir_all(&cfg.data_dir)?;
    let conn = Connection::open(cfg.db_path())?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
    let hosting: Arc<dyn Hosting> = Arc::new(HttpHosting::new(&cfg.hosting_url, &cfg.hosting_token));
    let processor: Arc<dyn Processor> = match cfg.payments_mode {
        PaymentsMode::Sim => Arc::new(SimProcessor::new(&cfg.payments_url, &cfg.payments_api_key)),
        PaymentsMode::Stub => Arc::new(paystub::StubProcessor::new(&cfg.public_url)),
    };
    AppState::new(cfg.clone(), conn, hosting, processor)
}

/// An in-memory store with the given adapters (tests, the acceptance suite). Nothing here
/// is untrusted input, so a failure to open the in-memory database panics.
pub fn in_memory_state(cfg: &Config, hosting: Arc<dyn Hosting>, processor: Arc<dyn Processor>) -> AppState {
    let conn = Connection::open_in_memory().expect("in-memory sqlite");
    conn.execute_batch("PRAGMA foreign_keys = ON;").expect("pragma");
    AppState::new(cfg.clone(), conn, hosting, processor).expect("in-memory state")
}

/// An in-memory state with [`FakeHosting`] and [`FakeProcessor`]; returns the fakes too.
pub fn fake_state(cfg: &Config) -> (AppState, Arc<FakeHosting>, Arc<FakeProcessor>) {
    let hosting = Arc::new(FakeHosting::new());
    let processor = Arc::new(FakeProcessor::new());
    let state = in_memory_state(cfg, hosting.clone(), processor.clone());
    (state, hosting, processor)
}

/// Build the state from `cfg` and serve the router on `listener` until the process ends.
pub async fn serve(cfg: Config, listener: TcpListener) -> anyhow::Result<()> {
    let state = build_state(&cfg).await?;
    tracing::info!(addr = %listener.local_addr()?, service = SERVICE_NAME, version = md_core::VERSION, public_url = %cfg.public_url, "listening");
    axum::serve(listener, router(state)).await?;
    Ok(())
}
