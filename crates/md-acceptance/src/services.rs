//! The in-process services (R29, R30, R84): each binds `127.0.0.1:0`, keeps
//! its state in memory (mailbox, Layer-1) or in a per-scenario temp dir
//! under `$S/tmp/acceptance` (the box), and is torn down when the world
//! drops.

use crate::offload;
use anyhow::{anyhow, bail, Context, Result};
use md_core::audit::{Event, EventType};
use md_core::identity::Layer1Keys;
use md_core::orecart::ConnectionMetadata;
use md_core::Envelope;
use md_localdefender::testing::{seed_identity, test_config, FakeMailbox};
use md_localdefender::{Config, MailboxClient, ReqwestMailbox};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// The mailbox's `layer1Token` and Layer-1's `MD_LAYER1_TOKEN` (one value).
pub const L1_TOKEN: &str = "acceptance-layer1-token";
/// Layer-1's `MD_LAYER2_TOKEN` (the I14 `layer2Token`).
pub const L2_TOKEN: &str = "acceptance-layer2-token";
/// The box's `MD_MGMT_TOKEN` (`testing::test_config`).
pub const MGMT_TOKEN: &str = "test-token";
/// The one-time setup code the running box uses (A-4).
pub const BOX_SETUP_CODE: &str = "code-box";

/// The one-shot setup code a feature's box alias uses (`"A"` → `code-A`).
pub fn setup_code_for(alias: &str) -> String {
    format!("code-{alias}")
}

/// Every setup code the mailbox seeds (A-4): one per box alias a feature may
/// name, the running box's, and the `one-shot` code of the setup scenario.
pub fn setup_codes() -> Vec<String> {
    let mut codes: Vec<String> = ["A", "B", "C", "D", "E", "F"].iter().map(|a| setup_code_for(a)).collect();
    codes.push(BOX_SETUP_CODE.to_string());
    codes.push("one-shot".to_string());
    codes
}

async fn bind_ephemeral() -> Result<TcpListener> {
    TcpListener::bind("127.0.0.1:0").await.context("bind 127.0.0.1:0")
}

/// A served axum router with graceful shutdown, so that "the service is
/// stopped" closes every connection (keep-alive ones included) and frees
/// the port for "started again".
pub struct ServeHandle {
    shutdown: Option<oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl ServeHandle {
    /// Serve `router` on `listener` until [`ServeHandle::stop`] or drop.
    pub fn spawn(listener: TcpListener, router: axum::Router) -> Self {
        let (tx, rx) = oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            let shutdown = async move {
                let _ = rx.await;
            };
            if let Err(e) = axum::serve(listener, router).with_graceful_shutdown(shutdown).await {
                tracing::warn!(error = %e, "in-process server ended with an error");
            }
        });
        Self { shutdown: Some(tx), task }
    }

    /// Stop accepting, close every connection, wait for the server task.
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        match tokio::time::timeout(Duration::from_secs(10), &mut self.task).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) if e.is_cancelled() => Ok(()),
            Ok(Err(e)) => Err(anyhow!("server task failed: {e}")),
            Err(_) => {
                self.task.abort();
                bail!("server did not shut down within 10 s")
            }
        }
    }

    /// Abort without waiting (world teardown).
    pub fn abort(&self) {
        self.task.abort();
    }
}

/// The I19 mailbox (`md_mailbox::in_memory_state`): in-memory store, fresh
/// Layer-1 keys that the in-process Layer-1 shares.
pub struct Mailbox {
    /// The service state (store, keys, config).
    pub state: md_mailbox::AppState,
    /// Where it listens; kept across stop/start so the box's URL stays valid.
    pub addr: SocketAddr,
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    serve: Option<ServeHandle>,
}

impl Mailbox {
    /// Start with the given token TTL and grace (R67).
    pub async fn start(token_ttl_secs: u64, token_grace_secs: u64) -> Result<Self> {
        let cfg = md_mailbox::Config {
            setup_codes: setup_codes(),
            layer1_token: L1_TOKEN.to_string(),
            // R116: the admin side is open for the in-process hosting
            // controller's setup-code allocation (BRIEF2 §1).
            admin_token: crate::hosted::MAILBOX_ADMIN_TOKEN.to_string(),
            token_ttl_secs,
            token_grace_secs,
            ..md_mailbox::Config::default()
        };
        // Generates the deployment's Layer-1 keys: off the runner thread.
        let state = offload(move || Ok(md_mailbox::in_memory_state(&cfg))).await?;
        let listener = bind_ephemeral().await?;
        let addr = listener.local_addr()?;
        let serve = ServeHandle::spawn(listener, md_mailbox::router(state.clone()));
        Ok(Self { state, addr, base: format!("http://{addr}"), serve: Some(serve) })
    }

