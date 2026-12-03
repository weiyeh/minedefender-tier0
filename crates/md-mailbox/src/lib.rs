//! `md-mailbox` — the I19 mailbox exchange of MineDefender Phase 1
//! (BRIEF "I19 mailbox service"; TOPOLOGY I19; contract
//! `contracts/I19/openapi.yaml` and `contracts/I19/messages/envelope.schema.json`).
//!
//! R67: the box and Layer-1 exchange messages only through keyed mailboxes
//! whose tokens rotate; an expired, unknown or rotated-out token is refused.
//! A box whose token expired recovers through `POST /v1/mailboxes/{id}/reauth`
//! by signing a fresh nonce with its registered ML-DSA-65 key (R68).
//! R27: every envelope is signed with ML-DSA-65 and verified here against the
//! registered key of its sender before it is stored; payloads are sealed with
//! ML-KEM-768 + AES-256-GCM and the mailbox never opens them (it never holds
//! a decryption key). R105: the mailbox_id is shared only with Layer-1.
//! R68 / Q105 (assumption A-4): one-time setup codes from `MD_SETUP_CODES`
//! stand in for factory-pressed keys and the setup protocol; the Layer-1
//! keypair is generated at first start into `$MD_DATA_DIR/layer1_keys.json`
//! on a volume shared with `md-layer1` (simplest Phase 1 key custody).
//! R69 (hosted Tier 0 runs on the operator's host): WAN exposure is a
//! deployment concern and not checked here.
//!
//! Library API (BRIEF "Workspace layout"): [`Config`], [`AppState`],
//! [`router`], [`serve`], [`build_state`] and, for the acceptance suite,
//! [`in_memory_state`].

pub mod auth;
pub mod error;
pub mod handlers;
pub mod store;

pub use error::ApiError;

use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::Router;
use md_core::identity::Layer1Keys;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::net::TcpListener;

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-mailbox";
/// File name of the store under `MD_DATA_DIR`.
pub const DB_FILE: &str = "mailbox.db";
/// File name of the Layer-1 key file under `MD_DATA_DIR` (shared with md-layer1, A-4).
pub const LAYER1_KEYS_FILE: &str = "layer1_keys.json";

/// Every `MD_*` environment variable of the service as a field, with defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `MD_BIND`, default `0.0.0.0:8100`.
    pub bind: String,
    /// `MD_DATA_DIR`, default `/data`: holds `mailbox.db` and `layer1_keys.json`.
    pub data_dir: PathBuf,
    /// `MD_SETUP_CODES`, comma-separated one-time codes (A-4; R68, Q105).
    pub setup_codes: Vec<String>,
    /// `MD_LAYER1_TOKEN`, the `layer1Token` bearer; empty disables the Layer-1 side.
    pub layer1_token: String,
    /// `MD_ADMIN_TOKEN`, the `adminToken` bearer of `POST /v1/admin/setup-codes`
    /// (R116: the hosting controller allocates one setup code per activated
    /// customer container; A-4). Empty (the default) closes the admin side.
    pub admin_token: String,
    /// `MD_TOKEN_TTL_SECS`, default 3600 (R67).
    pub token_ttl_secs: u64,
    /// `MD_TOKEN_GRACE_SECS`, default 60: how long a rotated-out token stays valid (R67).
    pub token_grace_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8100".to_owned(),
            data_dir: PathBuf::from("/data"),
            setup_codes: Vec::new(),
            layer1_token: String::new(),
            admin_token: String::new(),
            token_ttl_secs: 3600,
            token_grace_secs: 60,
        }
    }
}

/// A malformed environment variable.
#[derive(Debug, thiserror::Error)]
#[error("{var} must be a non-negative integer, got {value:?}")]
pub struct ConfigError {
    /// The variable.
    pub var: &'static str,
    /// What was found.
    pub value: String,
}

