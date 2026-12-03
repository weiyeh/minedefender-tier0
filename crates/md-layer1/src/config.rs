//! Configuration of `md-layer1` from the `MD_*` environment (BRIEF "Layer-1
//! spine"). Every variable is a field with a default so the acceptance suite
//! can construct a [`Config`] without touching the environment.

use std::path::PathBuf;

/// Every environment variable of the service as a field, with defaults.
///
/// | variable | default | meaning |
/// |---|---|---|
/// | `MD_BIND` | `0.0.0.0:8101` | listen address |
/// | `MD_DATA_DIR` | `/data` | holds `layer1.db` |
/// | `MD_MAILBOX_URL` | `http://mailbox:8100` | the I19 mailbox service |
/// | `MD_LAYER1_TOKEN` | *(empty)* | service token for the mailbox's layer1 side and for `/internal/*` |
/// | `MD_LAYER2_TOKEN` | *(empty)* | bearer token of the Layer-2-facing `/v2/*` side (I14 `layer2Token`) |
/// | `MD_LAYER1_KEYS_PATH` | `$MD_DATA_DIR/layer1_keys.json` | Layer-1 keypair shared with the mailbox (R68, A-4) |
/// | `MD_POLL_INTERVAL_MS` | `1000` | poller cadence |
/// | `MD_PICKUP_LIMIT` | `100` | `GET /v1/layer1/pickup?limit=` |
///
/// An empty token means that side is closed: every request to it is refused
/// with 401 (the service never falls back to an open endpoint).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// `MD_BIND`.
    pub bind: String,
    /// `MD_DATA_DIR`.
    pub data_dir: PathBuf,
    /// `MD_MAILBOX_URL` (no trailing slash needed).
    pub mailbox_url: String,
    /// `MD_LAYER1_TOKEN`.
    pub layer1_token: String,
    /// `MD_LAYER2_TOKEN`.
    pub layer2_token: String,
    /// `MD_LAYER1_KEYS_PATH`.
    pub layer1_keys_path: PathBuf,
    /// `MD_POLL_INTERVAL_MS`.
    pub poll_interval_ms: u64,
    /// `MD_PICKUP_LIMIT`.
    pub pickup_limit: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8101".to_owned(),
            data_dir: PathBuf::from("/data"),
            mailbox_url: "http://mailbox:8100".to_owned(),
            layer1_token: String::new(),
            layer2_token: String::new(),
            layer1_keys_path: PathBuf::from("/data/layer1_keys.json"),
            poll_interval_ms: 1000,
            pickup_limit: 100,
        }
    }
}

impl Config {
    /// Read the configuration from the `MD_*` environment, falling back to
    /// the defaults. A malformed number keeps its default.
    pub fn from_env() -> Self {
        let d = Self::default();
        let data_dir = std::env::var("MD_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or(d.data_dir);
        let layer1_keys_path = std::env::var("MD_LAYER1_KEYS_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| data_dir.join("layer1_keys.json"));
        Self {
            bind: std::env::var("MD_BIND").unwrap_or(d.bind),
            data_dir,
            mailbox_url: std::env::var("MD_MAILBOX_URL").unwrap_or(d.mailbox_url),
            layer1_token: std::env::var("MD_LAYER1_TOKEN").unwrap_or(d.layer1_token),
            layer2_token: std::env::var("MD_LAYER2_TOKEN").unwrap_or(d.layer2_token),
            layer1_keys_path,
            poll_interval_ms: env_parse("MD_POLL_INTERVAL_MS", d.poll_interval_ms),
            pickup_limit: env_parse("MD_PICKUP_LIMIT", d.pickup_limit),
        }
    }

    /// `$MD_DATA_DIR/layer1.db`.
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("layer1.db")
    }
}

fn env_parse<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}
