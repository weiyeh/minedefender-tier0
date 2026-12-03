//! Configuration of the Tier 0 device software: every `MD_*` environment
//! variable as a field, with the defaults of BRIEF "Tier 0 device software".
//!
//! R85: the management API answers only from the configured LAN CIDRs with
//! the bearer token (assumption A-7 stands in for Q90). R8: egress defaults
//! to deny. R46: anchoring cadence by growth (`MD_ANCHOR_EVERY_EVENTS`) and by
//! bounded interval (`MD_ANCHOR_MAX_INTERVAL_SECS`). R70 / A-5: the static
//! catalogue path. R67: token rotation period. R116 (increment 2): per-
//! customer proxy credentials `MD_PROXY_AUTH` (A-14, the hosted proxy is
//! reachable from the internet) and `MD_AWAIT_IMPORT` (a fresh LocalDefender
//! that waits for the migration bundle, R81).

use ipnet::IpNet;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// `MD_PROXY_AUTH=username:password`: the credentials every proxy request
/// must present as `Proxy-Authorization: Basic …` (A-14; R85 spirit: the
/// hosted proxy is reachable from the internet, so a stranger must not be
/// able to use it or pollute the switchboard). The password is shown only
/// once, to the customer who owns it (hard rule 4): `Debug` redacts it and
/// no log line carries it.
#[derive(Clone, PartialEq, Eq)]
pub struct ProxyCredentials {
    /// The user name.
    pub username: String,
    /// The password (never logged).
    pub password: String,
}

impl ProxyCredentials {
    /// `username:password` as the client encodes it (RFC 7617).
    pub fn userpass(&self) -> String {
        format!("{}:{}", self.username, self.password)
    }
}

impl std::fmt::Debug for ProxyCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyCredentials").field("username", &self.username).field("password", &"<redacted>").finish()
    }
}

impl FromStr for ProxyCredentials {
    type Err = ConfigError;

    /// Split at the first `:`; both halves must be non-empty.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || ConfigError::Invalid { var: "MD_PROXY_AUTH", reason: "expected username:password, both non-empty".into() };
        let (user, pass) = s.split_once(':').ok_or_else(invalid)?;
        if user.is_empty() || pass.is_empty() || user.chars().any(|c| c.is_control()) || pass.chars().any(|c| c.is_control()) {
            return Err(invalid());
        }
        Ok(Self { username: user.to_string(), password: pass.to_string() })
    }
}

/// Default `MD_MGMT_ALLOWED_CIDRS` (RFC 1918 ranges plus loopback, R85).
pub const DEFAULT_ALLOWED_CIDRS: &str = "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8";

/// Typed configuration errors.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A variable has a value that does not parse.
    #[error("{var}: {reason}")]
    Invalid {
        /// The environment variable.
        var: &'static str,
        /// Why it was refused.
        reason: String,
    },
    /// `MD_MGMT_TOKEN` is unset or empty.
    #[error("MD_MGMT_TOKEN must be set to a non-empty value (R85: the management API is authenticated)")]
    MissingToken,
}

/// `MD_EGRESS_DEFAULT`: what a class seen for the first time may do.
///
/// R8: the ruled default is `deny` — nothing leaves until the customer turns
/// `egress` on. `allow` is a deployment opt-out (assumption): a first-seen
/// class is created with `egress` already on; `capture` and
/// `refine_and_sell` stay off (R41, R1) and the notice is still raised (R40).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EgressDefault {
    /// R8: refuse until enabled.
    #[default]
    Deny,
    /// First-seen classes get `egress` on.
    Allow,
}

impl EgressDefault {
    /// The wire/config name.
    pub fn as_str(self) -> &'static str {
        match self {
            EgressDefault::Deny => "deny",
            EgressDefault::Allow => "allow",
        }
    }
}

