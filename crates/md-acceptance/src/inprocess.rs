//! [`InProcessRuntime`]: the hosting controller's [`ContainerRuntime`]
//! implemented by starting a **real** `md-localdefender` in-process for every
//! container the controller asks for (BRIEF2 §6; R116 "one container per
//! customer, with its own volume"; R29, R30, R84: the whole stack runs in
//! one process without Docker).
//!
//! What Docker would do, this does in-process:
//!
//! * `create_and_start(spec)` reads the container's environment from
//!   `spec.env` — `MD_SETUP_CODE`, `MD_MGMT_TOKEN`, `MD_PROXY_AUTH`,
//!   `MD_EGRESS_DEFAULT`, `MD_MAILBOX_URL`, `MD_INFERENCE_URL`,
//!   `MD_MGMT_ALLOWED_CIDRS` — gives the box its own data directory
//!   (`$S/tmp/acceptance/<run>/<spec.name>`, the "volume"), binds its proxy
//!   and its management API on `127.0.0.1:0` (Docker's published port is
//!   replaced by an ephemeral listener the suite reaches through
//!   [`InProcessRuntime::proxy_addr`]) and talks to the scenario's real
//!   in-process mailbox with `ReqwestMailbox`. Cadences follow
//!   `testing::test_config` (retry 200 ms, `MD_SQLITE_SYNCHRONOUS=off`)
//!   except anchoring and telemetry, which keep the production cadence so a
//!   container does not append events of its own in the middle of a
//!   scenario (the R81 / R5 "last event" assertions rely on that).
//! * `status(handle)` is `Healthy` once the box's `/healthz` answers
//!   (the image's healthcheck), `Running` before, `Missing` once removed.
//! * `stop_and_remove(handle, remove_volume)` aborts the box's tasks, keeps a
//!   [`Tombstone`] (the last audit events, read before the files go — R5:
//!   the purge leaves `hosting.purge` as the last event of the hosted copy)
//!   and deletes the data directory when `remove_volume` (R5: nothing of the
//!   hosted copy remains).
//!
//! R24: the runtime moves boxes; the suite reads a box's identity straight
//! from its state only to prove that neither hosting nor the portal ever
//! saw it.

use crate::offload;
use crate::site_standin::{BoxBases, SiteStandIn};
use md_core::audit::Event;
use md_hosting::runtime::{BoxFuture, ContainerRuntime, ContainerSpec, ContainerStatus, RuntimeError, RuntimeHandle};
use md_localdefender::testing::{seed_identity, start_box, test_config, RunningBox};
use md_localdefender::{AppState, Config, MailboxClient, ReqwestMailbox, SqliteSync};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// A container the runtime started and has not removed.
pub struct LiveBox {
    /// The container name (`md-customer-<id>`), also the handle id.
    pub name: String,
    /// The box's data directory (its "volume").
    pub dir: PathBuf,
    /// The running box: state, config, listeners, tasks.
    pub running: RunningBox,
}

/// What remains of a removed container (R5: the hosted copy is gone; the
/// suite still needs to prove how it ended).
#[derive(Clone, Debug)]
pub struct Tombstone {
    /// The container name.
    pub name: String,
    /// Where its data directory was.
    pub dir: PathBuf,
    /// Whether the directory was removed with it.
    pub volume_removed: bool,
    /// Every audit event type of the box, oldest first, read before removal.
    pub event_types: Vec<String>,
    /// Chain length at removal.
    pub chain_length: u64,
}

struct Inner {
    live: BTreeMap<String, LiveBox>,
    removed: BTreeMap<String, Tombstone>,
    dial_overrides: BTreeMap<String, String>,
    journal: Vec<String>,
    /// Site stand-ins (`md-customer-<id>-site`) that were started and not removed.
    sites: BTreeMap<String, Arc<SiteStandIn>>,
    /// Site containers that were removed (volume and all).
    removed_sites: Vec<String>,
    /// The next this many `-site` creations fail (nothing is created).
    fail_site_creates: u32,
}

/// The in-process container runtime (see the module doc).
pub struct InProcessRuntime {
    base_dir: PathBuf,
    http: reqwest::Client,
    inner: Mutex<Inner>,
    /// Box container name → management base URL, which the site stand-ins resolve `MD_BOX_URL` with.
    box_bases: BoxBases,
}

