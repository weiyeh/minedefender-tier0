//! Configuration of `md-hosting` from the `MD_*` environment (BRIEF2 §4,
//! R116: the hosting controller of TOPOLOGY §1 `hosting`, "one container per
//! Tier 0 customer"). Every variable is a field with a default so the tests
//! and the acceptance suite construct a [`Config`] without touching the
//! environment.

use std::path::PathBuf;

/// Default `MD_PROXY_PORT_RANGE`: the host ports published for customers'
/// proxies (A-14: the hosted proxy is reachable from the internet, so each
/// customer gets a port and per-customer credentials).
pub const DEFAULT_PORT_RANGE: (u16, u16) = (20000, 20999);

/// Which [`crate::runtime::ContainerRuntime`] the binary starts with
/// (`MD_RUNTIME`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeKind {
    /// `docker`: bollard over the unix socket (A-3: Docker stands in for the
    /// LXC host, C24).
    Docker,
    /// `fake`: the in-memory [`crate::runtime::FakeRuntime`] (tests, the
    /// in-process acceptance suite, a daemon-less development host).
    Fake,
}

impl RuntimeKind {
    /// Parse `docker` | `fake` (case-insensitive); anything else is `None`.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "docker" => Some(Self::Docker),
            "fake" => Some(Self::Fake),
            _ => None,
        }
    }

    /// The `MD_RUNTIME` spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Docker => "docker",
            Self::Fake => "fake",
        }
    }
}

