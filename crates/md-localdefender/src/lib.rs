//! md-localdefender — the MineDefender Tier 0 device software (BRIEF "Tier 0
//! device software"; TOPOLOGY §1 hosting: one container per Tier 0
//! customer).
//!
//! * [`proxy`] — the explicit HTTP proxy: CONNECT tunnels and absolute-form
//!   HTTP, connection metadata only (R4, R21; A-8).
//! * [`switchboard`] — per-class `{egress, capture, refine_and_sell}` with
//!   default-deny, notices and undo (R7, R8, R40, R41, R48; R1 pin).
//! * [`mgmt`] — the LAN-only, authenticated management API (R85; A-7).
//! * [`audit_anchor`] — C02 chain anchoring by growth and interval (R46).
//! * [`consent_out`] — I15 consent projection with outbox retry (R25).
//! * [`telemetry`] — I8 aggregate feed (R24, R43).
//! * [`education`] — tracker view, lessons, I4 ask (R5, R21).
//! * [`mailbox`] / [`transport`] / [`session`] — the I19 box side (R67, R27).
//! * [`migration`] — the I11 migration bundle: export on the hosted
//!   container, import on the customer's fresh LocalDefender, the audit
//!   chain continued from a `restore` entry (R116, R6, R26, R81).
//! * [`testing`] — `FakeMailbox` and helpers for in-process tests (R84).
//!
//! Tier 0 does not sell (R1): nothing here refines or sells anything.

pub mod audit_anchor;
pub mod config;
pub mod consent_out;
pub mod education;
pub mod mailbox;
pub mod mgmt;
pub mod migration;
pub mod outbox;
pub mod proxy;
pub mod session;
pub mod state;
pub mod switchboard;
pub mod telemetry;
pub mod testing;
pub mod transport;

pub use config::{Config, EgressDefault, SqliteSync};
pub use mailbox::{MailboxClient, MailboxError, ReqwestMailbox};
pub use mgmt::mgmt_router;
pub use proxy::run_proxy;
pub use state::{AppState, Inner, SERVICE_NAME};

use md_core::audit::AuditChain;
use md_core::identity::BoxIdentity;
use md_core::orecart::OreCart;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// The crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The management router (brief-shaped alias of [`mgmt_router`]).
pub fn router(state: AppState) -> axum::Router {
    mgmt_router(state)
}

/// Build the state: identity (generated on first boot, R68 / A-4), stores,
/// catalogue, lessons, and the mailbox setup with `MD_SETUP_CODE`. When the
/// mailbox is unreachable the box still comes up and
/// [`spawn_background`] retries the setup (BRIEF "First boot").
///
/// R81 / R116: with `MD_AWAIT_IMPORT=true`, an empty `MD_SETUP_CODE` and no
/// identity on disk the box comes up **without** an identity: the stores are
/// empty in-memory placeholders, nothing is written to `MD_DATA_DIR`, the
/// proxy answers 503 and the management API serves `/healthz`,
/// `/v1/identity` and `POST /v1/account/import` until a bundle is imported
/// ([`migration::import_bundle`]), after which the box runs normally. A
/// restart after the import finds the identity on disk and boots as usual.
pub async fn build_state(cfg: Config, client: Arc<dyn MailboxClient>) -> anyhow::Result<AppState> {
    std::fs::create_dir_all(&cfg.data_dir).map_err(|e| anyhow::anyhow!("create {}: {e}", cfg.data_dir.display()))?;
    let identity = if cfg.boots_awaiting_import() && !cfg.identity_path().exists() {
        None
    } else {
        Some(BoxIdentity::load_or_create(cfg.identity_path())?)
    };
    let catalogue = education::load_catalogue(cfg.catalogue_path.as_deref())?;
    let lessons = education::load_lessons(cfg.lessons_path.as_deref())?;
    let pragmas = cfg.sqlite_synchronous.pragma();
    let (audit, orecart, outbox, board, session) = if identity.is_some() {
        (
            AuditChain::open_with_pragmas(cfg.audit_path(), &pragmas)?,
            OreCart::open_with_pragmas(cfg.orecart_path(), &pragmas)?,
            outbox::Outbox::open_with_pragmas(cfg.outbox_path(), &pragmas)?,
            AppState::load_board(&cfg.switchboard_path())?,
            session::MailboxSession::load(&cfg.session_path())?,
        )
    } else {
        // Placeholders until the import swaps the real stores in; the data
        // directory stays untouched so the bundle lands on a clean slate.
        (AuditChain::open_in_memory()?, OreCart::open_in_memory()?, outbox::Outbox::open_in_memory()?, state::SwitchboardFile::default(), None)
    };
    let identity_cell = OnceLock::new();
    if let Some(id) = identity {
        let _ = identity_cell.set(id);
    }
    // `no_proxy()`: the inference simulator is dialled directly, never through an
    // environment proxy (same rule as the mailbox client).
    let http = reqwest::Client::builder().no_proxy().connect_timeout(Duration::from_secs(5)).timeout(Duration::from_secs(30)).build()?;
    let state = AppState::new(Inner {
        cfg,
        identity: identity_cell,
        import_lock: Mutex::new(()),
        catalogue,
        lessons,
        board: Mutex::new(board),
        audit: Mutex::new(audit),
        orecart: Mutex::new(orecart),
        outbox: Mutex::new(outbox),
        telemetry: Mutex::new(state::TelemetryCounters::default()),
        anchor: Mutex::new(state::AnchorState::default()),
        session: Mutex::new(session),
        setup_refused: AtomicBool::new(false),
        inbox: Mutex::new(Vec::new()),
        client,
        http,
        audit_notify: tokio::sync::Notify::new(),
        started_at: Instant::now(),
        dial_overrides: Mutex::new(std::collections::BTreeMap::new()),
    });
    if state.awaiting_import() {
        tracing::info!("no identity yet: awaiting the migration bundle (R81); the proxy answers 503 until it is imported");
    } else {
        match transport::ensure_session(&state).await {
            Ok(_) => {}
            Err(state::AppError::Mailbox(ref m)) if m.is_transient() => {
                tracing::warn!(error = %m, "mailbox unreachable at boot; serving the proxy and retrying setup in the background");
            }
            Err(e) => {
                tracing::error!(error = %e, "mailbox setup refused; serving the proxy without a mailbox session");
                state.mark_setup_refused();
            }
        }
    }
    // R24: no identifier in the log line — not the pseudonym, not the key id.
    tracing::info!(registered = state.session().is_some(), awaiting_import = state.awaiting_import(), "box state ready");
    Ok(state)
}

