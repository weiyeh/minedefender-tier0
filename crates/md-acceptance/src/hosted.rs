//! The increment-2 services of the hosting layer, in-process (BRIEF2 §6;
//! R116; R29, R30, R84): the payments simulator (A-11), the hosting
//! controller over the [`InProcessRuntime`], and the portal — plus the
//! "browser" the visitor and the customers use (a cookie jar for
//! `md_session`, no redirects followed, every form a plain POST, A-10) and
//! the HTML scrapers the steps need (CSRF token, definition lists, the
//! switchboard table, the migration key and bundle).
//!
//! Secrets of the stack are labelled acceptance values: the hosting token,
//! the mailbox admin token, the payments API key and the webhook secret.
//! R24: the portal is wired to hosting with [`HttpHosting`] over real HTTP
//! and never to a box; the browser never talks to hosting.

use crate::inprocess::InProcessRuntime;
use crate::services::ServeHandle;
use anyhow::{anyhow, Context, Result};
use md_portal::adapters::{Hosting, HttpHosting, Processor, SimProcessor};
use md_portal::auth::Argon2Params;
use md_portal::{PaymentsMode, SignupMode};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

/// `MD_HOSTING_TOKEN` of hosting = the portal's `MD_HOSTING_TOKEN`.
pub const HOSTING_TOKEN: &str = "acceptance-hosting-token";
/// The mailbox's `MD_ADMIN_TOKEN` = hosting's `MD_MAILBOX_ADMIN_TOKEN` (R116 setup codes).
pub const MAILBOX_ADMIN_TOKEN: &str = "acceptance-mailbox-admin-token";
/// The simulator's `MD_API_KEY` = the portal's `MD_PAYMENTS_API_KEY`.
pub const PAYMENTS_API_KEY: &str = "acceptance-payments-api-key";
/// `MD_PAYMENTS_WEBHOOK_SECRET` shared by the simulator and the portal.
pub const WEBHOOK_SECRET: &str = "acceptance-webhook-secret";
/// Hosting's `MD_PUBLIC_HOST`: what the customer puts in the proxy settings.
pub const PUBLIC_HOST: &str = "127.0.0.1";
/// The password every acceptance customer signs up with (≥ 12 chars).
pub const CUSTOMER_PASSWORD: &str = "correct horse battery staple";

async fn bind_ephemeral() -> Result<TcpListener> {
    TcpListener::bind("127.0.0.1:0").await.context("bind 127.0.0.1:0")
}

/// The portal's per-scenario options (`MD_SIGNUP_MODE`, `MD_INVITE_CODES`).
#[derive(Clone, Debug)]
pub struct PortalOptions {
    /// A-13: `invited` (default) or `open`.
    pub signup_mode: SignupMode,
    /// Seed invite codes.
    pub invite_codes: Vec<String>,
    /// `MD_PAYMENTS_MODE`: `sim` (default, the payments simulator) or `stub` (test payments
    /// inside the portal, `/pay/test/…`).
    pub payments_mode: PaymentsMode,
}

impl Default for PortalOptions {
    fn default() -> Self {
        Self { signup_mode: SignupMode::Invited, invite_codes: Vec::new(), payments_mode: PaymentsMode::Sim }
    }
}

/// The payments simulator (`md-payments-sim`, A-11).
pub struct PaymentsSim {
    /// Its state (sessions in memory).
    pub state: md_payments_sim::AppState,
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    serve: ServeHandle,
}

/// The hosting controller (`md-hosting`) over the [`InProcessRuntime`].
pub struct HostingCtl {
    /// Its state (`hosting.db` in memory, the runtime, the admin client).
    pub state: md_hosting::AppState,
    /// The runtime every container is started by.
    pub runtime: Arc<InProcessRuntime>,
    /// `http://127.0.0.1:<port>`.
    pub base: String,
    addr: SocketAddr,
    mailbox_base: String,
    inference_base: String,
    serve: Option<ServeHandle>,
}

fn hosting_config(mailbox_base: &str, inference_base: &str, max_customers: Option<u32>) -> md_hosting::Config {
    md_hosting::Config {
        hosting_token: HOSTING_TOKEN.to_string(),
        mailbox_url: mailbox_base.to_string(),
        mailbox_admin_token: MAILBOX_ADMIN_TOKEN.to_string(),
        public_host: PUBLIC_HOST.to_string(),
        inference_url: inference_base.to_string(),
        runtime: md_hosting::RuntimeKind::Fake,
        // The default Config has no site; every hosted scenario runs with
        // the second container (the stand-in, `site_standin`).
        site_enabled: true,
        max_customers,
        ..md_hosting::Config::default()
    }
}