    /// "The mailbox service is stopped": nothing answers on its port any
    /// more; the store survives for "started again".
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mut s) = self.serve.take() {
            s.stop().await?;
        }
        Ok(())
    }

    /// "The mailbox service is started again": rebind the same port and
    /// serve the same state.
    pub async fn start_again(&mut self) -> Result<()> {
        if self.serve.is_some() {
            return Ok(());
        }
        let mut last_err = None;
        for _ in 0..50 {
            match TcpListener::bind(self.addr).await {
                Ok(listener) => {
                    self.serve = Some(ServeHandle::spawn(listener, md_mailbox::router(self.state.clone())));
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
        Err(anyhow!("could not rebind the mailbox on {}: {last_err:?}", self.addr))
    }

    /// The deployment's Layer-1 keys (what `md-layer1` would read from the shared file, A-4).
    pub fn layer1_keys(&self) -> &Layer1Keys {
        self.state.layer1_keys()
    }

    /// Every envelope the store holds in `direction` (acked or not), oldest
    /// first — what "the mailbox holds" means.
    pub fn envelopes(&self, direction: md_mailbox::store::Direction) -> Result<Vec<Envelope>> {
        let conn = self.state.db().map_err(|e| anyhow!("mailbox store: {e:?}"))?;
        let mut stmt = conn.prepare("SELECT envelope_json FROM messages WHERE direction = ?1 ORDER BY rowid")?;
        let rows = stmt.query_map([direction.as_str()], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    /// Abort without waiting (world teardown).
    pub fn abort(&self) {
        if let Some(s) = &self.serve {
            s.abort();
        }
    }
}

/// The Layer-1 spine against the in-process mailbox over real HTTP, sharing
/// the mailbox's Layer-1 keys (the `layer1_keys.json` volume of compose).
pub struct Layer1 {
    /// The service state.
    pub state: md_layer1::AppState,
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    poller: JoinHandle<()>,
    serve: JoinHandle<()>,
}

impl Layer1 {
    /// Start polling `mailbox` every 100 ms and serve the HTTP side.
    pub async fn start(mailbox: &Mailbox) -> Result<Self> {
        let cfg = md_layer1::Config {
            mailbox_url: mailbox.base.clone(),
            layer1_token: L1_TOKEN.to_string(),
            layer2_token: L2_TOKEN.to_string(),
            poll_interval_ms: 100,
            pickup_limit: 100,
            ..md_layer1::Config::default()
        };
        // The HTTP client build (TLS roots) and the store migration: off the runner thread.
        let (client, store) = offload({
            let cfg = cfg.clone();
            move || Ok((md_layer1::HttpMailboxClient::new(&cfg.mailbox_url, &cfg.layer1_token)?, md_layer1::Store::open_in_memory()?))
        })
        .await?;
        let state = md_layer1::AppState::new(cfg, store, mailbox.layer1_keys().clone(), Arc::new(client));
        let poller = md_layer1::spawn_poller(state.clone());
        let listener = bind_ephemeral().await?;
        let addr = listener.local_addr()?;
        let serving = state.clone();
        let serve = tokio::spawn(async move {
            if let Err(e) = md_layer1::serve_with_state(serving, listener).await {
                tracing::warn!(error = %e, "layer1 server ended with an error");
            }
        });
        Ok(Self { state, base: format!("http://{addr}"), poller, serve })
    }

    /// Abort both tasks (world teardown).
    pub fn abort(&self) {
        self.poller.abort();
        self.serve.abort();
    }
}

/// The I4 inference simulator.
pub struct Sim {
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    serve: JoinHandle<()>,
}

impl Sim {
    /// Serve the canned completions.
    pub async fn start() -> Result<Self> {
        let listener = bind_ephemeral().await?;
        let addr = listener.local_addr()?;
        let router = md_inference_sim::router(md_inference_sim::AppState::default());
        let serve = tokio::spawn(async move {
            if let Err(e) = axum::serve(listener, router).await {
                tracing::warn!(error = %e, "inference-sim server ended with an error");
            }
        });
        Ok(Self { base: format!("http://{addr}"), serve })
    }

    /// Abort (world teardown).
    pub fn abort(&self) {
        self.serve.abort();
    }
}

/// Which mailbox the box talks to.
#[derive(Clone, Debug)]
pub enum MailboxChoice {
    /// `testing::FakeMailbox` (device-only features); `down` = unreachable.
    Fake {
        /// Start unreachable.
        down: bool,
    },
    /// The in-process HTTP mailbox at `base` (layer1 / cross-tier features).
    Real {
        /// `http://127.0.0.1:<port>`.
        base: String,
    },
}

/// What a scenario's `Given` steps say about the box before it starts.
#[derive(Clone, Debug)]
pub struct BoxOptions {
    /// `MD_EGRESS_DEFAULT` (R8).
    pub egress_default: String,
    /// `MD_MGMT_ALLOWED_CIDRS` (R85).
    pub cidrs: String,
    /// `MD_ANCHOR_EVERY_EVENTS` (R46 growth).
    pub anchor_every_events: u64,
    /// `MD_ANCHOR_MAX_INTERVAL_SECS` (R46 bounded interval).
    pub anchor_max_interval_secs: u64,
    /// `host:port` → `ip:port` the proxy dials (the echo server).
    pub dial_overrides: BTreeMap<String, String>,
    /// `MD_PROXY_AUTH` (`username:password`; A-14, R116): when set, every
    /// proxy request needs `Proxy-Authorization: Basic`.
    pub proxy_auth: Option<String>,
}

impl Default for BoxOptions {
    /// Production anchoring cadence (BRIEF: every 100 events / 900 s) unless
    /// a scenario asks for the short one ("anchoring every 3 events or every
    /// 2 seconds"): a box that did not ask must not anchor on its own in the
    /// middle of a switchboard scenario.
    fn default() -> Self {
        Self {
            egress_default: "deny".to_string(),
            cidrs: "127.0.0.0/8".to_string(),
            anchor_every_events: 100,
            anchor_max_interval_secs: 900,
            dial_overrides: BTreeMap::new(),
            proxy_auth: None,
        }
    }
}

/// The Tier 0 box: real `build_state`, real background tasks, the proxy
/// and the management API on ephemeral ports, data under a temp dir.
pub struct LocalDefender {
    /// The box state (audit chain, OreCart, switchboard, session).
    pub state: md_localdefender::AppState,
    /// The configuration it runs with.
    pub cfg: Config,
    /// The fake mailbox when the box runs against one.
    pub fake: Option<Arc<FakeMailbox>>,
    /// The proxy listener.
    pub proxy_addr: SocketAddr,
    /// The management listener.
    pub mgmt_addr: SocketAddr,
    /// `http://127.0.0.1:<mgmt port>`.
    pub mgmt_base: String,
    tasks: Vec<JoinHandle<()>>,
}

impl LocalDefender {
    /// Boot the box in `dir` (reusing an identity and session already there,
    /// so a restart keeps the box's pseudonym and mailbox registration).
    /// Runs on a worker task: `build_state` opens three SQLite stores and
    /// builds an HTTP client synchronously (~100 ms in a debug build).
    pub async fn start(dir: PathBuf, opts: BoxOptions, mailbox: MailboxChoice, inference_url: String, fake: Option<Arc<FakeMailbox>>) -> Result<Self> {
        tokio::spawn(Self::start_on_worker(dir, opts, mailbox, inference_url, fake))
            .await
            .map_err(|e| anyhow!("box start task failed: {e}"))?
    }

    async fn start_on_worker(dir: PathBuf, opts: BoxOptions, mailbox: MailboxChoice, inference_url: String, fake: Option<Arc<FakeMailbox>>) -> Result<Self> {
        let dir: &Path = &dir;
        std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
        if !dir.join("identity.json").exists() {
            // ML-DSA-65 + ML-KEM-768 key generation: on the blocking pool.
            let seed_dir = dir.to_path_buf();
            offload(move || {
                seed_identity(&seed_dir);
                Ok(())
            })
            .await?;
        }
        let mut cfg = test_config(dir);
        cfg.egress_default = opts.egress_default.parse()?;
        cfg.mgmt_allowed_cidrs = Config::parse_cidrs(&opts.cidrs)?;
        cfg.anchor_every_events = opts.anchor_every_events.max(1);
        cfg.anchor_max_interval_secs = opts.anchor_max_interval_secs.max(1);
        // No feature drives box telemetry; at `test_config`'s 1 s cadence it
        // would append `telemetry.sent` every second and skew the "anchor
        // after 3 events / after the interval" scenarios.
        cfg.telemetry_interval_secs = 3600;
        cfg.inference_url = inference_url;
        cfg.setup_code = BOX_SETUP_CODE.to_string();
        cfg.proxy_auth = match &opts.proxy_auth {
            Some(v) => Some(v.parse().map_err(|e| anyhow!("MD_PROXY_AUTH: {e}"))?),
            None => None,
        };
        let (client, fake): (Arc<dyn MailboxClient>, Option<Arc<FakeMailbox>>) = match mailbox {
            MailboxChoice::Fake { down } => {
                let f = match fake {
                    Some(f) => f,
                    // The fake generates its own Layer-1 keys: on the blocking pool.
                    None => offload(|| Ok(Arc::new(FakeMailbox::new()))).await?,
                };
                f.set_down(down);
                (f.clone(), Some(f))
            }
            MailboxChoice::Real { base } => {
                cfg.mailbox_url = base.clone();
                (Arc::new(ReqwestMailbox::new(&base)?), None)
            }
        };
        let state = md_localdefender::build_state(cfg.clone(), client).await?;
        for (named, target) in &opts.dial_overrides {
            state.add_dial_override(named, target);
        }
        let proxy_listener = bind_ephemeral().await?;
        let proxy_addr = proxy_listener.local_addr()?;
        let mgmt_listener = bind_ephemeral().await?;
        let mgmt_addr = mgmt_listener.local_addr()?;
        let mut tasks = md_localdefender::spawn_background(state.clone());
        let proxy_state = state.clone();
        tasks.push(tokio::spawn(async move {
            if let Err(e) = md_localdefender::run_proxy(proxy_state, proxy_listener).await {
                tracing::warn!(error = %e, "proxy ended with an error");
            }
        }));
        let mgmt_state = state.clone();
        tasks.push(tokio::spawn(async move {
            if let Err(e) = md_localdefender::mgmt::run_mgmt(mgmt_state, mgmt_listener).await {
                tracing::warn!(error = %e, "management API ended with an error");
            }
        }));
        Ok(Self { state, cfg, fake, proxy_addr, mgmt_addr, mgmt_base: format!("http://{mgmt_addr}"), tasks })
    }

    /// Abort every task of the box (restart or world teardown).
    pub fn stop(&self) {
        for t in &self.tasks {
            t.abort();
        }
    }

    /// Every audit event, oldest first.
    pub fn events(&self) -> Result<Vec<Event>> {
        let chain = self.state.inner().audit.lock().map_err(|_| anyhow!("audit mutex poisoned"))?;
        Ok(chain.events(1, 1_000_000)?)
    }

    /// The audit events of one type, oldest first.
    pub fn events_of(&self, t: EventType) -> Result<Vec<Event>> {
        Ok(self.events()?.into_iter().filter(|e| e.event_type == t).collect())
    }

    /// OreCart rows, optionally of one class.
    pub fn rows(&self, class: Option<&str>) -> Result<Vec<ConnectionMetadata>> {
        let cart = self.state.inner().orecart.lock().map_err(|_| anyhow!("orecart mutex poisoned"))?;
        Ok(cart.rows(class, 100_000)?)
    }

    /// The box's pseudonym (64 lowercase hex). The suite's box always boots
    /// with a setup code, so it always has an identity (R81 awaiting-import
    /// boxes are started through `md_localdefender::testing` instead).
    pub fn pseudonym(&self) -> &str {
        self.state.pseudonym().expect("the acceptance box has an identity: it boots with a setup code")
    }
}
