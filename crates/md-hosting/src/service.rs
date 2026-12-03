//! Provisioning, status refresh, management-API calls and purge (BRIEF2 §4).
//!
//! * [`provision`] — R116: a container exists only once the portal asks for
//!   it (after activation); one container, one volume, one published proxy
//!   port with per-customer credentials (A-14), one management token (R85),
//!   one setup code from the mailbox (A-4). Idempotent on `customer_ref`.
//! * [`refresh`] — the runtime's view mapped onto the customer status.
//! * [`relay`] / [`export`] / [`box_request`] — calls to the box's
//!   management API with the stored token; the token never leaves this
//!   layer (hard rule 4). R24: only the allowlisted dashboard routes of
//!   [`validate_relay`] are relayed (the box's identity, inbox and account
//!   paths never are, in any spelling); the export passes through unread
//!   and unstored.
//! * the site (`contracts/site/README.md`): a second container per customer,
//!   created in [`provision`] (and lazily by [`ensure_site`] for a customer
//!   without one), reached only through [`site_relay`] with its own
//!   allowlist ([`validate_site_relay`]) and token.
//! * [`purge`] — the box's own `POST /v1/account/purge` first (audited
//!   `hosting.purge`, R5), then `stop_and_remove(remove_volume = true)`.

use crate::mailbox_admin::AdminError;
use crate::runtime::{
    ContainerSpec, ContainerStatus, RuntimeError, RuntimeHandle, CONTAINER_MGMT_PORT,
    CONTAINER_PROXY_PORT, CONTAINER_VOLUME_MOUNT,
};
use crate::store::{CustomerRow, CustomerStatus, NewCustomer, StoreError};
use crate::{AppState, Config};
use axum::body::Bytes;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use md_core::pq::random_bytes;
use reqwest::header::CONTENT_TYPE;
use reqwest::Method;
use serde_json::Value;

/// `MD_MGMT_ALLOWED_CIDRS` handed to every container: the private ranges
/// of the compose network (R85, A-7).
pub const MGMT_ALLOWED_CIDRS: &str = "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8";
/// `MD_CATALOGUE_PATH` inside the image (A-5).
pub const CATALOGUE_PATH: &str = "/app/assets/catalogue.json";
/// `MD_LESSONS_PATH` inside the image.
pub const LESSONS_PATH: &str = "/app/assets/lessons.json";
/// `MD_EGRESS_DEFAULT` handed to every container (R8).
pub const EGRESS_DEFAULT: &str = "deny";
/// Bytes of a management token (A-7).
pub const MGMT_TOKEN_BYTES: usize = 32;
/// Bytes of a proxy password (A-14).
pub const PROXY_PASSWORD_BYTES: usize = 24;

