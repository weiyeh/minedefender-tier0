//! The container runtime behind the hosting controller (BRIEF2 §4; R116
//! "one container per customer, with its own volume").
//!
//! The service logic talks to containers only through the small
//! [`ContainerRuntime`] trait, so that the tests and the in-process
//! acceptance suite run against [`FakeRuntime`] while the binary runs
//! [`crate::docker::DockerRuntime`] (A-3: Docker stands in for the LXC host,
//! C24). The trait is object-safe (`Arc<dyn ContainerRuntime>`), hence the
//! boxed futures, as in `md-layer1`'s `MailboxClient`.
//!
//! R24: the runtime moves containers; it never reads what is inside them.
//! A [`ContainerSpec`] carries the container's secrets in `env` (setup code,
//! management token, proxy credentials), so its `Debug` prints the keys only.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// A boxed, sendable future: the trait is object-safe so the service holds
/// `Arc<dyn ContainerRuntime>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The port the device software's proxy listens on inside the container
/// (`MD_PROXY_BIND=0.0.0.0:3128`, README-PHASE1 service map).
pub const CONTAINER_PROXY_PORT: u16 = 3128;
/// The port of the management API inside the container (`MD_MGMT_BIND`,
/// R85: LAN-only — here the LAN is the compose network, so the hosting
/// container's own address passes the box's CIDR guard).
pub const CONTAINER_MGMT_PORT: u16 = 8080;
/// Where the customer's volume is mounted (`MD_DATA_DIR`).
pub const CONTAINER_VOLUME_MOUNT: &str = "/data";

/// Typed errors of a container runtime.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    /// The daemon refused or could not be reached. The text never carries a
    /// token or a code: the runtime only ever formats daemon errors and
    /// container names.
    #[error("container runtime: {0}")]
    Runtime(String),
    /// The spec cannot be expressed to this runtime.
    #[error("container spec: {0}")]
    Spec(String),
}

/// What the hosting controller asks a runtime to create (BRIEF2 §4).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerSpec {
    /// Container name, `md-customer-<id>`.
    pub name: String,
    /// Image, `MD_LOCALDEFENDER_IMAGE`.
    pub image: String,
    /// Network to join, `MD_NETWORK`.
    pub network: String,
    /// Environment as `(key, value)` pairs, in order.
    pub env: Vec<(String, String)>,
    /// The customer's own volume, `md-customer-<id>-data` (R116).
    pub volume_name: String,
    /// Mount point of the volume inside the container (`/data`).
    pub volume_mount: String,
    /// `(host_port, container_port)` pairs to publish.
    pub published: Vec<(u16, u16)>,
    /// Memory limit in bytes; `None` = no limit.
    #[serde(default)]
    pub memory_bytes: Option<u64>,
    /// CPU limit in billionths of a CPU; `None` = no limit.
    #[serde(default)]
    pub nano_cpus: Option<u64>,
    /// The port the container's HTTP API listens on, for the handle's
    /// `mgmt_base_url`; `None` = [`CONTAINER_MGMT_PORT`].
    #[serde(default)]
    pub internal_port: Option<u16>,
}

impl ContainerSpec {
    /// [`internal_port`](Self::internal_port) or [`CONTAINER_MGMT_PORT`].
    pub fn api_port(&self) -> u16 {
        self.internal_port.unwrap_or(CONTAINER_MGMT_PORT)
    }

    /// The value of environment variable `key`, if set.
    pub fn env_value(&self, key: &str) -> Option<&str> {
        self.env
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// Hard rule 4: the env carries the setup code, the management token and
/// the proxy password, so `Debug` prints the keys only.
impl fmt::Debug for ContainerSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContainerSpec")
            .field("name", &self.name)
            .field("image", &self.image)
            .field("network", &self.network)
            .field(
                "env_keys",
                &self.env.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
            )
            .field("volume_name", &self.volume_name)
            .field("volume_mount", &self.volume_mount)
            .field("published", &self.published)
            .field("memory_bytes", &self.memory_bytes)
            .field("nano_cpus", &self.nano_cpus)
            .field("internal_port", &self.internal_port)
            .finish()
    }
}

/// What a runtime hands back for a started container; stored in
/// `customers.handle` as JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeHandle {
    /// The runtime's identifier of the container.
    pub id: String,
    /// Base URL of the container's management API as reachable from the
    /// hosting controller, e.g. `http://md-customer-<id>:8080`. With the
    /// fake runtime, tests point it at an in-process fake box.
    pub mgmt_base_url: String,
}