impl HostingCtl {
    /// Every customer row of `hosting.db`, oldest first.
    pub fn customers(&self) -> Result<Vec<md_hosting::CustomerRow>> {
        self.state.store.customers().map_err(|e| anyhow!("hosting store: {e}"))
    }

    /// Customers that are not purged.
    pub fn live_customers(&self) -> Result<Vec<md_hosting::CustomerRow>> {
        Ok(self.customers()?.into_iter().filter(|c| c.status != md_hosting::CustomerStatus::Purged).collect())
    }

    /// Every column of every row as one text (what "the hosting database
    /// contains" means: id, ref, status, names, handle, port, credentials,
    /// token, timestamps).
    pub fn dump_text(&self) -> Result<String> {
        let mut out = String::new();
        for c in self.customers()? {
            for s in [
                c.id.as_str(),
                c.customer_ref.as_str(),
                c.status.as_str(),
                c.container_name.as_str(),
                c.volume_name.as_str(),
                c.proxy_username.as_str(),
                c.proxy_password.as_str(),
                c.mgmt_token.as_str(),
                c.created_at.as_str(),
                c.purged_at.as_deref().unwrap_or(""),
            ] {
                out.push_str(s);
                out.push('\n');
            }
            for s in [c.site_container_name.as_deref(), c.site_volume_name.as_deref(), c.site_token.as_deref(), c.site_status.as_deref()].into_iter().flatten() {
                out.push_str(s);
                out.push('\n');
            }
            if let Some(h) = &c.site_handle {
                out.push_str(&serde_json::to_string(h)?);
                out.push('\n');
            }
            out.push_str(&c.proxy_port.to_string());
            out.push('\n');
            if let Some(h) = &c.handle {
                out.push_str(&serde_json::to_string(h)?);
                out.push('\n');
            }
        }
        Ok(out)
    }
}

/// The portal (`md-portal`).
pub struct Portal {
    /// Its state (`portal.db` in memory).
    pub state: md_portal::AppState,
    /// Where it listens (kept across a restart with another sign-up mode).
    pub addr: SocketAddr,
    /// `http://127.0.0.1:<port>` — also its `MD_PUBLIC_URL`.
    pub base: String,
    /// The options it runs with.
    pub options: PortalOptions,
    serve: Option<ServeHandle>,
}

/// The whole hosting layer of one scenario.
pub struct Stack {
    /// The payments simulator.
    pub payments: PaymentsSim,
    /// The hosting controller.
    pub hosting: HostingCtl,
    /// The portal.
    pub portal: Portal,
}

fn portal_config(base: &str, options: &PortalOptions, hosting_base: &str, payments_base: &str) -> md_portal::Config {
    md_portal::Config {
        public_url: base.to_string(),
        signup_mode: options.signup_mode,
        payments_mode: options.payments_mode,
        invite_codes: options.invite_codes.clone(),
        hosting_url: hosting_base.to_string(),
        hosting_token: HOSTING_TOKEN.to_string(),
        payments_url: payments_base.to_string(),
        payments_api_key: PAYMENTS_API_KEY.to_string(),
        payments_webhook_secret: WEBHOOK_SECRET.to_string(),
        // Fast argon2id for the suite (never production).
        argon2: Argon2Params::FAST_FOR_TESTS,
        ..md_portal::Config::default()
    }
}