impl Config {
    /// Read the configuration from the `MD_*` environment, falling back to the defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let d = Self::default();
        fn secs(var: &'static str, default: u64) -> Result<u64, ConfigError> {
            match std::env::var(var) {
                Ok(v) if !v.trim().is_empty() => v.trim().parse().map_err(|_| ConfigError { var, value: v }),
                _ => Ok(default),
            }
        }
        Ok(Self {
            bind: std::env::var("MD_BIND").unwrap_or(d.bind),
            data_dir: std::env::var_os("MD_DATA_DIR").map(PathBuf::from).unwrap_or(d.data_dir),
            setup_codes: std::env::var("MD_SETUP_CODES")
                .map(|s| Self::parse_setup_codes(&s))
                .unwrap_or(d.setup_codes),
            layer1_token: std::env::var("MD_LAYER1_TOKEN").unwrap_or(d.layer1_token),
            admin_token: std::env::var("MD_ADMIN_TOKEN").map(|s| s.trim().to_owned()).unwrap_or(d.admin_token),
            token_ttl_secs: secs("MD_TOKEN_TTL_SECS", d.token_ttl_secs)?,
            token_grace_secs: secs("MD_TOKEN_GRACE_SECS", d.token_grace_secs)?,
        })
    }

    /// Split a comma-separated code list, trimming and dropping empties.
    pub fn parse_setup_codes(s: &str) -> Vec<String> {
        s.split(',').map(str::trim).filter(|c| !c.is_empty()).map(str::to_owned).collect()
    }

    /// `$MD_DATA_DIR/mailbox.db`.
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE)
    }

    /// `$MD_DATA_DIR/layer1_keys.json`.
    pub fn layer1_keys_path(&self) -> PathBuf {
        self.data_dir.join(LAYER1_KEYS_FILE)
    }
}

struct Inner {
    cfg: Config,
    db: Mutex<Connection>,
    layer1: Layer1Keys,
}

/// Shared service state: the configuration, the store behind a mutex and the
/// deployment's Layer-1 keys. Cheap to clone (Arc).
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("cfg", &self.0.cfg).field("layer1_key_id", &self.0.layer1.key_id()).finish()
    }
}

impl AppState {
    fn new(cfg: Config, conn: Connection, layer1: Layer1Keys) -> Result<Self, anyhow::Error> {
        store::migrate(&conn)?;
        let seeded = store::seed_setup_codes(&conn, &cfg.setup_codes)?;
        tracing::info!(seeded, "setup codes seeded");
        if cfg.layer1_token.is_empty() {
            tracing::warn!("MD_LAYER1_TOKEN is empty: every layer1Token call will be refused");
        }
        if cfg.admin_token.is_empty() {
            tracing::info!("MD_ADMIN_TOKEN is empty: setup-code allocation is closed");
        }
        Ok(Self(Arc::new(Inner { cfg, db: Mutex::new(conn), layer1 })))
    }

    /// The configuration.
    pub fn config(&self) -> &Config {
        &self.0.cfg
    }

    /// The deployment's Layer-1 keys (what `md-layer1` reads from the shared file).
    pub fn layer1_keys(&self) -> &Layer1Keys {
        &self.0.layer1
    }

    /// Lock the store; a poisoned lock is a 500.
    pub fn db(&self) -> Result<MutexGuard<'_, Connection>, ApiError> {
        self.0.db.lock().map_err(|_| {
            tracing::error!("store mutex poisoned");
            ApiError::internal("store unavailable")
        })
    }
}

/// Open the file store, run migrations, seed codes and load-or-create the
/// Layer-1 keys (A-4) under `cfg.data_dir`.
///
/// The store runs in WAL mode with `synchronous = NORMAL` (SQLite's
/// documented pairing): a committed drop, setup or rotation survives a
/// process crash, and only the commits since the last checkpoint can roll
/// back after a power loss. Every drop is idempotent on the sender's side
/// (`idempotency_key`), so a lost receipt is re-sent, not duplicated.
/// With `FULL` every request would pay a full fsync; on the Phase 1 build
/// host that is seconds per commit.
pub async fn build_state(cfg: &Config) -> anyhow::Result<AppState> {
    std::fs::create_dir_all(&cfg.data_dir)?;
    let conn = Connection::open(cfg.db_path())?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
    let layer1 = Layer1Keys::load_or_create(cfg.layer1_keys_path())?;
    tracing::info!(key_id = %layer1.key_id(), path = %cfg.layer1_keys_path().display(), "layer1 keys ready");
    AppState::new(cfg.clone(), conn, layer1)
}

/// An in-memory store with freshly generated Layer-1 keys, for the
/// acceptance suite and tests. Nothing here is untrusted input, so failure
/// to allocate an in-memory database or generate keys panics.
pub fn in_memory_state(cfg: &Config) -> AppState {
    let conn = Connection::open_in_memory().expect("in-memory sqlite");
    conn.execute_batch("PRAGMA foreign_keys = ON;").expect("pragma");
    let layer1 = Layer1Keys::generate().expect("layer1 key generation");
    AppState::new(cfg.clone(), conn, layer1).expect("in-memory state")
}