/// Typed errors of the service layer; [`crate::http`] maps them to statuses.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    /// The store failed.
    #[error("store: {0}")]
    Store(#[from] StoreError),
    /// The mailbox did not allocate a setup code.
    #[error("mailbox admin: {0}")]
    Admin(#[from] AdminError),
    /// The container runtime failed.
    #[error("runtime: {0}")]
    Runtime(#[from] RuntimeError),
    /// The OS RNG failed.
    #[error("secret generation failed")]
    Rng,
    /// No customer with that id.
    #[error("unknown customer")]
    NotFound,
    /// The customer was purged; nothing further is done for it.
    #[error("customer is purged")]
    Purged,
    /// `customer_ref` missing or empty.
    #[error("customer_ref is empty")]
    BadRef,
    /// The box's management API did not answer.
    #[error("box unreachable")]
    BoxUnavailable,
    /// The box refused the purge (non-2xx).
    #[error("box refused the purge with status {0}")]
    BoxPurgeFailed(u16),
    /// A management path the hosting layer does not relay (R24).
    #[error("management path not relayed")]
    NotRelayed,
    /// The number of customers is at `MD_MAX_CUSTOMERS`.
    #[error("customer capacity reached")]
    AtCapacity,
    /// `MD_SITE_ENABLED=false`.
    #[error("site disabled")]
    SiteDisabled,
    /// The site container did not answer, could not be created, or timed out.
    #[error("site unreachable")]
    SiteUnavailable,
    /// The site answered with more than [`MAX_SITE_RESPONSE_BYTES`].
    #[error("site response too large")]
    SiteTooLarge,
}

/// Result of [`provision`].
#[derive(Clone, Debug)]
pub struct Provisioned {
    /// True when this call created the customer (201); false when the
    /// record existed (200).
    pub created: bool,
    /// The record.
    pub row: CustomerRow,
}

/// A response from a box's management API, relayed as-is.
#[derive(Clone, Debug)]
pub struct BoxResponse {
    /// HTTP status.
    pub status: u16,
    /// Body bytes, unchanged.
    pub body: Bytes,
    /// `Content-Type` of the box's answer, if any.
    pub content_type: Option<String>,
}

/// `md-customer-<id>`.
pub fn container_name(id: &str) -> String {
    format!("md-customer-{id}")
}

/// `md-customer-<id>-data`.
pub fn volume_name(id: &str) -> String {
    format!("md-customer-{id}-data")
}

fn b64url<const N: usize>() -> Result<String, ServiceError> {
    let bytes = random_bytes::<N>().map_err(|_| ServiceError::Rng)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// A fresh management token: 32 random bytes, base64url (A-7, R85).
pub fn new_mgmt_token() -> Result<String, ServiceError> {
    b64url::<MGMT_TOKEN_BYTES>()
}

/// A fresh proxy password: 24 random bytes, base64url (A-14).
pub fn new_proxy_password() -> Result<String, ServiceError> {
    b64url::<PROXY_PASSWORD_BYTES>()
}

/// Port the site listens on inside its container (`contracts/site/README.md` §2).
pub const SITE_PORT: u16 = 8090;
/// Where the site's volume is mounted (PocketBase's data directory).
pub const SITE_VOLUME_MOUNT: &str = "/pb_data";
/// Bytes of a site token.
pub const SITE_TOKEN_BYTES: usize = 32;
/// Largest site response relayed (2 MiB).
pub const MAX_SITE_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
/// Timeout of one site call.
pub const SITE_TIMEOUT_SECS: u64 = 10;

/// `md-customer-<id>-site`.
pub fn site_container_name(id: &str) -> String {
    format!("md-customer-{id}-site")
}

/// `md-customer-<id>-site-data`.
pub fn site_volume_name(id: &str) -> String {
    format!("md-customer-{id}-site-data")
}

/// A fresh site token: 32 random bytes, base64url.
pub fn new_site_token() -> Result<String, ServiceError> {
    b64url::<SITE_TOKEN_BYTES>()
}

/// Megabytes → bytes for a container limit.
fn mb_to_bytes(mb: Option<u64>) -> Option<u64> {
    mb.map(|m| m.saturating_mul(1024 * 1024))
}

/// The site container spec of a customer: no published port, volume at
/// `/pb_data`, `MD_BOX_URL`, `MD_MGMT_TOKEN`, `MD_SITE_TOKEN`, the same
/// proxy-neutralising variables as the box. Contract `contracts/site/README.md` §2.
pub fn site_spec(cfg: &Config, row: &CustomerRow, site_token: &str) -> ContainerSpec {
    let mut env: Vec<(String, String)> = vec![
        (
            "MD_BOX_URL".into(),
            format!("http://{}:{CONTAINER_MGMT_PORT}", row.container_name),
        ),
        ("MD_MGMT_TOKEN".into(), row.mgmt_token.clone()),
        ("MD_SITE_TOKEN".into(), site_token.to_owned()),
    ];
    for (k, v) in NO_PROXY_ENV {
        env.push(((*k).into(), (*v).into()));
    }
    ContainerSpec {
        name: site_container_name(&row.id),
        image: cfg.site_image.clone(),
        network: cfg.network.clone(),
        env,
        volume_name: site_volume_name(&row.id),
        volume_mount: SITE_VOLUME_MOUNT.to_owned(),
        published: Vec::new(),
        memory_bytes: mb_to_bytes(cfg.site_memory_mb),
        nano_cpus: cfg.site_nano_cpus,
        internal_port: Some(SITE_PORT),
    }
}

/// The site status word of the customer view for a runtime status.
pub fn map_site_status(s: ContainerStatus) -> &'static str {
    match s {
        ContainerStatus::Creating | ContainerStatus::Running => "starting",
        ContainerStatus::Healthy => "healthy",
        ContainerStatus::Stopped | ContainerStatus::Missing => "unhealthy",
    }
}

/// Explicit proxy variables for every customer container (see `container_spec`).
pub const NO_PROXY_ENV: &[(&str, &str)] = &[
    ("HTTP_PROXY", ""),
    ("HTTPS_PROXY", ""),
    ("http_proxy", ""),
    ("https_proxy", ""),
    ("NO_PROXY", "*"),
    ("no_proxy", "*"),
];

/// A fresh proxy username: `md-` + 8 hex characters (A-14).
pub fn new_proxy_username() -> Result<String, ServiceError> {
    let bytes = random_bytes::<4>().map_err(|_| ServiceError::Rng)?;
    Ok(format!("md-{}", hex::encode(bytes)))
}

/// The container spec for a customer row and its setup code (BRIEF2 §4):
/// env `MD_SETUP_CODE`, `MD_MAILBOX_URL`, `MD_INFERENCE_URL`,
/// `MD_MGMT_TOKEN`, `MD_PROXY_AUTH=user:pass`, `MD_EGRESS_DEFAULT=deny`,
/// `MD_CATALOGUE_PATH`, `MD_LESSONS_PATH`, `MD_MGMT_ALLOWED_CIDRS`,
/// `MD_DATA_DIR`, then `MD_CONTAINER_ENV_EXTRA`; the customer's volume at
/// `/data`; `(proxy_port, 3128)` published.
pub fn container_spec(cfg: &Config, row: &CustomerRow, setup_code: &str) -> ContainerSpec {
    let mut env: Vec<(String, String)> = vec![
        ("MD_SETUP_CODE".into(), setup_code.to_owned()),
        ("MD_MAILBOX_URL".into(), cfg.mailbox_url.clone()),
        ("MD_INFERENCE_URL".into(), cfg.inference_url.clone()),
        ("MD_MGMT_TOKEN".into(), row.mgmt_token.clone()),
        (
            "MD_PROXY_AUTH".into(),
            format!("{}:{}", row.proxy_username, row.proxy_password),
        ),
        ("MD_EGRESS_DEFAULT".into(), EGRESS_DEFAULT.into()),
        ("MD_CATALOGUE_PATH".into(), CATALOGUE_PATH.into()),
        ("MD_LESSONS_PATH".into(), LESSONS_PATH.into()),
        ("MD_MGMT_ALLOWED_CIDRS".into(), MGMT_ALLOWED_CIDRS.into()),
        ("MD_DATA_DIR".into(), CONTAINER_VOLUME_MOUNT.into()),
    ];
    // A proxy configured on the Docker daemon is injected into every container whose
    // environment does not already set these; the box must reach the mailbox, the inference
    // simulator and its own healthcheck directly, never through a host-side proxy.
    for (k, v) in NO_PROXY_ENV {
        env.push(((*k).into(), (*v).into()));
    }
    env.extend(cfg.container_env_extra.iter().cloned());
    ContainerSpec {
        name: row.container_name.clone(),
        image: cfg.localdefender_image.clone(),
        network: cfg.network.clone(),
        env,
        volume_name: row.volume_name.clone(),
        volume_mount: CONTAINER_VOLUME_MOUNT.to_owned(),
        published: vec![(row.proxy_port, CONTAINER_PROXY_PORT)],
        memory_bytes: mb_to_bytes(cfg.customer_memory_mb),
        nano_cpus: cfg.customer_nano_cpus,
        internal_port: None,
    }
}

/// Runtime view → customer status: `creating` → `provisioning`, `running` →
/// `running`, `healthy` → `healthy`, `stopped` / `missing` → `error`.
pub fn map_status(s: ContainerStatus) -> CustomerStatus {
    match s {
        ContainerStatus::Creating => CustomerStatus::Provisioning,
        ContainerStatus::Running => CustomerStatus::Running,
        ContainerStatus::Healthy => CustomerStatus::Healthy,
        ContainerStatus::Stopped | ContainerStatus::Missing => CustomerStatus::Error,
    }
}

/// `POST /v1/customers`: idempotent on `customer_ref` (an existing live
/// record is returned unchanged; a purged one is refused). Otherwise: a new
/// customer is refused with `AtCapacity` at `MD_MAX_CUSTOMERS` → setup code
/// from the mailbox → secrets → the row with the lowest free port, written as
/// `provisioning` so port and `customer_ref` are reserved atomically → the
/// box container → the site container (when `MD_SITE_ENABLED`) → handles and
/// first status recorded.
///
/// Clean-up guarantee: when any step after the row was written fails, every
/// container and volume created by this call is removed, the row is deleted
/// (the port and `customer_ref` are free again) and the original error is
/// returned. A clean-up step that fails is logged and does not mask it.
pub async fn provision(state: &AppState, customer_ref: &str) -> Result<Provisioned, ServiceError> {
    let customer_ref = customer_ref.trim();
    if customer_ref.is_empty() {
        return Err(ServiceError::BadRef);
    }
    if let Some(row) = state.store.customer_by_ref(customer_ref)? {
        if row.status == CustomerStatus::Purged {
            return Err(ServiceError::Purged);
        }
        return Ok(Provisioned {
            created: false,
            row,
        });
    }
    let max = state.cfg.max_customers();
    // Without an explicit `MD_MAX_CUSTOMERS` the maximum is the port range
    // and running out of it keeps its own answer (503 `no_ports`, unchanged).
    let cap = state.cfg.max_customers.map(|_| max);
    if let Some(m) = cap {
        if state.store.live_count()? >= m {
            tracing::warn!(max, "provisioning refused: customer capacity reached");
            return Err(ServiceError::AtCapacity);
        }
    }
    let setup_code = state
        .mailbox_admin
        .allocate_setup_code()
        .await
        .inspect_err(|e| {
            tracing::warn!(reason = %e.safe_reason(), "setup code allocation failed");
        })?;
    let id = uuid::Uuid::new_v4().to_string();
    let new = NewCustomer {
        container_name: container_name(&id),
        volume_name: volume_name(&id),
        id,
        customer_ref: customer_ref.to_owned(),
        proxy_username: new_proxy_username()?,
        proxy_password: new_proxy_password()?,
        mgmt_token: new_mgmt_token()?,
    };
    let site_token = if state.cfg.site_enabled {
        Some(new_site_token()?)
    } else {
        None
    };
    let row = match state
        .store
        .insert_provisioning_capped(&new, state.cfg.proxy_port_range, cap)
    {
        Ok(row) => row,
        Err(StoreError::AtCapacity) => {
            tracing::warn!(max, "provisioning refused: customer capacity reached");
            return Err(ServiceError::AtCapacity);
        }
        Err(StoreError::Conflict) => {
            // Raced by a parallel call for the same customer_ref.
            let existing = state
                .store
                .customer_by_ref(customer_ref)?
                .ok_or(ServiceError::NotFound)?;
            if existing.status == CustomerStatus::Purged {
                return Err(ServiceError::Purged);
            }
            return Ok(Provisioned {
                created: false,
                row: existing,
            });
        }
        Err(e) => return Err(e.into()),
    };
    let mut made: Vec<Made> = Vec::new();
    let status = match create_resources(state, &row, &setup_code, site_token.as_deref(), &mut made)
        .await
    {
        Ok(status) => status,
        Err(e) => {
            tracing::error!(customer_id = %row.id, error = %e, "provisioning failed: removing what this call created");
            cleanup_failed(state, &row.id, made).await;
            return Err(e);
        }
    };
    let live = state.store.live_count().unwrap_or(0);
    if live >= state.cfg.warn_customers() {
        tracing::warn!(
            customers = live,
            warn = state.cfg.warn_customers(),
            max,
            "customer capacity warning threshold reached"
        );
    }
    tracing::info!(
        customer_id = %row.id,
        container = %row.container_name,
        volume = %row.volume_name,
        proxy_port = row.proxy_port,
        site = site_token.is_some(),
        status = status.as_str(),
        "customer provisioned"
    );
    let row = state
        .store
        .customer(&row.id)?
        .ok_or(ServiceError::NotFound)?;
    Ok(Provisioned { created: true, row })
}

/// A container (and its volume) that [`provision`] or [`ensure_site`] may
/// have created: its name and, once the runtime answered, its handle.
struct Made {
    name: String,
    handle: Option<RuntimeHandle>,
}

/// Create the box, then the site, and record both. Everything attempted is
/// pushed on `made` *before* the runtime call, because a daemon can fail
/// after creating the volume or the container.
async fn create_resources(
    state: &AppState,
    row: &CustomerRow,
    setup_code: &str,
    site_token: Option<&str>,
    made: &mut Vec<Made>,
) -> Result<CustomerStatus, ServiceError> {
    let spec = container_spec(&state.cfg, row, setup_code);
    made.push(Made {
        name: spec.name.clone(),
        handle: None,
    });
    let handle = state.runtime.create_and_start(spec).await.map_err(|e| {
        tracing::error!(customer_id = %row.id, error = %e, "container creation failed");
        e
    })?;
    if let Some(m) = made.last_mut() {
        m.handle = Some(handle.clone());
    }
    let status = match state.runtime.status(handle.clone()).await {
        Ok(s) => map_status(s),
        Err(e) => {
            tracing::warn!(customer_id = %row.id, error = %e, "first status poll failed");
            CustomerStatus::Provisioning
        }
    };
    let site = match site_token {
        Some(token) => Some((token, create_site(state, row, token, made).await?)),
        None => None,
    };
    state.store.set_handle(&row.id, &handle, status)?;
    if let Some((token, site_handle)) = site {
        state.store.set_site(
            &row.id,
            &site_container_name(&row.id),
            &site_volume_name(&row.id),
            token,
            "starting",
            &site_handle,
        )?;
    }
    Ok(status)
}

async fn create_site(
    state: &AppState,
    row: &CustomerRow,
    token: &str,
    made: &mut Vec<Made>,
) -> Result<RuntimeHandle, ServiceError> {
    let spec = site_spec(&state.cfg, row, token);
    made.push(Made {
        name: spec.name.clone(),
        handle: None,
    });
    let handle = state.runtime.create_and_start(spec).await.map_err(|e| {
        tracing::error!(customer_id = %row.id, error = %e, "site container creation failed");
        e
    })?;
    if let Some(m) = made.last_mut() {
        m.handle = Some(handle.clone());
    }
    Ok(handle)
}

/// Remove, newest first, every container and volume in `made`; a step that
/// fails is logged (names and runtime text only, never an environment) and
/// the rest still run.
async fn remove_made(state: &AppState, customer_id: &str, made: Vec<Made>) {
    for m in made.into_iter().rev() {
        let handle = m.handle.unwrap_or(RuntimeHandle {
            id: m.name.clone(),
            mgmt_base_url: String::new(),
        });
        if let Err(e) = state.runtime.stop_and_remove(handle, true).await {
            tracing::error!(customer_id, container = %m.name, error = %e, "clean-up of a failed provision: removal failed");
        }
    }
}

/// [`remove_made`], then delete the row so the port and `customer_ref` are free.
async fn cleanup_failed(state: &AppState, id: &str, made: Vec<Made>) {
    remove_made(state, id, made).await;
    if let Err(e) = state.store.delete_failed(id) {
        tracing::error!(customer_id = id, error = %e, "clean-up of a failed provision: row not deleted");
        if let Err(e) = state.store.mark_purged(id) {
            tracing::error!(customer_id = id, error = %e, "clean-up of a failed provision: row not released");
        }
    }
}

/// The site of `id`, created now when the customer has none (a row from
/// before the site existed, or whose site creation failed). One creation at
/// a time per customer: a concurrent caller waits for the lock and then finds
/// the site. Refused for a purging or purged customer.
pub async fn ensure_site(state: &AppState, id: &str) -> Result<CustomerRow, ServiceError> {
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if row.site_handle.is_some() {
        return Ok(row);
    }
    let lock = state.site_lock(id);
    let _guard = lock.lock().await;
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if matches!(row.status, CustomerStatus::Purging | CustomerStatus::Purged) {
        return Err(ServiceError::Purged);
    }
    if row.site_handle.is_some() {
        return Ok(row);
    }
    let token = new_site_token()?;
    let mut made = Vec::new();
    let result: Result<(), ServiceError> = async {
        let handle = create_site(state, &row, &token, &mut made).await?;
        state.store.set_site(
            &row.id,
            &site_container_name(&row.id),
            &site_volume_name(&row.id),
            &token,
            "starting",
            &handle,
        )?;
        Ok(())
    }
    .await;
    if let Err(e) = result {
        tracing::error!(customer_id = %row.id, error = %e, "lazy site creation failed: removing what was created");
        remove_made(state, &row.id, made).await;
        return Err(ServiceError::SiteUnavailable);
    }
    tracing::info!(customer_id = %row.id, "site container created lazily");
    state.store.customer(id)?.ok_or(ServiceError::NotFound)
}

/// Customers counted, the limits and the state word of `GET /v1/capacity`.
pub fn capacity(state: &AppState) -> Result<(u32, u32, u32, &'static str), ServiceError> {
    let n = state.store.live_count()?;
    let (max, warn) = (state.cfg.max_customers(), state.cfg.warn_customers());
    let word = if n >= max {
        "full"
    } else if n >= warn {
        "warn"
    } else {
        "ok"
    };
    Ok((n, max, warn, word))
}

/// The record with its status refreshed from the runtime (unless purging,
/// purged, or never created). Returns the runtime's raw view too.
pub async fn refresh(
    state: &AppState,
    id: &str,
) -> Result<(CustomerRow, Option<ContainerStatus>), ServiceError> {
    let mut row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if matches!(row.status, CustomerStatus::Purging | CustomerStatus::Purged) {
        return Ok((row, None));
    }
    if let Some(site_handle) = row.site_handle.clone() {
        match state.runtime.status(site_handle).await {
            Ok(s) => {
                let word = map_site_status(s);
                if row.site_status.as_deref() != Some(word) {
                    state.store.set_site_status(&row.id, word)?;
                    row.site_status = Some(word.to_owned());
                }
            }
            Err(e) => {
                tracing::warn!(customer_id = %row.id, error = %e, "site status refresh failed");
            }
        }
    }
    let Some(handle) = row.handle.clone() else {
        return Ok((row, None));
    };
    match state.runtime.status(handle).await {
        Ok(s) => {
            let st = map_status(s);
            if st != row.status {
                state.store.set_status(&row.id, st)?;
                row.status = st;
            }
            Ok((row, Some(s)))
        }
        Err(e) => {
            tracing::warn!(customer_id = %row.id, error = %e, "status refresh failed");
            Ok((row, None))
        }
    }
}

/// One call to the box's management API with the stored token. `path` is
/// relative to the handle's `mgmt_base_url` (query string included).
pub async fn box_request(
    state: &AppState,
    row: &CustomerRow,
    method: Method,
    path: &str,
    body: Option<(Bytes, String)>,
) -> Result<BoxResponse, ServiceError> {
    let handle = row.handle.as_ref().ok_or(ServiceError::BoxUnavailable)?;
    let url = format!(
        "{}/{}",
        handle.mgmt_base_url.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let mut req = state.http.request(method, url).bearer_auth(&row.mgmt_token);
    if let Some((bytes, content_type)) = body {
        req = req.header(CONTENT_TYPE, content_type).body(bytes);
    }
    let resp = req.send().await.map_err(|e| {
        tracing::warn!(customer_id = %row.id, error = %e.without_url(), "box call failed");
        ServiceError::BoxUnavailable
    })?;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let body = resp.bytes().await.map_err(|e| {
        tracing::warn!(customer_id = %row.id, error = %e.without_url(), "box body read failed");
        ServiceError::BoxUnavailable
    })?;
    Ok(BoxResponse {
        status,
        body,
        content_type,
    })
}

/// Longest accepted management path / query (raw, before decoding).
pub const MAX_RELAY_PATH_BYTES: usize = 1024;
/// Longest accepted query string on an allowlisted GET.
pub const MAX_RELAY_QUERY_BYTES: usize = 512;

/// A management call that passed [`validate_relay`]: the method and the
/// normalised path segments the target URL is rebuilt from (never the raw
/// string), plus the query for an allowlisted GET.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayTarget {
    /// The HTTP method.
    pub method: Method,
    /// Validated, decoded segments, e.g. `["v1", "switchboard", "example.com"]`.
    pub segments: Vec<String>,
    /// Validated query string without `?` (GET only).
    pub query: Option<String>,
}

impl RelayTarget {
    /// `segments.join("/")` with `?query` when present; what is appended to
    /// the handle's `mgmt_base_url`.
    pub fn path_and_query(&self) -> String {
        let path = self.segments.join("/");
        match &self.query {
            Some(q) => format!("{path}?{q}"),
            None => path,
        }
    }

    /// `segments.join("/")`, for logs.
    pub fn path(&self) -> String {
        self.segments.join("/")
    }
}

/// Decode `%XX` escapes exactly once; `None` on a malformed escape or when
/// the bytes are not UTF-8. A `%` that survives (from `%25`) is left for the
/// caller to refuse, so double encoding never reaches the box.
pub fn percent_decode_once(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3)?;
            let text = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(text, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A connection class as the box names it (a lowercase registrable domain or
/// a catalogue class): `^[a-z0-9._:-]{1,253}$` and no `..`.
pub fn is_class(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 253
        && !s.contains("..")
        && s.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b':' | b'-')
        })
}

/// A hyphenated UUID (the box's notice ids are `Uuid::new_v4()`).
pub fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// One to twenty decimal digits (an audit / activity sequence number).
pub fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit())
}