/// Retry the mailbox setup until it succeeds (transient failures only). A
/// box awaiting its migration bundle has nothing to set up yet: the bundle
/// brings the session (R81); the loop just waits.
async fn setup_retry_loop(state: AppState) {
    let tick = Duration::from_millis(state.cfg().retry_interval_ms.max(200));
    loop {
        if state.session().is_some() || state.setup_refused() {
            return;
        }
        tokio::time::sleep(tick).await;
        if state.awaiting_import() {
            continue;
        }
        match transport::ensure_session(&state).await {
            Ok(_) => {}
            Err(state::AppError::Mailbox(ref m)) if m.is_transient() => {
                tracing::debug!(error = %m, "mailbox setup retry failed");
            }
            Err(e) => {
                tracing::error!(error = %e, "mailbox setup refused; giving up");
                state.mark_setup_refused();
                return;
            }
        }
    }
}

/// Rotate the mailbox token every `MD_TOKEN_ROTATE_SECS` (R67); when the
/// mailbox refuses the rotation (expired token), re-authenticate with the
/// box key (R68). A failure is logged by category and retried next time.
async fn token_rotation_loop(state: AppState) {
    let every = Duration::from_secs(state.cfg().token_rotate_secs);
    loop {
        tokio::time::sleep(every).await;
        if state.session().is_none() {
            continue;
        }
        if let Err(e) = transport::rotate_or_reauthenticate(&state).await {
            tracing::warn!(category = %transport::failure_category(&e), "token rotation failed; will retry");
        }
    }
}

/// Pick up Layer-1 replies (R106) every few retry intervals.
async fn pickup_loop(state: AppState) {
    let every = Duration::from_millis(state.cfg().retry_interval_ms.saturating_mul(5).max(500));
    loop {
        tokio::time::sleep(every).await;
        if state.session().is_none() {
            continue;
        }
        match transport::pickup_replies(&state).await {
            Ok(n) if n > 0 => tracing::info!(replies = n, "picked up replies from the mailbox"),
            Ok(_) => {}
            Err(e) => tracing::debug!(error = %e, "pickup failed"),
        }
    }
}

/// Start the background tasks: anchoring (R46), telemetry (I8), token
/// rotation (R67), outbox retry (I15), setup retry and reply pickup.
pub fn spawn_background(state: AppState) -> Vec<JoinHandle<()>> {
    vec![
        tokio::spawn(audit_anchor::anchor_loop(state.clone())),
        tokio::spawn(telemetry::telemetry_loop(state.clone())),
        tokio::spawn(token_rotation_loop(state.clone())),
        tokio::spawn(consent_out::outbox_loop(state.clone())),
        tokio::spawn(setup_retry_loop(state.clone())),
        tokio::spawn(pickup_loop(state)),
    ]
}

/// Build the state with the real mailbox client, start the background tasks
/// and serve the proxy and the management API on the given listeners.
pub async fn serve(cfg: Config, proxy_listener: TcpListener, mgmt_listener: TcpListener) -> anyhow::Result<()> {
    let client: Arc<dyn MailboxClient> = Arc::new(ReqwestMailbox::new(&cfg.mailbox_url)?);
    let state = build_state(cfg, client).await?;
    let handles = spawn_background(state.clone());
    let result = tokio::try_join!(run_proxy(state.clone(), proxy_listener), mgmt::run_mgmt(state, mgmt_listener));
    for h in handles {
        h.abort();
    }
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    /// BRIEF "Audit chain": append-only — no UPDATE or DELETE statement
    /// against the `events` table anywhere in this crate (the needles are
    /// assembled so this comment cannot match them).
    #[test]
    fn crate_never_updates_or_deletes_audit_events() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let update_needle = ["update", "events"].join(" ");
        let delete_needle = ["delete", "from", "events"].join(" ");
        let mut scanned = 0;
        for entry in std::fs::read_dir(dir).expect("src dir") {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "rs") {
                let src = std::fs::read_to_string(&path).expect("read").to_ascii_lowercase();
                assert!(!src.contains(&update_needle), "{} must never {update_needle}", path.display());
                assert!(!src.contains(&delete_needle), "{} must never {delete_needle}", path.display());
                scanned += 1;
            }
        }
        assert!(scanned >= 10, "sanity: scanned {scanned} source files");
    }
}