impl Stack {
    /// Start the three services against a running mailbox (`mailbox_base`,
    /// admin side open with [`MAILBOX_ADMIN_TOKEN`]) and inference simulator
    /// (`inference_base`); containers go under `run_dir`.
    pub async fn start(run_dir: &std::path::Path, mailbox_base: &str, inference_base: &str, options: PortalOptions) -> Result<Self> {
        // Bind every listener first: the portal needs the payments and
        // hosting URLs, the simulator needs the portal's webhook URL.
        let payments_listener = bind_ephemeral().await?;
        let payments_base = format!("http://{}", payments_listener.local_addr()?);
        let hosting_listener = bind_ephemeral().await?;
        let hosting_addr = hosting_listener.local_addr()?;
        let hosting_base = format!("http://{}", hosting_listener.local_addr()?);
        let portal_listener = bind_ephemeral().await?;
        let portal_addr = portal_listener.local_addr()?;
        let portal_base = format!("http://{portal_addr}");

        let payments_cfg = md_payments_sim::Config {
            public_url: payments_base.clone(),
            portal_webhook_url: format!("{portal_base}/webhooks/payments"),
            webhook_secret: WEBHOOK_SECRET.to_string(),
            api_key: PAYMENTS_API_KEY.to_string(),
            webhook_retry_backoff: Duration::from_millis(50),
            ..md_payments_sim::Config::default()
        };
        let payments_state = md_payments_sim::AppState::new(payments_cfg);
        let payments_serve = ServeHandle::spawn(payments_listener, md_payments_sim::router(payments_state.clone()));

        let runtime = Arc::new(InProcessRuntime::new(run_dir.join("containers"))?);
        let hosting_cfg = hosting_config(mailbox_base, inference_base, None);
        let admin: Arc<dyn md_hosting::MailboxAdmin> = Arc::new(md_hosting::HttpMailboxAdmin::new(mailbox_base, MAILBOX_ADMIN_TOKEN).map_err(|e| anyhow!("mailbox admin client: {e}"))?);
        let rt: Arc<dyn md_hosting::ContainerRuntime> = runtime.clone();
        let hosting_state = md_hosting::in_memory_state(hosting_cfg, rt, admin)?;
        let hosting_serve = ServeHandle::spawn(hosting_listener, md_hosting::router(hosting_state.clone()));

        let portal_state = Self::portal_state(&portal_base, &options, &hosting_base, &payments_base).await?;
        let portal_serve = ServeHandle::spawn(portal_listener, md_portal::router(portal_state.clone()));

        Ok(Self {
            payments: PaymentsSim { state: payments_state, base: payments_base, serve: payments_serve },
            hosting: HostingCtl { state: hosting_state, runtime, base: hosting_base, addr: hosting_addr, mailbox_base: mailbox_base.to_string(), inference_base: inference_base.to_string(), serve: Some(hosting_serve) },
            portal: Portal { state: portal_state, addr: portal_addr, base: portal_base, options, serve: Some(portal_serve) },
        })
    }

    async fn portal_state(portal_base: &str, options: &PortalOptions, hosting_base: &str, payments_base: &str) -> Result<md_portal::AppState> {
        let cfg = portal_config(portal_base, options, hosting_base, payments_base);
        // Two reqwest clients (TLS roots) and the store migration: off the runner thread.
        crate::offload(move || {
            let hosting: Arc<dyn Hosting> = Arc::new(HttpHosting::new(&cfg.hosting_url, &cfg.hosting_token));
            let processor: Arc<dyn Processor> = match cfg.payments_mode {
                PaymentsMode::Sim => Arc::new(SimProcessor::new(&cfg.payments_url, &cfg.payments_api_key)),
                PaymentsMode::Stub => Arc::new(md_portal::paystub::StubProcessor::new(&cfg.public_url)),
            };
            Ok(md_portal::in_memory_state(&cfg, hosting, processor))
        })
        .await
    }