/// The notice actions of the box (`POST /v1/notices/{id}/{action}`, R40/R41).
const NOTICE_ACTIONS: [&str; 2] = ["enable_egress", "enable_capture"];

/// True when `(method, segments)` is one of the dashboard routes the hosting
/// layer relays (BRIEF2 §5, the portal's calls).
fn on_allowlist(method: &Method, seg: &[&str]) -> bool {
    match (method, seg) {
        (&Method::GET, ["healthz"]) => true,
        (&Method::GET, ["v1", "switchboard"]) => true,
        (&Method::PUT, ["v1", "switchboard", class]) => is_class(class),
        (&Method::GET, ["v1", "notices"]) => true,
        (&Method::POST, ["v1", "notices", id, action]) => {
            is_uuid(id) && NOTICE_ACTIONS.contains(action)
        }
        (&Method::GET, ["v1", "activity"]) => true,
        (&Method::POST, ["v1", "activity", seq, "undo"]) => is_digits(seq),
        (&Method::GET, ["v1", "audit", "head" | "verify" | "events"]) => true,
        (&Method::GET, ["v1", "orecart", "summary"]) => true,
        (&Method::GET, ["v1", "education", "tracker-view" | "lessons"]) => true,
        (&Method::POST, ["v1", "education", "ask"]) => true,
        _ => false,
    }
}

