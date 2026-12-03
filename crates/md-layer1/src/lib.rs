//! `md-layer1` — the Layer-1 privacy spine of MineDefender Phase 1 (BRIEF
//! "Layer-1 spine", R47): the Anonymous Message Service I14 (R24, R105,
//! R106), the consent projection I15 (R25), the audit-anchor sink I10 (R46)
//! and the telemetry sink I8 (R43), fed by the I19 mailbox (R67) and keyed
//! with ML-DSA-65 / ML-KEM-768 (R27).
//!
//! * [`Config`] — every `MD_*` variable with a default.
//! * [`AppState`] — store, Layer-1 keys, the [`MailboxClient`], a per-mailbox key cache.
//! * [`router`] / [`serve`] / [`serve_with_state`] — the HTTP surface.
//! * [`spawn_poller`] / [`poll_once`] / [`process_envelope`] — the mailbox side.
//! * [`build_state`] (disk + HTTP) and [`in_memory_state`] (tests, acceptance).
//!
//! R24 / R105: the `transactions` table in [`store`] is the only place a
//! `customer_id` meets a `mailbox_id`; the `/v2` responses in [`http`] are
//! built from explicit field lists that carry neither `mailbox_id` nor
//! `pseudonym`.

pub mod client;
pub mod config;
pub mod dispatch;
pub mod http;
pub mod poller;
pub mod store;

#[cfg(test)]
mod tests;

pub use client::{
    BoxKeys, ClientError, HttpMailboxClient, InMemoryMailboxClient, MailboxClient, PickedUp,
};
pub use config::Config;
pub use dispatch::{process_envelope, Dispatched, Refusal};
pub use http::router;
pub use poller::{poll_once, spawn_poller, PollSummary};
pub use store::Store;

use md_core::identity::Layer1Keys;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The crate version reported by `GET /healthz`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shared state of the service (cheap to clone).
#[derive(Clone)]
pub struct AppState {
    /// The configuration.
    pub cfg: Arc<Config>,
    /// `layer1.db`.
    pub store: Store,
    /// Layer-1's own keys (`MD_LAYER1_KEYS_PATH`, shared with the mailbox; R68, A-4).
    pub keys: Arc<Layer1Keys>,
    /// The mailbox.
    pub client: Arc<dyn MailboxClient>,
    key_cache: Arc<Mutex<HashMap<String, BoxKeys>>>,
}

impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("cfg", &self.cfg)
            .finish_non_exhaustive()
    }
}

impl AppState {
    /// Assemble a state from its parts.
    pub fn new(
        cfg: Config,
        store: Store,
        keys: Layer1Keys,
        client: Arc<dyn MailboxClient>,
    ) -> Self {
        Self {
            cfg: Arc::new(cfg),
            store,
            keys: Arc::new(keys),
            client,
            key_cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// The box's registered keys for `mailbox_id`, cached per mailbox. When
    /// `expected_key_id` is given and the cached signing key has a different
    /// id, the cache entry is refreshed once (a re-registered box).
    pub async fn box_keys(
        &self,
        mailbox_id: &str,
        expected_key_id: Option<&str>,
    ) -> Result<BoxKeys, ClientError> {
        let cached = self
            .key_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(mailbox_id)
            .cloned();
        if let Some(k) = cached {
            match expected_key_id {
                Some(id) if id != k.sig.key_id() => {}
                _ => return Ok(k),
            }
        }
        let fresh = self.client.keys(mailbox_id.to_owned()).await?;
        self.key_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(mailbox_id.to_owned(), fresh.clone());
        Ok(fresh)
    }

    /// Forget the cached keys of every mailbox.
    pub fn clear_key_cache(&self) {
        self.key_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
}

/// Open `$MD_DATA_DIR/layer1.db`, load or create the Layer-1 keys at
/// `MD_LAYER1_KEYS_PATH` (R68, A-4: shared file with the mailbox) and build
/// the HTTP mailbox client.
pub async fn build_state(cfg: Config) -> anyhow::Result<AppState> {
    std::fs::create_dir_all(&cfg.data_dir)?;
    let store = Store::open(cfg.db_path())?;
    let keys = Layer1Keys::load_or_create(&cfg.layer1_keys_path)?;
    let client = HttpMailboxClient::new(&cfg.mailbox_url, &cfg.layer1_token)?;
    if cfg.layer1_token.is_empty() {
        tracing::warn!(
            "MD_LAYER1_TOKEN is empty: the mailbox will refuse pickup and /internal is closed"
        );
    }
    if cfg.layer2_token.is_empty() {
        tracing::warn!("MD_LAYER2_TOKEN is empty: the /v2 side is closed");
    }
    tracing::info!(key_id = %keys.key_id(), db = %cfg.db_path().display(), "layer1 state ready");
    Ok(AppState::new(cfg, store, keys, Arc::new(client)))
}

/// A state with an in-memory store, freshly generated Layer-1 keys and the
/// given mailbox client (tests and the in-process acceptance suite). Read
/// `state.keys` to seal envelopes to Layer-1.
pub fn in_memory_state(cfg: Config, client: Arc<dyn MailboxClient>) -> anyhow::Result<AppState> {
    let store = Store::open_in_memory()?;
    let keys = Layer1Keys::generate()?;
    Ok(AppState::new(cfg, store, keys, client))
}

/// Serve a prepared state on `listener` until the task is dropped.
pub async fn serve_with_state(
    state: AppState,
    listener: tokio::net::TcpListener,
) -> anyhow::Result<()> {
    tracing::info!(addr = ?listener.local_addr().ok(), "layer1 listening");
    axum::serve(listener, router(state)).await?;
    Ok(())
}

/// The brief's library entry point: [`build_state`] → [`spawn_poller`] →
/// serve on `listener`. The poller is aborted when serving ends.
pub async fn serve(cfg: Config, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    let state = build_state(cfg).await?;
    let poller = spawn_poller(state.clone());
    let result = serve_with_state(state, listener).await;
    poller.abort();
    result
}