    /// Restart the portal on the same port with other options (a fresh
    /// in-memory store: accounts of the earlier mode do not carry over).
    pub async fn restart_portal(&mut self, options: PortalOptions) -> Result<()> {
        if let Some(mut s) = self.portal.serve.take() {
            s.stop().await?;
        }
        let state = Self::portal_state(&self.portal.base, &options, &self.hosting.base, &self.payments.base).await?;
        let mut last_err = None;
        for _ in 0..50 {
            match TcpListener::bind(self.portal.addr).await {
                Ok(listener) => {
                    self.portal.serve = Some(ServeHandle::spawn(listener, md_portal::router(state.clone())));
                    self.portal.state = state;
                    self.portal.options = options;
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
        Err(anyhow!("could not rebind the portal on {}: {last_err:?}", self.portal.addr))
    }

    /// Restart the hosting controller on the same port with a maximum of
    /// customers (`MD_MAX_CUSTOMERS`; `None` = the port range): a fresh in-memory
    /// `hosting.db`, so call it before any customer exists. The runtime and the
    /// portal are kept.
    pub async fn restart_hosting(&mut self, max_customers: Option<u32>) -> Result<()> {
        if let Some(mut s) = self.hosting.serve.take() {
            s.stop().await?;
        }
        let cfg = hosting_config(&self.hosting.mailbox_base, &self.hosting.inference_base, max_customers);
        let admin: Arc<dyn md_hosting::MailboxAdmin> = Arc::new(md_hosting::HttpMailboxAdmin::new(&self.hosting.mailbox_base, MAILBOX_ADMIN_TOKEN).map_err(|e| anyhow!("mailbox admin client: {e}"))?);
        let rt: Arc<dyn md_hosting::ContainerRuntime> = self.hosting.runtime.clone();
        let state = md_hosting::in_memory_state(cfg, rt, admin)?;
        let mut last_err = None;
        for _ in 0..50 {
            match TcpListener::bind(self.hosting.addr).await {
                Ok(listener) => {
                    self.hosting.serve = Some(ServeHandle::spawn(listener, md_hosting::router(state.clone())));
                    self.hosting.state = state;
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
        Err(anyhow!("could not rebind hosting on {}: {last_err:?}", self.hosting.addr))
    }

    /// Abort every server and every container (world teardown).
    pub fn abort(&self) {
        self.payments.serve.abort();
        if let Some(s) = &self.hosting.serve {
            s.abort();
        }
        if let Some(s) = &self.portal.serve {
            s.abort();
        }
        self.hosting.runtime.abort_all();
    }
}

// ----- the browser --------------------------------------------------------------

/// A browser's state: the `md_session` cookie (the workspace reqwest has no
/// cookie store; the jar is managed by hand from `Set-Cookie`).
#[derive(Clone, Debug, Default)]
pub struct Browser {
    /// The current session cookie value, if logged in.
    pub cookie: Option<String>,
}

/// What a page request came back with.
#[derive(Clone, Debug, Default)]
pub struct Page {
    /// Status.
    pub status: u16,
    /// Body.
    pub text: String,
    /// `Location` of a redirect.
    pub location: Option<String>,
    /// `Content-Type`.
    pub content_type: String,
    /// Every response header, lower-cased names.
    pub headers: Vec<(String, String)>,
}

impl Page {
    /// The first value of response header `name` (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// The redirect target as a path (an absolute URL on the portal is
    /// reduced to its path and query).
    pub fn location_path(&self) -> Option<String> {
        let loc = self.location.as_deref()?;
        if let Some(rest) = loc.strip_prefix("http://").or_else(|| loc.strip_prefix("https://")) {
            return Some(rest.find('/').map(|i| rest[i..].to_string()).unwrap_or_else(|| "/".to_string()));
        }
        Some(loc.to_string())
    }
}

/// Percent-encode form fields (`application/x-www-form-urlencoded`).
pub fn form_encode(fields: &[(&str, &str)]) -> String {
    fn enc(s: &str) -> String {
        let mut out = String::new();
        for b in s.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
                b' ' => out.push('+'),
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    }
    fields.iter().map(|(k, v)| format!("{}={}", enc(k), enc(v))).collect::<Vec<_>>().join("&")
}

/// Send one browser request: cookie attached, redirects not followed, the
/// jar updated from `Set-Cookie`.
pub async fn browse(http: &reqwest::Client, browser: &mut Browser, method: &str, url: &str, form: Option<&[(&str, &str)]>, headers: &[(&str, &str)]) -> Result<Page> {
    let body = form.map(|fields| ("application/x-www-form-urlencoded", form_encode(fields).into_bytes()));
    browse_raw(http, browser, method, url, body, headers).await
}

/// [`browse`] with an arbitrary body and `Content-Type` (the private site's JSON API).
pub async fn browse_raw(http: &reqwest::Client, browser: &mut Browser, method: &str, url: &str, body: Option<(&str, Vec<u8>)>, headers: &[(&str, &str)]) -> Result<Page> {
    let method = reqwest::Method::from_bytes(method.as_bytes()).with_context(|| format!("bad method {method:?}"))?;
    let mut req = http.request(method, url);
    if let Some(c) = &browser.cookie {
        req = req.header(reqwest::header::COOKIE, format!("{}={c}", md_portal::auth::SESSION_COOKIE));
    }
    if let Some((content_type, bytes)) = body {
        req = req.header(reqwest::header::CONTENT_TYPE, content_type).body(bytes);
    }
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let resp = req.send().await.with_context(|| format!("request to {url}"))?;
    let status = resp.status().as_u16();
    let location = resp.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()).map(str::to_owned);
    let content_type = resp.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
    let all_headers: Vec<(String, String)> = resp.headers().iter().map(|(k, v)| (k.as_str().to_ascii_lowercase(), v.to_str().unwrap_or("").to_owned())).collect();
    for sc in resp.headers().get_all(reqwest::header::SET_COOKIE) {
        let s = sc.to_str().unwrap_or("");
        if let Some(rest) = s.strip_prefix(&format!("{}=", md_portal::auth::SESSION_COOKIE)) {
            let value = rest.split(';').next().unwrap_or("");
            browser.cookie = if value.is_empty() { None } else { Some(value.to_owned()) };
        }
    }
    let text = resp.text().await.unwrap_or_default();
    Ok(Page { status, text, location, content_type, headers: all_headers })
}

// ----- HTML scraping ------------------------------------------------------------

/// Undo maud's escaping of text content.
pub fn html_unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&")
}

/// The text between `open` and `close` after `after`, if present.
fn between<'a>(hay: &'a str, after: &str, open: &str, close: &str) -> Option<&'a str> {
    let start = hay.find(after)? + after.len();
    let rest = &hay[start..];
    let o = rest.find(open)? + open.len();
    let rest = &rest[o..];
    let c = rest.find(close)?;
    Some(&rest[..c])
}

/// The session's CSRF token from any logged-in page (`<input type="hidden" name="csrf" value="…">`).
pub fn csrf_token(html: &str) -> Option<String> {
    let marker = "name=\"csrf\" value=\"";
    let i = html.find(marker)? + marker.len();
    let rest = &html[i..];
    let end = rest.find('"')?;
    Some(html_unescape(&rest[..end]))
}

/// The value of a definition-list entry rendered as `<dt>term</dt><dd><code>value</code></dd>`.
pub fn dl_code(html: &str, term: &str) -> Option<String> {
    between(html, &format!("<dt>{term}</dt>"), "<code>", "</code>").map(html_unescape)
}

/// The value of a definition-list entry rendered as `<dt>term</dt><dd><span class="secret">value</span></dd>`.
pub fn dl_secret(html: &str, term: &str) -> Option<String> {
    between(html, &format!("<dt>{term}</dt>"), "<span class=\"secret\"", "</span>").and_then(|s| s.split_once('>').map(|(_, v)| html_unescape(v)))
}

/// The gates of one switchboard row of the dashboard, in column order
/// (egress, capture, refine_and_sell), or `None` when the class is not listed.
pub fn dashboard_gates(html: &str, class: &str) -> Option<Vec<bool>> {
    // The notices table lists classes too; the switchboard table follows its heading.
    let board = &html[html.find("<h2>Switchboard</h2>")?..];
    let marker = format!("<td><code>{class}</code></td>");
    let start = board.find(&marker)? + marker.len();
    let row = &board[start..];
    let row = &row[..row.find("</tr>")?];
    let mut gates = Vec::new();
    let mut rest = row;
    while let Some(i) = rest.find("<span class=\"o") {
        let after = &rest[i + "<span class=\"o".len()..];
        if after.starts_with("n\"") {
            gates.push(true);
        } else if after.starts_with("ff\"") {
            gates.push(false);
        }
        rest = after;
    }
    Some(gates)
}

/// The migration key and the sealed bundle of the export page: the key from
/// `<span class="secret" id="migration-key">`, the bundle from the download
/// link's `data:application/json;base64,…` URI.
pub fn export_from_page(html: &str) -> Result<(String, serde_json::Value)> {
    use base64::Engine as _;
    let key = between(html, "id=\"migration-key\"", ">", "</span>").map(html_unescape).ok_or_else(|| anyhow!("the export page shows no migration key"))?;
    let marker = "href=\"data:application/json;base64,";
    let i = html.find(marker).ok_or_else(|| anyhow!("the export page offers no bundle download"))? + marker.len();
    let rest = &html[i..];
    let end = rest.find('"').ok_or_else(|| anyhow!("unterminated data URI"))?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(html_unescape(&rest[..end])).context("bundle data URI is not base64")?;
    let bundle: serde_json::Value = serde_json::from_slice(&bytes).context("bundle download is not JSON")?;
    Ok((key, bundle))
}