/// A query string for an allowlisted GET: at most [`MAX_RELAY_QUERY_BYTES`],
/// raw bytes only `A-Z a-z 0-9 _ = & . , : + % -`, and once percent-decoded
/// only `A-Z a-z 0-9 _ = & . , : + -` with no `..` — so neither `..` nor
/// `/`, `\`, `%`, `?`, `#` can be smuggled in encoded (`%2e%2e`, `%2F`,
/// `%25`). The raw query is forwarded as the caller sent it.
fn query_ok(q: &str) -> bool {
    fn plain(b: u8) -> bool {
        b.is_ascii_alphanumeric()
            || matches!(b, b'_' | b'=' | b'&' | b'.' | b',' | b':' | b'+' | b'-')
    }
    if q.len() > MAX_RELAY_QUERY_BYTES || !q.bytes().all(|b| plain(b) || b == b'%') {
        return false;
    }
    match percent_decode_once(q) {
        Some(d) => !d.contains("..") && d.bytes().all(plain),
        None => false,
    }
}

/// The normalisation shared by every relay: percent-decode once, then refuse
/// any remaining `%`, `\\`, `?`, `#`, a control or non-ASCII character, an
/// empty segment, `.` or `..`; return the validated segments.
fn normalise_segments(raw: &str) -> Result<Vec<String>, ServiceError> {
    let decoded = percent_decode_once(raw).ok_or(ServiceError::NotRelayed)?;
    if decoded
        .bytes()
        .any(|b| !b.is_ascii_graphic() || matches!(b, b'%' | b'\\' | b'?' | b'#'))
    {
        return Err(ServiceError::NotRelayed);
    }
    let segments: Vec<String> = decoded.split('/').map(str::to_owned).collect();
    if segments
        .iter()
        .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err(ServiceError::NotRelayed);
    }
    Ok(segments)
}

