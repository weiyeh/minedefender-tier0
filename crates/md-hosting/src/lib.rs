//! `md-hosting` — the hosting controller of MineDefender Phase 1 (BRIEF2 §4;
//! TOPOLOGY §1 `hosting`: "one container per Tier 0 customer"; R116: a
//! customer's container exists only after the subscription is activated, has
//! its own volume, and is migratable to a LocalDefender then purged, R5).
//!
//! * [`Config`] — every `MD_*` variable with a default.
//! * [`runtime`] — the [`ContainerRuntime`] trait, [`ContainerSpec`],
//!   [`RuntimeHandle`], [`ContainerStatus`], the in-memory [`FakeRuntime`].
//! * [`docker`] — [`DockerRuntime`] over bollard (compiles; needs a daemon).
//! * [`mailbox_admin`] — setup-code allocation at the mailbox (HTTP + fake).
//! * [`store`] — `hosting.db`, the only account→container mapping (R24).
//! * [`service`] — provisioning, status refresh, box calls, purge.
//! * [`http`] — the routes under bearer `MD_HOSTING_TOKEN`; [`router`].
//! * [`build_state`] (disk + the given runtime/admin), [`in_memory_state`]
//!   (tests, acceptance), [`serve`] (the binary's path).
//!
//! R24: this layer holds the account→container mapping and never reads a
//! container's identity or data; the management passthrough relays bytes
//! for an allowlist of exact, normalised dashboard routes only
//! ([`service::validate_relay`]) — never the box's identity, inbox or
//! account paths, in any spelling. A-14: every hosted
//! proxy has per-customer credentials. R115/A-3: Docker stands in for the
//! LXC host. Hard rule 4: no management token, setup code or proxy
//! password in a log or an error body; the password is returned once to the
//! owner (`POST /v1/customers`) and on `GET …?reveal=true`.

pub mod config;
pub mod docker;
pub mod http;
pub mod mailbox_admin;
pub mod runtime;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;

pub use config::{Config, RuntimeKind};
pub use docker::DockerRuntime;
pub use http::router;
pub use mailbox_admin::{AdminError, FakeMailboxAdmin, HttpMailboxAdmin, MailboxAdmin};
pub use runtime::{
    BoxFuture, ContainerRuntime, ContainerSpec, ContainerStatus, FakeRuntime, Journal,
    RuntimeError, RuntimeHandle,
};
pub use store::{CustomerRow, CustomerStatus, Store, StoreError};

use std::sync::Arc;

/// The crate version reported by `GET /healthz`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shared state of the service (cheap to clone).
#[derive(Clone)]
pub struct AppState {
    /// The configuration.
    pub cfg: Arc<Config>,
    /// `hosting.db`.
    pub store: Store,
    /// The container runtime.
    pub runtime: Arc<dyn ContainerRuntime>,
    /// The mailbox's admin side.
    pub mailbox_admin: Arc<dyn MailboxAdmin>,
    /// The client for the boxes' management APIs (no environment proxy:
    /// the boxes are on the compose network).
    pub http: reqwest::Client,
    /// The client for the sites (no environment proxy, no redirects, 10 s).
    pub site_http: reqwest::Client,
    /// One lock per customer id: serialises the lazy creation of a site.
    site_locks: Arc<std::sync::Mutex<std::collections::HashMap<String, Arc<tokio::sync::Mutex<()>>>>>,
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
        runtime: Arc<dyn ContainerRuntime>,
        mailbox_admin: Arc<dyn MailboxAdmin>,
    ) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .no_proxy()
            .build()?;
        let site_http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(service::SITE_TIMEOUT_SECS))
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self {
            cfg: Arc::new(cfg),
            store,
            runtime,
            mailbox_admin,
            http,
            site_http,
            site_locks: Arc::default(),
        })
    }

    /// The lock that serialises site creation for customer `id`.
    pub(crate) fn site_lock(&self, id: &str) -> Arc<tokio::sync::Mutex<()>> {
        let mut g = self.site_locks.lock().unwrap_or_else(|e| e.into_inner());
        g.entry(id.to_owned()).or_default().clone()
    }

    /// Drop the lock entry of a purged customer.
    pub(crate) fn forget_site_lock(&self, id: &str) {
        self.site_locks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
    }
}

/// Open `$MD_DATA_DIR/hosting.db` and assemble the state around the given
/// runtime and mailbox admin.
pub async fn build_state(
    cfg: Config,
    runtime: Arc<dyn ContainerRuntime>,
    mailbox_admin: Arc<dyn MailboxAdmin>,
) -> anyhow::Result<AppState> {
    std::fs::create_dir_all(&cfg.data_dir)?;
    let store = Store::open(cfg.db_path())?;
    if cfg.hosting_token.is_empty() {
        tracing::warn!("MD_HOSTING_TOKEN is empty: every route but /healthz is closed");
    }
    if cfg.mailbox_admin_token.is_empty() {
        tracing::warn!("MD_MAILBOX_ADMIN_TOKEN is empty: provisioning will fail at the mailbox");
    }
    tracing::info!(
        db = %cfg.db_path().display(),
        runtime = cfg.runtime.as_str(),
        port_range = ?cfg.proxy_port_range,
        "hosting state ready"
    );
    AppState::new(cfg, store, runtime, mailbox_admin)
}

/// A state with an in-memory store (tests and the in-process acceptance
/// suite).
pub fn in_memory_state(
    cfg: Config,
    runtime: Arc<dyn ContainerRuntime>,
    mailbox_admin: Arc<dyn MailboxAdmin>,
) -> anyhow::Result<AppState> {
    let store = Store::open_in_memory()?;
    AppState::new(cfg, store, runtime, mailbox_admin)
}

/// The runtime named by `MD_RUNTIME`: [`DockerRuntime`] on
/// `MD_DOCKER_SOCKET`, or [`FakeRuntime`].
pub fn runtime_from_config(cfg: &Config) -> anyhow::Result<Arc<dyn ContainerRuntime>> {
    Ok(match cfg.runtime {
        RuntimeKind::Docker => Arc::new(DockerRuntime::connect(&cfg.docker_socket)?),
        RuntimeKind::Fake => {
            tracing::warn!("MD_RUNTIME=fake: no containers are created");
            Arc::new(FakeRuntime::new())
        }
    })
}

/// Serve a prepared state on `listener` until the task is dropped.
pub async fn serve_with_state(
    state: AppState,
    listener: tokio::net::TcpListener,
) -> anyhow::Result<()> {
    tracing::info!(addr = ?listener.local_addr().ok(), "hosting listening");
    axum::serve(listener, router(state)).await?;
    Ok(())
}

/// The brief's library entry point: runtime from `MD_RUNTIME`, the HTTP
/// mailbox admin, [`build_state`], serve on `listener`.
pub async fn serve(cfg: Config, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    let runtime = runtime_from_config(&cfg)?;
    let admin: Arc<dyn MailboxAdmin> = Arc::new(HttpMailboxAdmin::new(
        &cfg.mailbox_url,
        &cfg.mailbox_admin_token,
    )?);
    let state = build_state(cfg, runtime, admin).await?;
    serve_with_state(state, listener).await
}