impl FromStr for EgressDefault {
    type Err = ConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "deny" => Ok(EgressDefault::Deny),
            "allow" => Ok(EgressDefault::Allow),
            other => Err(ConfigError::Invalid { var: "MD_EGRESS_DEFAULT", reason: format!("expected deny|allow, got {other:?}") }),
        }
    }
}

/// `MD_SQLITE_SYNCHRONOUS`: the SQLite `synchronous` level of the three
/// file-backed stores after their WAL setup. `normal` (default) syncs at
/// checkpoints only; `off` is for test fixtures on hosts where an fsync costs
/// seconds; `full` syncs every commit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SqliteSync {
    /// No fsync at all (tests).
    Off,
    /// Sync at WAL checkpoints (default).
    #[default]
    Normal,
    /// Sync every commit.
    Full,
}

impl SqliteSync {
    /// The pragma value.
    pub fn as_str(self) -> &'static str {
        match self {
            SqliteSync::Off => "OFF",
            SqliteSync::Normal => "NORMAL",
            SqliteSync::Full => "FULL",
        }
    }

    /// The pragma statement handed to every store's `open_with_pragmas`.
    pub fn pragma(self) -> String {
        format!("PRAGMA synchronous = {};", self.as_str())
    }
}

impl FromStr for SqliteSync {
    type Err = ConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Ok(SqliteSync::Off),
            "normal" => Ok(SqliteSync::Normal),
            "full" => Ok(SqliteSync::Full),
            other => Err(ConfigError::Invalid { var: "MD_SQLITE_SYNCHRONOUS", reason: format!("expected off|normal|full, got {other:?}") }),
        }
    }
}

/// Every environment variable of the service as a field.
#[derive(Clone, Debug)]
pub struct Config {
    /// `MD_PROXY_BIND` (default `0.0.0.0:3128`).
    pub proxy_bind: String,
    /// `MD_MGMT_BIND` (default `0.0.0.0:8080`).
    pub mgmt_bind: String,
    /// `MD_MGMT_TOKEN`: bearer token of the management API (A-7).
    pub mgmt_token: String,
    /// `MD_MGMT_ALLOWED_CIDRS`: peers outside every range get 403 (R85).
    pub mgmt_allowed_cidrs: Vec<IpNet>,
    /// `MD_DATA_DIR` (default `/data`).
    pub data_dir: PathBuf,
    /// `MD_MAILBOX_URL` (default `http://mailbox:8100`).
    pub mailbox_url: String,
    /// `MD_SETUP_CODE`: the one-time mailbox setup code (A-4).
    pub setup_code: String,
    /// `MD_INFERENCE_URL` (default `http://inference-sim:8102`).
    pub inference_url: String,
    /// `MD_EGRESS_DEFAULT` (default `deny`, R8).
    pub egress_default: EgressDefault,
    /// `MD_CATALOGUE_PATH`; `None` uses the catalogue embedded in the crate.
    pub catalogue_path: Option<PathBuf>,
    /// `MD_LESSONS_PATH`; `None` uses the lessons embedded in the crate.
    pub lessons_path: Option<PathBuf>,
    /// `MD_ANCHOR_EVERY_EVENTS` (default 100, R46 growth cadence).
    pub anchor_every_events: u64,
    /// `MD_ANCHOR_MAX_INTERVAL_SECS` (default 900, R46 bounded interval).
    pub anchor_max_interval_secs: u64,
    /// `MD_LOCAL_ANCHOR_PATH`; `None` means `<data_dir>/local-anchors.jsonl`.
    pub local_anchor_path: Option<PathBuf>,
    /// `MD_TELEMETRY_INTERVAL_SECS` (default 60, I8).
    pub telemetry_interval_secs: u64,
    /// `MD_TOKEN_ROTATE_SECS` (default 1800, R67).
    pub token_rotate_secs: u64,
    /// `MD_RETRY_INTERVAL_MS` (default 1000): cadence of the background
    /// retry loops (outbox flush, anchor retry, mailbox setup retry, anchor
    /// cadence check). Assumption: not in the brief; needed so the acceptance
    /// suite can run with short cadences.
    pub retry_interval_ms: u64,
    /// `MD_SQLITE_SYNCHRONOUS` (default `normal`; tests use `off`).
    pub sqlite_synchronous: SqliteSync,
    /// `MD_PROXY_AUTH` (`username:password`, optional; A-14, R116): when set,
    /// every proxy request must carry matching `Proxy-Authorization: Basic`
    /// credentials or is answered 407 and nothing is recorded.
    pub proxy_auth: Option<ProxyCredentials>,
    /// `MD_AWAIT_IMPORT` (default `false`; R116, R81): with an empty
    /// `MD_SETUP_CODE` and no identity on disk the box boots without an
    /// identity, serves `/v1/identity` and `POST /v1/account/import`, answers
    /// the proxy with 503, and runs normally once a bundle is imported.
    pub await_import: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            proxy_bind: "0.0.0.0:3128".into(),
            mgmt_bind: "0.0.0.0:8080".into(),
            mgmt_token: String::new(),
            mgmt_allowed_cidrs: Config::parse_cidrs(DEFAULT_ALLOWED_CIDRS).unwrap_or_default(),
            data_dir: PathBuf::from("/data"),
            mailbox_url: "http://mailbox:8100".into(),
            setup_code: String::new(),
            inference_url: "http://inference-sim:8102".into(),
            egress_default: EgressDefault::Deny,
            catalogue_path: None,
            lessons_path: None,
            anchor_every_events: 100,
            anchor_max_interval_secs: 900,
            local_anchor_path: None,
            telemetry_interval_secs: 60,
            token_rotate_secs: 1800,
            retry_interval_ms: 1000,
            sqlite_synchronous: SqliteSync::Normal,
            proxy_auth: None,
            await_import: false,
        }
    }
}