/// R24 / hard rule 4 (QA F1): the generic passthrough relays an **allowlist**
/// of exact, normalised dashboard routes and nothing else — in particular
/// never the box's identity (`/v1/identity`: pseudonym, mailbox id), its
/// inbox (`/v1/inbox`: Layer-1 envelopes naming the mailbox) or its account
/// operations (`/v1/account/*`: export and purge have their own routes with
/// their own rules; import is for a fresh LocalDefender).
///
/// `raw_path` is the **undecoded** request path after `/mgmt/`. It is
/// percent-decoded exactly once; then any remaining `%` (double encoding),
/// `\`, `?`, `#`, a control or non-ASCII character, an empty segment, `.` or
/// `..` is refused — so `v1/x/../identity`, `v1/./identity`,
/// `v1/x/..%2Fidentity` and `v1/%2e%2e/identity` never reach the URL parser
/// that would normalise them. The target URL is rebuilt from the validated
/// segments. A query string is accepted only on an allowlisted GET
/// ([`query_ok`]).
///
/// Allowlist: `GET healthz`; `GET v1/switchboard`; `PUT v1/switchboard/{class}`
/// (`^[a-z0-9._:-]{1,253}$`, no `..`); `GET v1/notices`;
/// `POST v1/notices/{uuid}/{enable_egress|enable_capture}`; `GET v1/activity`;
/// `POST v1/activity/{digits}/undo`; `GET v1/audit/{head|verify|events}`;
/// `GET v1/orecart/summary`; `GET v1/education/{tracker-view|lessons}`;
/// `POST v1/education/ask`.
pub fn validate_relay(
    method: &Method,
    raw_path: &str,
    raw_query: Option<&str>,
) -> Result<RelayTarget, ServiceError> {
    if raw_path.len() > MAX_RELAY_PATH_BYTES {
        return Err(ServiceError::NotRelayed);
    }
    let segments = normalise_segments(raw_path.trim_start_matches('/'))?;
    let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
    if !on_allowlist(method, &segments) {
        return Err(ServiceError::NotRelayed);
    }
    let query = match raw_query {
        None | Some("") => None,
        Some(_) if *method != Method::GET => return Err(ServiceError::NotRelayed),
        Some(q) if query_ok(q) => Some(q.to_owned()),
        Some(_) => return Err(ServiceError::NotRelayed),
    };
    Ok(RelayTarget {
        method: method.clone(),
        segments: segments.into_iter().map(str::to_owned).collect(),
        query,
    })
}

