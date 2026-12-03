//! md-acceptance — the cucumber-rs 0.23 acceptance suite of MineDefender
//! Phase 1 (BRIEF "Acceptance"; R29, R30, R84: every service runs in-process
//! as a simulator on an ephemeral loopback port, one fresh world per
//! scenario). The step definitions live in `tests/acceptance.rs`; this
//! library is the harness they drive:
//!
//! * [`world`] — the cucumber `World`: services started lazily by their
//!   `Given a running …` step, the last response, the simulated boxes.
//! * [`services`] — the in-process mailbox (I19), Layer-1 (I14/I15/I10/I8),
//!   inference simulator (I4) and Tier 0 box, each on `127.0.0.1:0`.
//! * [`simbox`] — a box the suite simulates itself for the layer1 features:
//!   identity, mailbox session, envelope builders (R27).
//! * [`proxy_client`] — the local origin server and raw proxy clients.
//! * [`log`] — the captured log every in-process service writes to.
//! * [`inprocess`] — increment 2 (R116): the hosting controller's
//!   `ContainerRuntime` that starts a real `md-localdefender` in-process
//!   per customer container, with its own data directory.
//! * [`site_standin`] — increment 3: the stand-in of a customer's private
//!   site container (`contracts/site/README.md` §3, §4) over the real box.
//! * [`hosted`] — increment 2: the payments simulator, the hosting
//!   controller and the portal in-process, the customers' browser and the
//!   HTML scrapers.

pub mod hosted;
pub mod inprocess;
pub mod log;
pub mod proxy_client;
pub mod services;
pub mod simbox;
pub mod site_standin;
pub mod world;

pub use world::AcceptanceWorld;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `$S`, the Phase 1 build root, resolved from this crate's manifest
/// directory (`$S/crates/md-acceptance`) so the suite runs from any cwd.
pub fn build_root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = here.join("..").join("..");
    root.canonicalize().unwrap_or(root)
}

/// `$S/features`, the feature files (ten of increment 1, three of increment 2, two of increment 3).
pub fn features_dir() -> PathBuf {
    build_root().join("features")
}

/// `$S/tmp/acceptance`, the per-scenario data directories (never `/tmp`).
pub fn acceptance_tmp_dir() -> PathBuf {
    build_root().join("tmp").join("acceptance")
}

/// Remove what an earlier run may have left under [`acceptance_tmp_dir`]
/// and recreate it empty.
pub fn reset_tmp_dir() -> std::io::Result<()> {
    let dir = acceptance_tmp_dir();
    match std::fs::remove_dir_all(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    std::fs::create_dir_all(&dir)
}

/// How often a "within N seconds" step re-checks its condition.
pub const POLL_INTERVAL: Duration = Duration::from_millis(100);

/// A polling deadline for the "within N seconds" steps: [`Deadline::tick`]
/// sleeps one [`POLL_INTERVAL`] and reports whether time is left.
#[derive(Clone, Copy, Debug)]
pub struct Deadline {
    until: Instant,
}

impl Deadline {
    /// A deadline `n` seconds from now.
    pub fn secs(n: u64) -> Self {
        Self { until: Instant::now() + Duration::from_secs(n) }
    }

    /// True while the deadline has not passed.
    pub fn alive(&self) -> bool {
        Instant::now() < self.until
    }

    /// Sleep one poll interval; `false` once the deadline has passed (the
    /// caller then fails with its own message).
    pub async fn tick(&self) -> bool {
        if !self.alive() {
            return false;
        }
        tokio::time::sleep(POLL_INTERVAL).await;
        true
    }
}

/// True when `needle` occurs anywhere in `hay` (bytes, not UTF-8).
pub fn bytes_contain(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Run CPU-bound or blocking work (PQ key generation, sealing, signing,
/// verification, SQLite opens) on tokio's blocking pool. cucumber drives
/// every scenario on one task, so synchronous work inside a step would
/// stall every other scenario and blow the short cadences (2 s token TTL,
/// 2 s anchor interval) the features rely on.
pub async fn offload<T, F>(f: F) -> anyhow::Result<T>
where
    F: FnOnce() -> anyhow::Result<T> + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(f).await.map_err(|e| anyhow::anyhow!("blocking task failed: {e}"))?
}