/// `true`, `1`, `yes`, `on` (case-insensitive) are true; `false`, `0`, `no`,
/// `off` false; anything else is refused.
fn env_bool(var: &'static str, default: bool) -> Result<bool, ConfigError> {
    match std::env::var(var) {
        Ok(v) if !v.trim().is_empty() => match v.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Ok(true),
            "false" | "0" | "no" | "off" => Ok(false),
            other => Err(ConfigError::Invalid { var, reason: format!("expected true|false, got {other:?}") }),
        },
        _ => Ok(default),
    }
}

fn env_string(var: &'static str, default: String) -> String {
    match std::env::var(var) {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => default,
    }
}

fn env_parse<T: FromStr>(var: &'static str, default: T) -> Result<T, ConfigError>
where
    T::Err: std::fmt::Display,
{
    match std::env::var(var) {
        Ok(v) if !v.trim().is_empty() => {
            v.trim().parse::<T>().map_err(|e| ConfigError::Invalid { var, reason: e.to_string() })
        }
        _ => Ok(default),
    }
}

fn env_path(var: &'static str) -> Option<PathBuf> {
    std::env::var(var).ok().filter(|v| !v.trim().is_empty()).map(|v| PathBuf::from(v.trim()))
}

impl Config {
    /// Read the configuration from the `MD_*` environment; defaults fill
    /// every unset variable. `MD_MGMT_TOKEN` is required.
    pub fn from_env() -> Result<Self, ConfigError> {
        let d = Config::default();
        let mgmt_token = env_string("MD_MGMT_TOKEN", String::new());
        if mgmt_token.is_empty() {
            return Err(ConfigError::MissingToken);
        }
        let cidrs = env_string("MD_MGMT_ALLOWED_CIDRS", DEFAULT_ALLOWED_CIDRS.to_string());
        Ok(Self {
            proxy_bind: env_string("MD_PROXY_BIND", d.proxy_bind),
            mgmt_bind: env_string("MD_MGMT_BIND", d.mgmt_bind),
            mgmt_token,
            mgmt_allowed_cidrs: Config::parse_cidrs(&cidrs)?,
            data_dir: env_path("MD_DATA_DIR").unwrap_or(d.data_dir),
            mailbox_url: env_string("MD_MAILBOX_URL", d.mailbox_url),
            setup_code: env_string("MD_SETUP_CODE", d.setup_code),
            inference_url: env_string("MD_INFERENCE_URL", d.inference_url),
            egress_default: env_parse("MD_EGRESS_DEFAULT", d.egress_default)?,
            catalogue_path: env_path("MD_CATALOGUE_PATH"),
            lessons_path: env_path("MD_LESSONS_PATH"),
            anchor_every_events: env_parse("MD_ANCHOR_EVERY_EVENTS", d.anchor_every_events)?.max(1),
            anchor_max_interval_secs: env_parse("MD_ANCHOR_MAX_INTERVAL_SECS", d.anchor_max_interval_secs)?.max(1),
            local_anchor_path: env_path("MD_LOCAL_ANCHOR_PATH"),
            telemetry_interval_secs: env_parse("MD_TELEMETRY_INTERVAL_SECS", d.telemetry_interval_secs)?.max(1),
            token_rotate_secs: env_parse("MD_TOKEN_ROTATE_SECS", d.token_rotate_secs)?.max(1),
            retry_interval_ms: env_parse("MD_RETRY_INTERVAL_MS", d.retry_interval_ms)?.max(50),
            sqlite_synchronous: env_parse("MD_SQLITE_SYNCHRONOUS", d.sqlite_synchronous)?,
            proxy_auth: match std::env::var("MD_PROXY_AUTH") {
                Ok(v) if !v.trim().is_empty() => Some(v.trim().parse()?),
                _ => None,
            },
            await_import: env_bool("MD_AWAIT_IMPORT", d.await_import)?,
        })
    }

    /// True when the box may boot without an identity and wait for a
    /// migration bundle: `MD_AWAIT_IMPORT=true` and no `MD_SETUP_CODE` (R81,
    /// R116). A box with a setup code always registers itself instead.
    pub fn boots_awaiting_import(&self) -> bool {
        self.await_import && self.setup_code.is_empty()
    }

    /// Parse a comma-separated CIDR list (`10.0.0.0/8, 127.0.0.0/8`).
    pub fn parse_cidrs(s: &str) -> Result<Vec<IpNet>, ConfigError> {
        s.split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(|p| {
                p.parse::<IpNet>().map_err(|e| ConfigError::Invalid {
                    var: "MD_MGMT_ALLOWED_CIDRS",
                    reason: format!("{p:?}: {e}"),
                })
            })
            .collect()
    }

    /// `<data_dir>/identity.json` (R68 / A-4).
    pub fn identity_path(&self) -> PathBuf {
        self.data_dir.join("identity.json")
    }

    /// `<data_dir>/audit.db` (C02).
    pub fn audit_path(&self) -> PathBuf {
        self.data_dir.join("audit.db")
    }

    /// `<data_dir>/orecart.db` (C01).
    pub fn orecart_path(&self) -> PathBuf {
        self.data_dir.join("orecart.db")
    }

    /// `<data_dir>/outbox.db` (I15 retry queue).
    pub fn outbox_path(&self) -> PathBuf {
        self.data_dir.join("outbox.db")
    }

    /// `<data_dir>/mailbox_session.json` (mailbox_id, token, Layer-1 keys).
    pub fn session_path(&self) -> PathBuf {
        self.data_dir.join("mailbox_session.json")
    }

    /// `<data_dir>/switchboard.json` (classes, notices, consent_seq).
    pub fn switchboard_path(&self) -> PathBuf {
        self.data_dir.join("switchboard.json")
    }

    /// The local anchor file (removable-media stand-in, R46).
    pub fn local_anchor_path(&self) -> PathBuf {
        self.local_anchor_path.clone().unwrap_or_else(|| self.data_dir.join("local-anchors.jsonl"))
    }

    /// True when `ip` is inside one of the allowed CIDRs (R85).
    pub fn peer_allowed(&self, ip: std::net::IpAddr) -> bool {
        let ip = ip.to_canonical();
        self.mgmt_allowed_cidrs.iter().any(|n| n.contains(&ip))
    }

    /// The data directory as a path.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_brief() {
        let c = Config::default();
        assert_eq!(c.proxy_bind, "0.0.0.0:3128");
        assert_eq!(c.mgmt_bind, "0.0.0.0:8080");
        assert_eq!(c.egress_default, EgressDefault::Deny);
        assert_eq!(c.anchor_every_events, 100);
        assert_eq!(c.anchor_max_interval_secs, 900);
        assert_eq!(c.telemetry_interval_secs, 60);
        assert_eq!(c.token_rotate_secs, 1800);
        assert_eq!(c.sqlite_synchronous, SqliteSync::Normal);
        assert_eq!("off".parse::<SqliteSync>().expect("parse").pragma(), "PRAGMA synchronous = OFF;");
        assert!("sometimes".parse::<SqliteSync>().is_err());
        assert_eq!(c.mgmt_allowed_cidrs.len(), 4);
        assert_eq!(c.local_anchor_path(), PathBuf::from("/data/local-anchors.jsonl"));
        assert!(c.peer_allowed("127.0.0.1".parse().expect("ip")));
        assert!(c.peer_allowed("192.168.1.20".parse().expect("ip")));
        assert!(!c.peer_allowed("8.8.8.8".parse().expect("ip")));
        assert!(c.peer_allowed("::ffff:10.1.2.3".parse().expect("ip")), "IPv4-mapped peers are canonicalised");
    }

    #[test]
    fn cidr_list_parses_and_refuses_garbage() {
        let v = Config::parse_cidrs("10.0.0.0/8, 192.168.0.0/16").expect("parse");
        assert_eq!(v.len(), 2);
        assert!(Config::parse_cidrs("not-a-cidr").is_err());
        assert_eq!("allow".parse::<EgressDefault>().expect("parse"), EgressDefault::Allow);
        assert!("maybe".parse::<EgressDefault>().is_err());
    }

    #[test]
    fn proxy_credentials_parse_split_at_the_first_colon_and_redact_the_password() {
        let c: ProxyCredentials = "md-1a2b3c4d:pa:ss:word".parse().expect("parse");
        assert_eq!(c.username, "md-1a2b3c4d");
        assert_eq!(c.password, "pa:ss:word");
        assert_eq!(c.userpass(), "md-1a2b3c4d:pa:ss:word");
        assert!("nocolon".parse::<ProxyCredentials>().is_err());
        assert!(":pw".parse::<ProxyCredentials>().is_err());
        assert!("user:".parse::<ProxyCredentials>().is_err());
        assert!("user:p\nw".parse::<ProxyCredentials>().is_err());
        let dbg = format!("{c:?}");
        assert!(dbg.contains("md-1a2b3c4d"));
        assert!(!dbg.contains("pa:ss:word") && !dbg.contains("ss:wo"), "Debug never shows the password: {dbg}");
        assert!(dbg.contains("<redacted>"), "{dbg}");
        let d = Config::default();
        assert!(d.proxy_auth.is_none());
        assert!(!d.await_import);
        assert!(!d.boots_awaiting_import());
        let awaiting = Config { await_import: true, setup_code: String::new(), ..Config::default() };
        assert!(awaiting.boots_awaiting_import());
        let with_code = Config { await_import: true, setup_code: "code".into(), ..Config::default() };
        assert!(!with_code.boots_awaiting_import(), "a setup code wins: the box registers itself");
    }
}