/// `ANY /v1/customers/{id}/mgmt/{*path}`: validate `(method, raw_path,
/// raw_query)` with [`validate_relay`], then relay the call and `body` to
/// the box with the stored token; status and body come back unchanged.
/// Refused for purged customers (409) and for anything off the allowlist
/// (403 `not_relayed`). A body is forwarded only on PUT/POST.
pub async fn relay(
    state: &AppState,
    id: &str,
    method: Method,
    raw_path: &str,
    raw_query: Option<&str>,
    body: Bytes,
    content_type: Option<String>,
) -> Result<BoxResponse, ServiceError> {
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if row.status == CustomerStatus::Purged {
        return Err(ServiceError::Purged);
    }
    let target = validate_relay(&method, raw_path, raw_query).inspect_err(|_| {
        tracing::warn!(
            customer_id = %row.id,
            method = %method,
            raw_path_bytes = raw_path.len(),
            "management path refused: not on the relay allowlist (R24)"
        );
    })?;
    let body = if body.is_empty() || !matches!(method, Method::PUT | Method::POST) {
        None
    } else {
        Some((
            body,
            content_type.unwrap_or_else(|| "application/json".to_owned()),
        ))
    };
    let path = target.path();
    let resp = box_request(state, &row, method.clone(), &target.path_and_query(), body).await?;
    tracing::info!(
        customer_id = %row.id,
        method = %method,
        path,
        status = resp.status,
        response_bytes = resp.body.len(),
        "management call relayed"
    );
    Ok(resp)
}