/// Every environment variable of the service as a field, with defaults.
///
/// | variable | default | meaning |
/// |---|---|---|
/// | `MD_BIND` | `0.0.0.0:8104` | listen address |
/// | `MD_DATA_DIR` | `/data` | holds `hosting.db` |
/// | `MD_HOSTING_TOKEN` | *(empty)* | bearer token the portal presents (empty = closed) |
/// | `MD_MAILBOX_URL` | `http://mailbox:8100` | the I19 mailbox service |
/// | `MD_MAILBOX_ADMIN_TOKEN` | *(empty)* | bearer for the mailbox's `POST /v1/admin/setup-codes` (its `MD_ADMIN_TOKEN`) |
/// | `MD_DOCKER_SOCKET` | `/var/run/docker.sock` | the daemon socket (`MD_RUNTIME=docker`) |
/// | `MD_LOCALDEFENDER_IMAGE` | `minedefender/md-localdefender:phase1` | the customer container image |
/// | `MD_NETWORK` | `minedefender-phase1_default` | the compose network customer containers join |
/// | `MD_PUBLIC_HOST` | `localhost` | what customers put in their proxy settings |
/// | `MD_PROXY_PORT_RANGE` | `20000-20999` | host ports published for the proxies, lowest free first |
/// | `MD_INFERENCE_URL` | `http://inference-sim:8102` | handed to every container (I4) |
/// | `MD_CONTAINER_ENV_EXTRA` | *(empty)* | `K=V,K=V` appended to every container's environment |
/// | `MD_RUNTIME` | `docker` | `docker` or `fake` |
/// | `MD_SITE_ENABLED` | `true` (from the environment; `false` in [`Config::default`]) | create the customer's site container (`contracts/site/README.md`) |
/// | `MD_SITE_IMAGE` | `minedefender/md-site:phase1` | the site image |
/// | `MD_MAX_CUSTOMERS` | size of the port range | refuse a new customer at this many non-purged customers (`409 at_capacity`) |
/// | `MD_WARN_CUSTOMERS` | 80 % of the maximum, rounded down | log a warning from this many customers on |
/// | `MD_CUSTOMER_MEMORY_MB`, `MD_CUSTOMER_CPUS` | unset (no limit) | limits of each box container |
/// | `MD_SITE_MEMORY_MB`, `MD_SITE_CPUS` | unset (no limit) | limits of each site container |
///
/// An empty `MD_HOSTING_TOKEN` means the API is closed: every request but
/// `/healthz` is refused with 401 (the service never falls back to an open
/// endpoint).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `MD_BIND`.
    pub bind: String,
    /// `MD_DATA_DIR`.
    pub data_dir: PathBuf,
    /// `MD_HOSTING_TOKEN`.
    pub hosting_token: String,
    /// `MD_MAILBOX_URL` (no trailing slash needed).
    pub mailbox_url: String,
    /// `MD_MAILBOX_ADMIN_TOKEN`.
    pub mailbox_admin_token: String,
    /// `MD_DOCKER_SOCKET`.
    pub docker_socket: String,
    /// `MD_LOCALDEFENDER_IMAGE`.
    pub localdefender_image: String,
    /// `MD_NETWORK`.
    pub network: String,
    /// `MD_PUBLIC_HOST`.
    pub public_host: String,
    /// `MD_PROXY_PORT_RANGE` as `(low, high)`, inclusive.
    pub proxy_port_range: (u16, u16),
    /// `MD_INFERENCE_URL`.
    pub inference_url: String,
    /// `MD_CONTAINER_ENV_EXTRA`, parsed.
    pub container_env_extra: Vec<(String, String)>,
    /// `MD_RUNTIME`.
    pub runtime: RuntimeKind,
    /// `MD_SITE_ENABLED`. [`Config::from_env`] defaults to `true`;
    /// [`Config::default`] is `false` so a caller that builds a `Config` from
    /// the defaults (tests, the in-process acceptance suite) keeps the
    /// one-container behaviour it had before the site existed.
    pub site_enabled: bool,
    /// `MD_SITE_IMAGE`.
    pub site_image: String,
    /// `MD_MAX_CUSTOMERS`; `None` = the size of the proxy port range.
    pub max_customers: Option<u32>,
    /// `MD_WARN_CUSTOMERS`; `None` = 80 % of the maximum, rounded down.
    pub warn_customers: Option<u32>,
    /// `MD_CUSTOMER_MEMORY_MB` (box container); `None` = no limit.
    pub customer_memory_mb: Option<u64>,
    /// `MD_CUSTOMER_CPUS` (box container) in billionths of a CPU; `None` = no limit.
    pub customer_nano_cpus: Option<u64>,
    /// `MD_SITE_MEMORY_MB` (site container); `None` = no limit.
    pub site_memory_mb: Option<u64>,
    /// `MD_SITE_CPUS` (site container) in billionths of a CPU; `None` = no limit.
    pub site_nano_cpus: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8104".to_owned(),
            data_dir: PathBuf::from("/data"),
            hosting_token: String::new(),
            mailbox_url: "http://mailbox:8100".to_owned(),
            mailbox_admin_token: String::new(),
            docker_socket: "/var/run/docker.sock".to_owned(),
            localdefender_image: "minedefender/md-localdefender:phase1".to_owned(),
            network: "minedefender-phase1_default".to_owned(),
            public_host: "localhost".to_owned(),
            proxy_port_range: DEFAULT_PORT_RANGE,
            inference_url: "http://inference-sim:8102".to_owned(),
            container_env_extra: Vec::new(),
            runtime: RuntimeKind::Docker,
            site_enabled: false,
            site_image: DEFAULT_SITE_IMAGE.to_owned(),
            max_customers: None,
            warn_customers: None,
            customer_memory_mb: None,
            customer_nano_cpus: None,
            site_memory_mb: None,
            site_nano_cpus: None,
        }
    }
}