/// The runtime's view of a container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerStatus {
    /// Created or starting; not yet running.
    Creating,
    /// Running, health not (yet) confirmed.
    Running,
    /// Running and the image's healthcheck passes.
    Healthy,
    /// Exited, dead or paused.
    Stopped,
    /// The runtime does not know the container (never created or removed).
    Missing,
}

impl ContainerStatus {
    /// The wire spelling (`creating` | `running` | `healthy` | `stopped` | `missing`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Creating => "creating",
            Self::Running => "running",
            Self::Healthy => "healthy",
            Self::Stopped => "stopped",
            Self::Missing => "missing",
        }
    }
}

/// What the hosting controller needs from a container runtime (BRIEF2 §4).
///
/// Implementations: [`crate::docker::DockerRuntime`] (bollard over the unix
/// socket; compiles here, needs a daemon to run) and [`FakeRuntime`]
/// (in-memory).
pub trait ContainerRuntime: Send + Sync + 'static {
    /// Create the volume and the container from `spec` and start it.
    fn create_and_start(
        &self,
        spec: ContainerSpec,
    ) -> BoxFuture<'_, Result<RuntimeHandle, RuntimeError>>;
    /// The container's current status (`Missing` when the runtime no longer
    /// knows it).
    fn status(&self, handle: RuntimeHandle)
        -> BoxFuture<'_, Result<ContainerStatus, RuntimeError>>;
    /// Stop and remove the container; with `remove_volume`, its volume too
    /// (R5: after a migration the hosted copy is purged). Idempotent: a
    /// container or volume that is already gone is not an error.
    fn stop_and_remove(
        &self,
        handle: RuntimeHandle,
        remove_volume: bool,
    ) -> BoxFuture<'_, Result<(), RuntimeError>>;
}

/// A shared, ordered log of runtime (and, in tests, box) events: the fake
/// runtime appends `runtime.create_and_start:<name>` and
/// `runtime.stop_and_remove:<name>` so a test can prove the purge order
/// (box purge before container removal, R5).
pub type Journal = Arc<Mutex<Vec<String>>>;

#[derive(Debug)]
struct FakeContainer {
    spec: ContainerSpec,
    polls: u32,
    removed: bool,
    volume_removed: bool,
}

#[derive(Debug, Default)]
struct FakeInner {
    /// Containers by handle id.
    containers: HashMap<String, FakeContainer>,
    /// Container name → handle id.
    ids_by_name: HashMap<String, String>,
    next_id: u64,
    default_mgmt_base_url: Option<String>,
    queued_mgmt_base_urls: VecDeque<String>,
    mgmt_base_url_by_name: HashMap<String, String>,
    fail_next_create: Option<String>,
    /// Name suffixes whose creation fails (nothing is recorded).
    fail_create_for: HashMap<String, String>,
    /// Name suffixes that are recorded (container and volume exist) and
    /// then fail to start.
    fail_start_for: HashMap<String, String>,
    create_delay_ms: u64,
    fail_next_remove: Option<String>,
}

/// An in-memory runtime for tests and the in-process acceptance suite.
///
/// * records every [`ContainerSpec`] it was asked to create;
/// * a container's status progresses `creating → running → healthy` on
///   successive [`ContainerRuntime::status`] calls, and is `missing` once
///   removed or when the handle is unknown;
/// * the handle's `mgmt_base_url` comes from, in order of precedence,
///   [`set_mgmt_base_url_for`](Self::set_mgmt_base_url_for) (by container
///   name), [`push_mgmt_base_url`](Self::push_mgmt_base_url) (a queue
///   consumed one per creation), [`set_default_mgmt_base_url`](Self::set_default_mgmt_base_url),
///   else `http://<name>:8080` — so a test points a customer at an
///   in-process fake box.
#[derive(Debug)]
pub struct FakeRuntime {
    inner: Mutex<FakeInner>,
    journal: Journal,
}

impl Default for FakeRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeRuntime {
    /// An empty runtime with its own journal.
    pub fn new() -> Self {
        Self::with_journal(Arc::new(Mutex::new(Vec::new())))
    }