impl std::fmt::Debug for InProcessRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let g = self.lock();
        f.debug_struct("InProcessRuntime")
            .field("base_dir", &self.base_dir)
            .field("live", &g.live.keys().collect::<Vec<_>>())
            .field("removed", &g.removed.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// `MD_MGMT_ALLOWED_CIDRS` when the spec names none: the loopback the
/// in-process hosting controller calls from (R85).
const LOOPBACK_CIDRS: &str = "127.0.0.0/8";

impl InProcessRuntime {
    /// A runtime whose containers live under `base_dir` (the scenario's
    /// run directory).
    pub fn new(base_dir: impl Into<PathBuf>) -> anyhow::Result<Self> {
        let http = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(5)).build()?;
        Ok(Self {
            base_dir: base_dir.into(),
            http,
            inner: Mutex::new(Inner { live: BTreeMap::new(), removed: BTreeMap::new(), dial_overrides: BTreeMap::new(), journal: Vec::new(), sites: BTreeMap::new(), removed_sites: Vec::new(), fail_site_creates: 0 }),
            box_bases: BoxBases::default(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn note(&self, entry: String) {
        self.lock().journal.push(entry);
    }

    /// Runtime events in order (`create_and_start:<name>`, `stop_and_remove:<name>`).
    pub fn journal(&self) -> Vec<String> {
        self.lock().journal.clone()
    }

    /// Names of the **box** containers started and not removed, in name order
    /// (the site containers are listed by [`live_sites`](Self::live_sites)).
    pub fn live(&self) -> Vec<String> {
        self.lock().live.keys().cloned().collect()
    }

    /// Names of the site containers started and not removed, in name order.
    pub fn live_sites(&self) -> Vec<String> {
        self.lock().sites.keys().cloned().collect()
    }

    /// The stand-in of a live site container.
    pub fn site(&self, name: &str) -> Option<Arc<SiteStandIn>> {
        self.lock().sites.get(name).cloned()
    }

    /// Whether the site container `name` was removed (with its volume).
    pub fn site_removed(&self, name: &str) -> bool {
        self.lock().removed_sites.iter().any(|n| n == name)
    }

    /// Make the next `n` creations of a `-site` container fail (nothing is
    /// created, as when the daemon cannot find the image); a later one succeeds.
    pub fn fail_next_site_creates(&self, n: u32) {
        self.lock().fail_site_creates = n;
    }

    /// The proxy listener of a live container.
    pub fn proxy_addr(&self, handle_id: &str) -> Option<SocketAddr> {
        self.lock().live.get(handle_id).map(|b| b.running.proxy_addr)
    }

    /// The management listener of a live container.
    pub fn mgmt_base(&self, handle_id: &str) -> Option<String> {
        self.lock().live.get(handle_id).map(|b| b.running.mgmt_base.clone())
    }

    /// The data directory of a container, live or removed.
    pub fn data_dir(&self, handle_id: &str) -> Option<PathBuf> {
        let g = self.lock();
        g.live.get(handle_id).map(|b| b.dir.clone()).or_else(|| g.removed.get(handle_id).map(|t| t.dir.clone()))
    }

    /// The state of a live container (the suite's direct view of the box).
    pub fn state(&self, handle_id: &str) -> Option<AppState> {
        self.lock().live.get(handle_id).map(|b| b.running.state.clone())
    }

    /// The tombstone of a removed container.
    pub fn tombstone(&self, handle_id: &str) -> Option<Tombstone> {
        self.lock().removed.get(handle_id).cloned()
    }

    /// Make every container (running and future) dial `target` for
    /// `host:port` (the scenario's local plain-HTTP origin).
    pub fn add_dial_override(&self, host_port: &str, target: &str) {
        let mut g = self.lock();
        g.dial_overrides.insert(host_port.to_string(), target.to_string());
        for b in g.live.values() {
            b.running.state.add_dial_override(host_port, target);
        }
    }

    /// Abort every live container's tasks (world teardown; files are left
    /// to the world's directory removal).
    pub fn abort_all(&self) {
        let g = self.lock();
        for b in g.live.values() {
            b.running.stop();
        }
        for s in g.sites.values() {
            s.stop();
        }
    }

    /// Every audit event type of a box, oldest first, and the chain length.
    fn chain_summary(state: &AppState) -> (Vec<String>, u64) {
        let events: Vec<Event> = match state.inner().audit.lock() {
            Ok(chain) => chain.events(1, 1_000_000).unwrap_or_default(),
            Err(_) => Vec::new(),
        };
        let len = events.len() as u64;
        (events.into_iter().map(|e| e.event_type.to_string()).collect(), len)
    }

    /// The box configuration a [`ContainerSpec`] asks for (see the module doc).
    fn config_for(spec: &ContainerSpec, dir: &Path) -> Result<Config, RuntimeError> {
        let env = |k: &str| spec.env_value(k).map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
        let spec_err = |what: String| RuntimeError::Spec(what);
        let mut cfg = test_config(dir);
        cfg.setup_code = env("MD_SETUP_CODE").unwrap_or_default();
        cfg.mgmt_token = env("MD_MGMT_TOKEN").ok_or_else(|| spec_err("MD_MGMT_TOKEN missing from the container env".into()))?;
        cfg.mailbox_url = env("MD_MAILBOX_URL").ok_or_else(|| spec_err("MD_MAILBOX_URL missing from the container env".into()))?;
        cfg.inference_url = env("MD_INFERENCE_URL").unwrap_or_else(|| "http://127.0.0.1:1".into());
        cfg.proxy_auth = match env("MD_PROXY_AUTH") {
            Some(v) => Some(v.parse().map_err(|e| spec_err(format!("MD_PROXY_AUTH: {e}")))?),
            None => None,
        };
        cfg.egress_default = env("MD_EGRESS_DEFAULT").unwrap_or_else(|| "deny".into()).parse().map_err(|e| spec_err(format!("MD_EGRESS_DEFAULT: {e}")))?;
        let cidrs = env("MD_MGMT_ALLOWED_CIDRS").unwrap_or_else(|| LOOPBACK_CIDRS.into());
        cfg.mgmt_allowed_cidrs = Config::parse_cidrs(&cidrs).map_err(|e| spec_err(format!("MD_MGMT_ALLOWED_CIDRS: {e}")))?;
        // Production anchoring and telemetry cadence: no events of the box's
        // own in the middle of a scenario (R81 / R5 "last event" checks).
        cfg.anchor_every_events = 100;
        cfg.anchor_max_interval_secs = 900;
        cfg.telemetry_interval_secs = 3600;
        cfg.token_rotate_secs = 3600;
        cfg.sqlite_synchronous = SqliteSync::Off;
        // `MD_CATALOGUE_PATH` / `MD_LESSONS_PATH` name files inside the
        // image; in-process the box uses the assets embedded in the crate.
        cfg.catalogue_path = None;
        cfg.lessons_path = None;
        Ok(cfg)
    }
}

impl InProcessRuntime {
    /// A `-site` container: a site stand-in on `127.0.0.1:0` that calls the
    /// customer's box (`MD_BOX_URL`) with `MD_MGMT_TOKEN`.
    async fn create_site(&self, spec: ContainerSpec) -> Result<RuntimeHandle, RuntimeError> {
        let name = spec.name.clone();
        {
            let mut g = self.lock();
            if g.sites.contains_key(&name) {
                return Err(RuntimeError::Runtime(format!("container name already in use: {name}")));
            }
            if g.fail_site_creates > 0 {
                g.fail_site_creates -= 1;
                return Err(RuntimeError::Runtime(format!("create {name}: no such image (injected by the acceptance suite)")));
            }
        }
        let env = |k: &str| spec.env_value(k).map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned).ok_or_else(|| RuntimeError::Spec(format!("{k} missing from the site container env")));
        let (site_token, mgmt_token, box_url) = (env("MD_SITE_TOKEN")?, env("MD_MGMT_TOKEN")?, env("MD_BOX_URL")?);
        let standin = SiteStandIn::start(site_token, mgmt_token, box_url, self.box_bases.clone()).await.map_err(|e| RuntimeError::Runtime(format!("start site: {e}")))?;
        let handle = RuntimeHandle { id: name.clone(), mgmt_base_url: standin.base.clone() };
        let mut g = self.lock();
        g.sites.insert(name.clone(), Arc::new(standin));
        g.journal.push(format!("create_and_start:{name}"));
        Ok(handle)
    }
}

impl ContainerRuntime for InProcessRuntime {
    fn create_and_start(&self, spec: ContainerSpec) -> BoxFuture<'_, Result<RuntimeHandle, RuntimeError>> {
        Box::pin(async move {
            let name = spec.name.clone();
            if name.ends_with("-site") {
                return self.create_site(spec).await;
            }
            if self.lock().live.contains_key(&name) {
                return Err(RuntimeError::Runtime(format!("container name already in use: {name}")));
            }
            let dir = self.base_dir.join(&name);
            std::fs::create_dir_all(&dir).map_err(|e| RuntimeError::Runtime(format!("create {}: {e}", dir.display())))?;
            let cfg = Self::config_for(&spec, &dir)?;
            // ML-DSA-65 + ML-KEM-768 key generation: on the blocking pool,
            // and without the fsync of `load_or_create`.
            let seed_dir = dir.clone();
            offload(move || {
                seed_identity(&seed_dir);
                Ok(())
            })
            .await
            .map_err(|e| RuntimeError::Runtime(format!("identity: {e}")))?;
            let client: Arc<dyn MailboxClient> = Arc::new(ReqwestMailbox::new(&cfg.mailbox_url).map_err(|e| RuntimeError::Runtime(format!("mailbox client: {e}")))?);
            let running = start_box(cfg, client).await.map_err(|e| RuntimeError::Runtime(format!("start box: {e}")))?;
            let mgmt_base_url = running.mgmt_base.clone();
            self.box_bases.lock().unwrap_or_else(|e| e.into_inner()).insert(name.clone(), mgmt_base_url.clone());
            {
                let mut g = self.lock();
                for (named, target) in &g.dial_overrides {
                    running.state.add_dial_override(named, target);
                }
                g.live.insert(name.clone(), LiveBox { name: name.clone(), dir, running });
                g.journal.push(format!("create_and_start:{name}"));
            }
            Ok(RuntimeHandle { id: name, mgmt_base_url })
        })
    }

    fn status(&self, handle: RuntimeHandle) -> BoxFuture<'_, Result<ContainerStatus, RuntimeError>> {
        Box::pin(async move {
            let base = {
                let g = self.lock();
                if handle.id.ends_with("-site") {
                    return Ok(if g.sites.contains_key(&handle.id) { ContainerStatus::Healthy } else { ContainerStatus::Missing });
                }
                if g.removed.contains_key(&handle.id) {
                    return Ok(ContainerStatus::Missing);
                }
                match g.live.get(&handle.id) {
                    Some(b) => b.running.mgmt_base.clone(),
                    None => return Ok(ContainerStatus::Missing),
                }
            };
            // The image's healthcheck: `GET /healthz` on the management API.
            match self.http.get(format!("{base}/healthz")).send().await {
                Ok(r) if r.status().is_success() => Ok(ContainerStatus::Healthy),
                _ => Ok(ContainerStatus::Running),
            }
        })
    }

    fn stop_and_remove(&self, handle: RuntimeHandle, remove_volume: bool) -> BoxFuture<'_, Result<(), RuntimeError>> {
        Box::pin(async move {
            if handle.id.ends_with("-site") {
                let mut g = self.lock();
                if let Some(site) = g.sites.remove(&handle.id) {
                    site.stop();
                    g.removed_sites.push(handle.id.clone());
                }
                g.journal.push(format!("stop_and_remove:{}", handle.id));
                return Ok(());
            }
            self.box_bases.lock().unwrap_or_else(|e| e.into_inner()).remove(&handle.id);
            let entry = self.lock().live.remove(&handle.id);
            let Some(entry) = entry else {
                // Already gone: idempotent.
                self.note(format!("stop_and_remove:{}", handle.id));
                return Ok(());
            };
            entry.running.stop();
            // The chain as the box left it (R5: `hosting.purge` last), read
            // before the files go.
            let (event_types, chain_length) = Self::chain_summary(&entry.running.state);
            if remove_volume {
                // Let the aborted tasks unwind before the directory goes.
                tokio::time::sleep(Duration::from_millis(50)).await;
                std::fs::remove_dir_all(&entry.dir).map_err(|e| RuntimeError::Runtime(format!("remove {}: {e}", entry.dir.display())))?;
            }
            let mut g = self.lock();
            g.removed.insert(
                entry.name.clone(),
                Tombstone { name: entry.name.clone(), dir: entry.dir.clone(), volume_removed: remove_volume, event_types, chain_length },
            );
            g.journal.push(format!("stop_and_remove:{}", entry.name));
            Ok(())
        })
    }
}