impl Config {
    /// Read the configuration from the `MD_*` environment, falling back to
    /// the defaults. A malformed port range or runtime keeps its default.
    pub fn from_env() -> Self {
        let d = Self::default();
        Self {
            bind: std::env::var("MD_BIND").unwrap_or(d.bind),
            data_dir: std::env::var("MD_DATA_DIR")
                .map(PathBuf::from)
                .unwrap_or(d.data_dir),
            hosting_token: std::env::var("MD_HOSTING_TOKEN").unwrap_or(d.hosting_token),
            mailbox_url: std::env::var("MD_MAILBOX_URL").unwrap_or(d.mailbox_url),
            mailbox_admin_token: std::env::var("MD_MAILBOX_ADMIN_TOKEN")
                .unwrap_or(d.mailbox_admin_token),
            docker_socket: std::env::var("MD_DOCKER_SOCKET").unwrap_or(d.docker_socket),
            localdefender_image: std::env::var("MD_LOCALDEFENDER_IMAGE")
                .unwrap_or(d.localdefender_image),
            network: std::env::var("MD_NETWORK").unwrap_or(d.network),
            public_host: std::env::var("MD_PUBLIC_HOST").unwrap_or(d.public_host),
            proxy_port_range: std::env::var("MD_PROXY_PORT_RANGE")
                .ok()
                .and_then(|s| parse_port_range(&s))
                .unwrap_or(d.proxy_port_range),
            inference_url: std::env::var("MD_INFERENCE_URL").unwrap_or(d.inference_url),
            container_env_extra: std::env::var("MD_CONTAINER_ENV_EXTRA")
                .map(|s| parse_env_extra(&s))
                .unwrap_or(d.container_env_extra),
            runtime: std::env::var("MD_RUNTIME")
                .ok()
                .and_then(|s| RuntimeKind::parse(&s))
                .unwrap_or(d.runtime),
            site_enabled: std::env::var("MD_SITE_ENABLED")
                .ok()
                .and_then(|s| parse_bool(&s))
                .unwrap_or(true),
            site_image: std::env::var("MD_SITE_IMAGE").unwrap_or(d.site_image),
            max_customers: env_parse("MD_MAX_CUSTOMERS"),
            warn_customers: env_parse("MD_WARN_CUSTOMERS"),
            customer_memory_mb: env_parse("MD_CUSTOMER_MEMORY_MB"),
            customer_nano_cpus: env_cpus("MD_CUSTOMER_CPUS"),
            site_memory_mb: env_parse("MD_SITE_MEMORY_MB"),
            site_nano_cpus: env_cpus("MD_SITE_CPUS"),
        }
    }

    /// The customer count at which a new customer is refused: `MD_MAX_CUSTOMERS`,
    /// else the size of the proxy port range.
    pub fn max_customers(&self) -> u32 {
        self.max_customers.unwrap_or_else(|| {
            u32::from(self.proxy_port_range.1)
                .saturating_sub(u32::from(self.proxy_port_range.0))
                .saturating_add(1)
        })
    }

    /// The customer count from which provisioning logs a warning:
    /// `MD_WARN_CUSTOMERS`, else 80 % of [`Config::max_customers`], rounded down.
    pub fn warn_customers(&self) -> u32 {
        self.warn_customers
            .unwrap_or_else(|| (u64::from(self.max_customers()) * 80 / 100) as u32)
    }

    /// `$MD_DATA_DIR/hosting.db`.
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("hosting.db")
    }
}

/// Default `MD_SITE_IMAGE`.
pub const DEFAULT_SITE_IMAGE: &str = "minedefender/md-site:phase1";

/// `true`/`false` (also `1`/`0`, `yes`/`no`, `on`/`off`), case-insensitive.
pub fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// A CPU count such as `0.5` or `2` as billionths of a CPU (Docker's
/// `NanoCpus`); `None` when malformed, zero or not finite.
pub fn parse_cpus(s: &str) -> Option<u64> {
    let v: f64 = s.trim().parse().ok()?;
    if !v.is_finite() || v <= 0.0 || v > 4096.0 {
        return None;
    }
    Some((v * 1_000_000_000.0).round() as u64)
}

fn env_parse<T: std::str::FromStr>(key: &str) -> Option<T> {
    std::env::var(key).ok().and_then(|s| s.trim().parse().ok())
}

fn env_cpus(key: &str) -> Option<u64> {
    std::env::var(key).ok().and_then(|s| parse_cpus(&s))
}

/// Parse `low-high` (both inclusive, `1 ≤ low ≤ high`); `None` otherwise.
pub fn parse_port_range(s: &str) -> Option<(u16, u16)> {
    let (lo, hi) = s.trim().split_once('-')?;
    let lo: u16 = lo.trim().parse().ok()?;
    let hi: u16 = hi.trim().parse().ok()?;
    if lo == 0 || lo > hi {
        return None;
    }
    Some((lo, hi))
}

/// Parse `K=V,K=V` into pairs; entries without `=` or with an empty key are
/// skipped, whitespace around keys and values is trimmed.
pub fn parse_env_extra(s: &str) -> Vec<(String, String)> {
    s.split(',')
        .filter_map(|item| {
            let (k, v) = item.split_once('=')?;
            let k = k.trim();
            if k.is_empty() {
                return None;
            }
            Some((k.to_owned(), v.trim().to_owned()))
        })
        .collect()
}