/// The I19 router. Body size is capped just above the envelope bound so an
/// oversize drop is refused with 413 before it is parsed.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(handlers::healthz))
        .route("/v1/mailboxes/setup", post(handlers::setup))
        .route("/v1/tokens/rotate", post(handlers::rotate))
        .route("/v1/mailboxes/{mailbox_id}/reauth", post(handlers::reauth))
        .route("/v1/mailboxes/{mailbox_id}/drop", post(handlers::box_drop))
        .route("/v1/mailboxes/{mailbox_id}/pickup", get(handlers::box_pickup))
        .route("/v1/mailboxes/{mailbox_id}/ack", post(handlers::box_ack))
        .route("/v1/layer1/pickup", get(handlers::layer1_pickup))
        .route("/v1/layer1/ack", post(handlers::layer1_ack))
        .route("/v1/layer1/drop/{mailbox_id}", post(handlers::layer1_drop))
        .route("/v1/layer1/mailboxes/{mailbox_id}/keys", get(handlers::layer1_keys))
        .route("/v1/admin/setup-codes", post(handlers::admin_allocate_setup_code))
        .layer(DefaultBodyLimit::max(md_core::MAX_ENVELOPE_BYTES + 1))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}

/// Build the state from `cfg` and serve the router on `listener` until the
/// process ends (bin main = tracing init → env → Config → bind → serve).
pub async fn serve(cfg: Config, listener: TcpListener) -> anyhow::Result<()> {
    let state = build_state(&cfg).await?;
    tracing::info!(addr = %listener.local_addr()?, service = SERVICE_NAME, version = md_core::VERSION, "listening");
    axum::serve(listener, router(state)).await?;
    Ok(())
}

/// The I19 OpenAPI contract, embedded so the crate and the contract travel together.
pub const OPENAPI_YAML: &str = include_str!("../../../contracts/I19/openapi.yaml");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_brief() {
        let d = Config::default();
        assert_eq!(d.bind, "0.0.0.0:8100");
        assert_eq!(d.data_dir, PathBuf::from("/data"));
        assert_eq!(d.token_ttl_secs, 3600);
        assert_eq!(d.token_grace_secs, 60);
        assert!(d.setup_codes.is_empty());
        assert!(d.admin_token.is_empty(), "the admin side is closed by default");
        assert_eq!(d.db_path(), PathBuf::from("/data/mailbox.db"));
        assert_eq!(d.layer1_keys_path(), PathBuf::from("/data/layer1_keys.json"));
        assert_eq!(Config::parse_setup_codes(" a, b ,,c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn openapi_contract_names_every_route_and_scheme() {
        assert!(OPENAPI_YAML.starts_with("openapi: 3.1"), "OpenAPI 3.1");
        for route in [
            "/healthz",
            "/v1/mailboxes/setup",
            "/v1/tokens/rotate",
            "/v1/mailboxes/{mailbox_id}/reauth",
            "/v1/mailboxes/{mailbox_id}/drop",
            "/v1/mailboxes/{mailbox_id}/pickup",
            "/v1/mailboxes/{mailbox_id}/ack",
            "/v1/layer1/pickup",
            "/v1/layer1/ack",
            "/v1/layer1/drop/{mailbox_id}",
            "/v1/layer1/mailboxes/{mailbox_id}/keys",
            "/v1/admin/setup-codes",
        ] {
            assert!(OPENAPI_YAML.contains(&format!("  {route}:")), "route {route} missing from openapi.yaml");
        }
        for scheme in ["boxToken", "layer1Token", "adminToken"] {
            assert!(OPENAPI_YAML.contains(&format!("    {scheme}:")), "security scheme {scheme}");
            assert!(OPENAPI_YAML.contains(&format!("- {scheme}: []")), "{scheme} is used by an operation");
        }
        assert!(!OPENAPI_YAML.contains("additionalProperties: true"), "schemas are closed");
        // The envelope fields the schema file declares are all present in the YAML copy.
        for field in ["envelope_version", "mailbox_id", "message_type", "idempotency_key", "sent_at", "sender", "sealed_payload", "signature", "kem_ct", "nonce", "key_id"] {
            assert!(OPENAPI_YAML.contains(&format!("{field}:")), "envelope field {field}");
        }
    }
}