    /// An empty runtime appending to a shared `journal`.
    pub fn with_journal(journal: Journal) -> Self {
        Self {
            inner: Mutex::new(FakeInner::default()),
            journal,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn note(&self, entry: String) {
        self.journal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(entry);
    }

    /// The shared journal.
    pub fn journal(&self) -> Journal {
        self.journal.clone()
    }

    /// A copy of the journal's entries, oldest first.
    pub fn journal_entries(&self) -> Vec<String> {
        self.journal
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Every spec ever created, in creation order (removed ones included).
    pub fn specs(&self) -> Vec<ContainerSpec> {
        let g = self.lock();
        let mut v: Vec<(u64, ContainerSpec)> = g
            .containers
            .iter()
            .map(|(id, c)| {
                let n = id
                    .strip_prefix("fake-")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                (n, c.spec.clone())
            })
            .collect();
        v.sort_by_key(|(n, _)| *n);
        v.into_iter().map(|(_, s)| s).collect()
    }

    /// The spec of the container named `name`, if it was ever created.
    pub fn spec_for(&self, name: &str) -> Option<ContainerSpec> {
        let g = self.lock();
        let id = g.ids_by_name.get(name)?;
        g.containers.get(id).map(|c| c.spec.clone())
    }

    /// Containers created and not yet removed.
    pub fn live_containers(&self) -> usize {
        self.lock()
            .containers
            .values()
            .filter(|c| !c.removed)
            .count()
    }

    /// True when the container named `name` was created and then removed.
    pub fn is_removed(&self, name: &str) -> bool {
        let g = self.lock();
        g.ids_by_name
            .get(name)
            .and_then(|id| g.containers.get(id))
            .map(|c| c.removed)
            .unwrap_or(false)
    }

    /// True when the volume of the container named `name` was removed.
    pub fn volume_removed(&self, name: &str) -> bool {
        let g = self.lock();
        g.ids_by_name
            .get(name)
            .and_then(|id| g.containers.get(id))
            .map(|c| c.volume_removed)
            .unwrap_or(false)
    }

    /// `mgmt_base_url` for every container created from now on that has no
    /// more specific setting.
    pub fn set_default_mgmt_base_url(&self, url: &str) {
        self.lock().default_mgmt_base_url = Some(url.trim_end_matches('/').to_owned());
    }

    /// Queue a `mgmt_base_url` for the next creation (one per call, FIFO):
    /// push the fake box of customer A, provision A, push B's, provision B.
    pub fn push_mgmt_base_url(&self, url: &str) {
        self.lock()
            .queued_mgmt_base_urls
            .push_back(url.trim_end_matches('/').to_owned());
    }

    /// `mgmt_base_url` for the container named `name` (takes precedence).
    pub fn set_mgmt_base_url_for(&self, name: &str, url: &str) {
        self.lock()
            .mgmt_base_url_by_name
            .insert(name.to_owned(), url.trim_end_matches('/').to_owned());
    }

    /// Make the next `create_and_start` fail with `message`.
    pub fn fail_next_create(&self, message: &str) {
        self.lock().fail_next_create = Some(message.to_owned());
    }

    /// Make the creation of every container whose name ends with `suffix`
    /// (e.g. `-site`) fail; nothing is recorded. Persists until
    /// [`clear_failures`](Self::clear_failures).
    pub fn fail_create_for(&self, suffix: &str, message: &str) {
        self.lock()
            .fail_create_for
            .insert(suffix.to_owned(), message.to_owned());
    }

    /// Make every container whose name ends with `suffix` be created (with
    /// its volume) and then fail to start, as the daemon does when `start` is
    /// refused. Persists until [`clear_failures`](Self::clear_failures).
    pub fn fail_start_for(&self, suffix: &str, message: &str) {
        self.lock()
            .fail_start_for
            .insert(suffix.to_owned(), message.to_owned());
    }

    /// Forget every injected failure.
    pub fn clear_failures(&self) {
        let mut g = self.lock();
        g.fail_create_for.clear();
        g.fail_start_for.clear();
        g.fail_next_create = None;
        g.fail_next_remove = None;
    }

    /// Make every `create_and_start` wait `ms` milliseconds before it acts
    /// (to widen a race window in a test).
    pub fn set_create_delay_ms(&self, ms: u64) {
        self.lock().create_delay_ms = ms;
    }

    /// Containers that exist and have not been removed, by name.
    pub fn live_container_names(&self) -> Vec<String> {
        let g = self.lock();
        let mut v: Vec<String> = g
            .containers
            .values()
            .filter(|c| !c.removed)
            .map(|c| c.spec.name.clone())
            .collect();
        v.sort();
        v
    }

    /// Volumes that exist and have not been removed, by name.
    pub fn live_volume_names(&self) -> Vec<String> {
        let g = self.lock();
        let mut v: Vec<String> = g
            .containers
            .values()
            .filter(|c| !c.volume_removed)
            .map(|c| c.spec.volume_name.clone())
            .collect();
        v.sort();
        v
    }

    /// Make the next `stop_and_remove` fail with `message`.
    pub fn fail_next_remove(&self, message: &str) {
        self.lock().fail_next_remove = Some(message.to_owned());
    }
}

impl ContainerRuntime for FakeRuntime {
    fn create_and_start(
        &self,
        spec: ContainerSpec,
    ) -> BoxFuture<'_, Result<RuntimeHandle, RuntimeError>> {
        Box::pin(async move {
            let delay = self.lock().create_delay_ms;
            if delay > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            }
            let handle = {
                let mut g = self.lock();
                if let Some(msg) = g.fail_next_create.take() {
                    return Err(RuntimeError::Runtime(msg));
                }
                if let Some(msg) = g
                    .fail_create_for
                    .iter()
                    .find(|(suffix, _)| spec.name.ends_with(suffix.as_str()))
                    .map(|(_, m)| m.clone())
                {
                    return Err(RuntimeError::Runtime(msg));
                }
                let in_use = g
                    .ids_by_name
                    .get(&spec.name)
                    .and_then(|id| g.containers.get(id))
                    .is_some_and(|c| !c.removed);
                if in_use {
                    return Err(RuntimeError::Runtime(format!(
                        "container name already in use: {}",
                        spec.name
                    )));
                }
                g.next_id += 1;
                let id = format!("fake-{}", g.next_id);
                let mgmt_base_url = g
                    .mgmt_base_url_by_name
                    .get(&spec.name)
                    .cloned()
                    .or_else(|| g.queued_mgmt_base_urls.pop_front())
                    .or_else(|| g.default_mgmt_base_url.clone())
                    .unwrap_or_else(|| format!("http://{}:{}", spec.name, spec.api_port()));
                let start_failure = g
                    .fail_start_for
                    .iter()
                    .find(|(suffix, _)| spec.name.ends_with(suffix.as_str()))
                    .map(|(_, m)| m.clone());
                g.ids_by_name.insert(spec.name.clone(), id.clone());
                let name = spec.name.clone();
                g.containers.insert(
                    id.clone(),
                    FakeContainer {
                        spec,
                        polls: 0,
                        removed: false,
                        volume_removed: false,
                    },
                );
                drop(g);
                self.note(format!("runtime.create_and_start:{name}"));
                if let Some(msg) = start_failure {
                    return Err(RuntimeError::Runtime(msg));
                }
                RuntimeHandle { id, mgmt_base_url }
            };
            Ok(handle)
        })
    }

    fn status(
        &self,
        handle: RuntimeHandle,
    ) -> BoxFuture<'_, Result<ContainerStatus, RuntimeError>> {
        Box::pin(async move {
            let mut g = self.lock();
            let Some(c) = g.containers.get_mut(&handle.id) else {
                return Ok(ContainerStatus::Missing);
            };
            if c.removed {
                return Ok(ContainerStatus::Missing);
            }
            c.polls += 1;
            Ok(match c.polls {
                1 => ContainerStatus::Creating,
                2 => ContainerStatus::Running,
                _ => ContainerStatus::Healthy,
            })
        })
    }

    fn stop_and_remove(
        &self,
        handle: RuntimeHandle,
        remove_volume: bool,
    ) -> BoxFuture<'_, Result<(), RuntimeError>> {
        Box::pin(async move {
            let name = {
                let mut g = self.lock();
                if let Some(msg) = g.fail_next_remove.take() {
                    return Err(RuntimeError::Runtime(msg));
                }
                // A handle that is not an id may be a container name (the
                // clean-up of a creation that failed halfway has no handle).
                let id = if g.containers.contains_key(&handle.id) {
                    handle.id.clone()
                } else {
                    g.ids_by_name
                        .get(&handle.id)
                        .cloned()
                        .unwrap_or_else(|| handle.id.clone())
                };
                match g.containers.get_mut(&id) {
                    Some(c) => {
                        c.removed = true;
                        if remove_volume {
                            c.volume_removed = true;
                        }
                        c.spec.name.clone()
                    }
                    // Already gone: idempotent.
                    None => handle.id.clone(),
                }
            };
            self.note(format!("runtime.stop_and_remove:{name}"));
            Ok(())
        })
    }
}