/// `POST /v1/customers/{id}/export`: the box's `POST /v1/account/export`,
/// answered unchanged. Nothing of it is stored (R116: hosting never holds
/// the migration key or the bundle; A-15) and only sizes are logged.
pub async fn export(state: &AppState, id: &str) -> Result<BoxResponse, ServiceError> {
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if row.status == CustomerStatus::Purged {
        return Err(ServiceError::Purged);
    }
    let resp = box_request(state, &row, Method::POST, "v1/account/export", None).await?;
    let bundle_size_bytes = serde_json::from_slice::<Value>(&resp.body)
        .ok()
        .and_then(|v| v.get("size_bytes").and_then(Value::as_u64));
    tracing::info!(
        customer_id = %row.id,
        status = resp.status,
        response_bytes = resp.body.len(),
        bundle_size_bytes,
        "export relayed"
    );
    Ok(resp)
}

/// The site's allowlist (`contracts/site/README.md` §4.1-§4.3): exactly these
/// `(method, segments)` pairs, the empty path being `GET /`.
fn on_site_allowlist(method: &Method, seg: &[&str]) -> bool {
    fn is_device_id(s: &str) -> bool {
        !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    }
    fn is_asset_file(s: &str) -> bool {
        !s.is_empty()
            && s.len() <= 64
            && !s.starts_with('.')
            && s.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            })
    }
    let read_pages = |p: &str| {
        matches!(
            p,
            "status" | "notices" | "switchboard" | "activity" | "tracker" | "devices" | "preferences"
        )
    };
    match (method, seg) {
        (&Method::GET, []) => true,
        (&Method::GET, ["assets", file]) => is_asset_file(file),
        (&Method::GET, ["api", "md", p]) => {
            read_pages(p) || matches!(*p, "coverage" | "export")
        }
        (&Method::PUT, ["api", "md", "switchboard", class]) => is_class(class),
        (&Method::POST, ["api", "md", "notices", id, action]) => {
            is_uuid(id) && NOTICE_ACTIONS.contains(action)
        }
        (&Method::POST, ["api", "md", "activity", seq, "undo"]) => is_digits(seq),
        (&Method::PUT, ["api", "md", "preferences"]) => true,
        (&Method::POST, ["api", "md", "devices"]) => true,
        (&Method::DELETE, ["api", "md", "devices", id]) => is_device_id(id),
        (&Method::GET, ["ui", p]) => read_pages(p) && *p != "coverage",
        (&Method::POST, ["ui", "notices", id, action]) => {
            is_uuid(id) && NOTICE_ACTIONS.contains(action)
        }
        (&Method::PUT, ["ui", "switchboard", class]) => is_class(class),
        (&Method::POST, ["ui", "activity", seq, "undo"]) => is_digits(seq),
        (&Method::POST, ["ui", "devices"]) => true,
        (&Method::DELETE, ["ui", "devices", id]) => is_device_id(id),
        (&Method::PUT, ["ui", "preferences"]) => true,
        _ => false,
    }
}

/// A site call that passed [`validate_site_relay`]; `segments` is empty for `GET /`.
pub fn validate_site_relay(
    method: &Method,
    raw_path: &str,
    raw_query: Option<&str>,
) -> Result<RelayTarget, ServiceError> {
    if raw_path.len() > MAX_RELAY_PATH_BYTES {
        return Err(ServiceError::NotRelayed);
    }
    // `raw_path` is what follows `site` in the request target: empty, `/`
    // (both `GET /`), or `/<path>` with exactly one leading slash.
    let segments = match raw_path {
        "" | "/" => Vec::new(),
        p => normalise_segments(p.strip_prefix('/').ok_or(ServiceError::NotRelayed)?)?,
    };
    let seg: Vec<&str> = segments.iter().map(String::as_str).collect();
    if !on_site_allowlist(method, &seg) {
        return Err(ServiceError::NotRelayed);
    }
    let query = match raw_query {
        None | Some("") => None,
        Some(_) if *method != Method::GET => return Err(ServiceError::NotRelayed),
        // The contract's query alphabet has no `+`.
        Some(q) if !q.contains('+') && query_ok(q) => Some(q.to_owned()),
        Some(_) => return Err(ServiceError::NotRelayed),
    };
    Ok(RelayTarget {
        method: method.clone(),
        segments,
        query,
    })
}

/// `ANY /v1/customers/{id}/site[/{*path}]` (`contracts/site/README.md` §6):
/// the customer must exist and not be purged; `MD_SITE_ENABLED=false` →
/// `SiteDisabled`; the call must be on the site allowlist (403 otherwise,
/// the site is neither created nor called); the site is created first when
/// the customer has none; then the call goes to the site with
/// `X-MD-Site-Token`. Only `Content-Type` is forwarded; status,
/// `Content-Type` and body (≤ 2 MiB) come back, every other header dropped.
pub async fn site_relay(
    state: &AppState,
    id: &str,
    method: Method,
    raw_path: &str,
    raw_query: Option<&str>,
    body: Bytes,
    content_type: Option<String>,
) -> Result<BoxResponse, ServiceError> {
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if row.status == CustomerStatus::Purged {
        return Err(ServiceError::Purged);
    }
    if !state.cfg.site_enabled {
        return Err(ServiceError::SiteDisabled);
    }
    let target = validate_site_relay(&method, raw_path, raw_query).inspect_err(|_| {
        tracing::warn!(
            customer_id = %row.id,
            method = %method,
            raw_path_bytes = raw_path.len(),
            "site path refused: not on the site allowlist"
        );
    })?;
    let row = ensure_site(state, id).await?;
    let (Some(handle), Some(token)) = (row.site_handle.as_ref(), row.site_token.as_ref()) else {
        return Err(ServiceError::SiteUnavailable);
    };
    let url = format!(
        "{}/{}",
        handle.mgmt_base_url.trim_end_matches('/'),
        target.path_and_query()
    );
    let mut req = state
        .site_http
        .request(method.clone(), url)
        .header("X-MD-Site-Token", token.as_str());
    if let Some(ct) = content_type {
        req = req.header(CONTENT_TYPE, ct);
    }
    if !body.is_empty() && matches!(method, Method::PUT | Method::POST) {
        req = req.body(body);
    }
    let unavailable = |what: &str, e: reqwest::Error| {
        tracing::warn!(customer_id = %row.id, what, error = %e.without_url(), "site call failed");
        ServiceError::SiteUnavailable
    };
    let mut resp = req.send().await.map_err(|e| unavailable("send", e))?;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    if resp
        .content_length()
        .is_some_and(|n| n > MAX_SITE_RESPONSE_BYTES as u64)
    {
        return Err(ServiceError::SiteTooLarge);
    }
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| unavailable("body", e))? {
        if buf.len() + chunk.len() > MAX_SITE_RESPONSE_BYTES {
            return Err(ServiceError::SiteTooLarge);
        }
        buf.extend_from_slice(&chunk);
    }
    tracing::info!(
        customer_id = %row.id,
        method = %method,
        path = %target.path(),
        status,
        response_bytes = buf.len(),
        "site call relayed"
    );
    Ok(BoxResponse {
        status,
        body: Bytes::from(buf),
        content_type,
    })
}

/// `POST /v1/customers/{id}/purge` (R5, R116): status `purging`; the box's
/// own `POST /v1/account/purge` (which appends the audited `hosting.purge`)
/// must succeed first — unless the runtime reports the container missing,
/// in which case there is no box to ask; then `stop_and_remove(remove_volume
/// = true)`; then the row is marked `purged` with its secrets blanked and
/// its port released. A failure leaves the row `purging` so the call can be
/// repeated. Idempotent once purged.
pub async fn purge(state: &AppState, id: &str) -> Result<CustomerRow, ServiceError> {
    let row = state.store.customer(id)?.ok_or(ServiceError::NotFound)?;
    if row.status == CustomerStatus::Purged {
        return Ok(row);
    }
    state.store.set_status(&row.id, CustomerStatus::Purging)?;
    if let Some(handle) = row.handle.clone() {
        let present = state.runtime.status(handle.clone()).await? != ContainerStatus::Missing;
        if present {
            let resp = box_request(state, &row, Method::POST, "v1/account/purge", None).await?;
            if !(200..300).contains(&resp.status) {
                tracing::warn!(customer_id = %row.id, status = resp.status, "box refused the purge");
                return Err(ServiceError::BoxPurgeFailed(resp.status));
            }
            tracing::info!(customer_id = %row.id, "box purge done (audited hosting.purge, R5)");
        } else {
            tracing::warn!(customer_id = %row.id, "container missing: box purge skipped, removing what remains");
        }
        state.runtime.stop_and_remove(handle, true).await?;
    }
    if let Some(site_handle) = row.site_handle.clone() {
        state.runtime.stop_and_remove(site_handle, true).await?;
        tracing::info!(customer_id = %row.id, "site container and volume removed");
    }
    let purged_at = state.store.mark_purged(&row.id)?;
    state.forget_site_lock(&row.id);
    tracing::info!(customer_id = %row.id, purged_at = %purged_at, "customer purged");
    state.store.customer(&row.id)?.ok_or(ServiceError::NotFound)
}
