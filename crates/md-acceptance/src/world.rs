//! The cucumber `World`: one per scenario, fresh temp dir, services started
//! lazily by their `Given a running …` step and torn down on drop (R84).
//!
//! Which mailbox a box talks to follows the brief's "pick per scenario
//! whichever the feature's Given steps imply": a `@device` feature's box
//! runs against `testing::FakeMailbox` (up once "a running mailbox service"
//! was declared, otherwise unreachable, i.e. no mailbox in the scenario's
//! world); every other feature gets the real in-process HTTP mailbox.

use crate::hosted::{self, Browser, Page, PortalOptions, Stack};
use crate::proxy_client::Origin;
use crate::services::{BoxOptions, Layer1, LocalDefender, Mailbox, MailboxChoice, Sim, L1_TOKEN, L2_TOKEN, MGMT_TOKEN};
use crate::simbox::RegisteredBox;
use crate::Deadline;
use anyhow::{anyhow, bail, Context, Result};
use md_core::consent::ClassState;
use md_core::orecart::ConnectionMetadata;
use md_core::Envelope;
use md_localdefender::testing::RunningBox;
use md_localdefender::MailboxClient;
use serde_json::Value;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// A portal customer the feature names by alias (`"Alice"` →
/// `alice@example.test`).
#[derive(Clone, Debug)]
pub struct Customer {
    /// The alias.
    pub alias: String,
    /// The sign-up email.
    pub email: String,
    /// The proxy password the activation page showed (once, A-14).
    pub proxy_password: Option<String>,
}

/// A customer's hosted container as the suite sees it from every side:
/// the portal's row, hosting's row, and the box itself (R24: the three
/// sides are compared only here, inside the suite).
#[derive(Clone, Debug)]
pub struct ContainerRef {
    /// Hosting's customer id (the portal's `hosting_customer_id`).
    pub customer_id: String,
    /// The runtime handle id (the container name).
    pub handle_id: String,
    /// Hosting's row.
    pub row: md_hosting::CustomerRow,
    /// The box's state.
    pub state: md_localdefender::AppState,
    /// Where the box's proxy really listens.
    pub proxy_addr: SocketAddr,
    /// The box's data directory.
    pub dir: PathBuf,
}

/// What an export produced and what the exporting box looked like at that
/// moment (the import assertions compare against it, R81).
#[derive(Clone, Debug)]
pub struct ExportCapture {
    /// `bundle_id`.
    pub bundle_id: String,
    /// The migration key, shown once (A-15).
    pub migration_key: String,
    /// The sealed bundle `{ alg, nonce, ct }`.
    pub bundle: Value,
    /// Chain length of the exporting box right after the export (the chain
    /// inside the bundle ends with `bundle.exported`).
    pub chain_length: u64,
    /// The exporting box's `consent_seq`.
    pub consent_seq: u64,
    /// The exporting box's switchboard.
    pub switchboard: BTreeMap<String, ClassState>,
    /// The exporting box's pseudonym.
    pub pseudonym: String,
    /// The exporting box's mailbox id.
    pub mailbox_id: Option<String>,
}

/// The last HTTP response a step received.
#[derive(Clone, Debug, Default)]
pub struct Response {
    /// Status code.
    pub status: u16,
    /// Raw body.
    pub text: String,
    /// The body as JSON, or `Null` when it is not JSON.
    pub json: Value,
}

/// The acceptance world.
#[derive(cucumber::World)]
#[world(init = Self::new)]
pub struct AcceptanceWorld {
    /// `$S/tmp/acceptance/<uuid>`: this scenario's data (removed on drop).
    pub run_dir: PathBuf,
    /// Tags of the feature being run (set by the runner's `before` hook).
    pub feature_tags: Vec<String>,
    /// Direct HTTP client (`no_proxy`).
    pub http: reqwest::Client,
    /// "Given a running mailbox service" was declared.
    pub mailbox_declared: bool,
    /// Token TTL of the mailbox to start (R67).
    pub mailbox_ttl_secs: u64,
    /// Token grace of the mailbox to start (R67).
    pub mailbox_grace_secs: u64,
    /// The real HTTP mailbox, once started.
    pub mailbox: Option<Mailbox>,
    /// Layer-1, once started.
    pub layer1: Option<Layer1>,
    /// The inference simulator, once started.
    pub sim: Option<Sim>,
    /// The local origin, once started.
    pub origin: Option<Origin>,
    /// `host:port` named by a feature → the origin's `ip:port`.
    pub dial_overrides: BTreeMap<String, String>,
    /// Box options gathered from the `Given` steps.
    pub box_opts: BoxOptions,
    /// The running box, once started.
    pub ldef: Option<LocalDefender>,
    /// Simulated boxes by alias (`"A"`, `"B"`).
    pub boxes: BTreeMap<String, RegisteredBox>,
    /// Pseudonym aliases (`"P"`) → 64 hex.
    pub pseudonyms: BTreeMap<String, String>,
    /// The last response.
    pub last: Response,
    /// The last envelope dropped (for "the same envelope again").
    pub last_envelope: Option<Envelope>,
    /// Envelopes built before a token rotation, so the grace-period drops
    /// of the R67 scenario do not pay for sealing and signing inside the
    /// grace window; consumed by the "using the new|previous token" drops.
    pub prebuilt: Vec<Envelope>,
    /// How long after the last rotation the last previous-token drop was
    /// sent (measured; named in the failure message of a status assertion).
    pub previous_token_drop_delay: Option<Duration>,
    /// Receipt of the drop before the last one.
    pub previous_receipt: Option<String>,
    /// Receipt of the last drop.
    pub last_receipt: Option<String>,
    /// Status the proxy answered the last client request with.
    pub last_proxy_status: u16,
    /// What the proxy relayed back on the last client request.
    pub last_proxy_body: Vec<u8>,
    /// The proxy's response head (status line, headers) on the last CONNECT.
    pub last_proxy_head: Vec<u8>,
    /// The notice "that notice" refers to.
    pub notice_id: Option<String>,
    /// The audit seq "that event" refers to.
    pub event_seq: Option<u64>,
    /// The transactions last listed on `/v2/transactions`.
    pub transactions: Vec<Value>,
    /// The envelope a simulated box last picked up.
    pub picked: Option<Envelope>,
    /// Its opened payload.
    pub opened: Option<Value>,
    /// The OreCart rows last asserted on ("that row").
    pub rows: Vec<ConnectionMetadata>,
    /// A counter for distinct message bodies.
    pub counter: u64,
    /// The probe class used to append audit events exists on the board.
    pub probe_class_ready: bool,
    /// Increment 2 (R116): the hosting layer — payments simulator, hosting
    /// controller with the in-process runtime, portal — once started.
    pub stack: Option<Stack>,
    /// Browser client that does not follow redirects (the pages' 303s are
    /// asserted on).
    pub http_nr: reqwest::Client,
    /// One browser per actor: `"the visitor"` or a customer alias.
    pub browsers: BTreeMap<String, Browser>,
    /// Customers by alias.
    pub customers: BTreeMap<String, Customer>,
    /// The last page a browser received.
    pub page: Page,
    /// Pages fetched by the "every portal page" sweep: `(path, body)`.
    pub swept_pages: Vec<(String, String)>,
    /// The last checkout session id per customer alias.
    pub checkout_sessions: BTreeMap<String, String>,
    /// The fresh LocalDefender awaiting its bundle (R81), once started.
    pub fresh_box: Option<RunningBox>,
    /// The last export (from the box's management API or the portal).
    pub export: Option<ExportCapture>,
    /// Numbers a scenario noted to compare later (`chain:<alias>`, `calls:<alias>`).
    pub notes: BTreeMap<String, u64>,
}

impl std::fmt::Debug for AcceptanceWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcceptanceWorld")
            .field("run_dir", &self.run_dir)
            .field("feature_tags", &self.feature_tags)
            .field("mailbox", &self.mailbox.as_ref().map(|m| m.base.clone()))
            .field("layer1", &self.layer1.as_ref().map(|l| l.base.clone()))
            .field("box_mgmt", &self.ldef.as_ref().map(|b| b.mgmt_base.clone()))
            .field("boxes", &self.boxes)
            .field("last", &self.last)
            .finish_non_exhaustive()
    }
}

impl AcceptanceWorld {
    /// A fresh world: temp dir, HTTP client, nothing running yet.
    pub async fn new() -> Result<Self> {
        let run_dir = crate::acceptance_tmp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(&run_dir).with_context(|| format!("create {}", run_dir.display()))?;
        // Building a client sets up TLS roots (tens of ms): off the runner thread.
        let (http, http_nr) = crate::offload(|| {
            Ok((
                reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(15)).build()?,
                reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(30)).build()?,
            ))
        })
        .await?;
        Ok(Self {
            run_dir,
            feature_tags: Vec::new(),
            http,
            mailbox_declared: false,
            mailbox_ttl_secs: 3600,
            mailbox_grace_secs: 60,
            mailbox: None,
            layer1: None,
            sim: None,
            origin: None,
            dial_overrides: BTreeMap::new(),
            box_opts: BoxOptions::default(),
            ldef: None,
            boxes: BTreeMap::new(),
            pseudonyms: BTreeMap::new(),
            last: Response::default(),
            last_envelope: None,
            prebuilt: Vec::new(),
            previous_token_drop_delay: None,
            previous_receipt: None,
            last_receipt: None,
            last_proxy_status: 0,
            last_proxy_body: Vec::new(),
            last_proxy_head: Vec::new(),
            notice_id: None,
            event_seq: None,
            transactions: Vec::new(),
            picked: None,
            opened: None,
            rows: Vec::new(),
            counter: 0,
            probe_class_ready: false,
            stack: None,
            http_nr,
            browsers: BTreeMap::new(),
            customers: BTreeMap::new(),
            page: Page::default(),
            swept_pages: Vec::new(),
            checkout_sessions: BTreeMap::new(),
            fresh_box: None,
            export: None,
            notes: BTreeMap::new(),
        })
    }

    /// True for a `@device` feature (box against the fake mailbox).
    pub fn device_feature(&self) -> bool {
        self.feature_tags.iter().any(|t| t == "device")
    }

    /// The next distinct number.
    pub fn next_counter(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    // ----- services -------------------------------------------------------

    /// "Given a running mailbox service": the real HTTP mailbox, or — in a
    /// `@device` feature — the box's fake mailbox marked reachable.
    pub async fn ensure_mailbox(&mut self) -> Result<()> {
        self.mailbox_declared = true;
        if self.device_feature() {
            if let Some(f) = self.ldef.as_ref().and_then(|b| b.fake.as_ref()) {
                f.set_down(false);
            }
            return Ok(());
        }
        if self.mailbox.is_none() {
            self.mailbox = Some(Mailbox::start(self.mailbox_ttl_secs, self.mailbox_grace_secs).await?);
        }
        Ok(())
    }

    /// The real mailbox, which must have been declared.
    pub fn mailbox(&self) -> Result<&Mailbox> {
        self.mailbox.as_ref().ok_or_else(|| anyhow!("no running mailbox service in this scenario (add `Given a running mailbox service`)"))
    }

    /// The box's fake mailbox (device features).
    pub fn fake_mailbox(&self) -> Result<&md_localdefender::testing::FakeMailbox> {
        self.ldef.as_ref().and_then(|b| b.fake.as_deref()).ok_or_else(|| anyhow!("the box in this scenario does not run against the fake mailbox"))
    }

    /// "Given the mailbox service is stopped".
    pub async fn mailbox_stop(&mut self) -> Result<()> {
        if self.device_feature() {
            self.mailbox_declared = false;
            if let Some(f) = self.ldef.as_ref().and_then(|b| b.fake.as_ref()) {
                f.set_down(true);
            }
            return Ok(());
        }
        self.mailbox.as_mut().ok_or_else(|| anyhow!("no running mailbox service to stop"))?.stop().await
    }

    /// "When the mailbox service is started again".
    pub async fn mailbox_start_again(&mut self) -> Result<()> {
        if self.device_feature() {
            self.mailbox_declared = true;
            if let Some(f) = self.ldef.as_ref().and_then(|b| b.fake.as_ref()) {
                f.set_down(false);
            }
            return Ok(());
        }
        self.mailbox.as_mut().ok_or_else(|| anyhow!("no mailbox service to start again"))?.start_again().await
    }

    /// "Given a running layer1 service connected to the mailbox".
    pub async fn ensure_layer1(&mut self) -> Result<()> {
        if self.layer1.is_none() {
            let mailbox = self.mailbox()?;
            self.layer1 = Some(Layer1::start(mailbox).await?);
        }
        Ok(())
    }

    /// Layer-1, which must be running.
    pub fn layer1(&self) -> Result<&Layer1> {
        self.layer1.as_ref().ok_or_else(|| anyhow!("no running layer1 service in this scenario"))
    }

    /// "Given a running inference simulator" (also started with the box).
    pub async fn ensure_sim(&mut self) -> Result<String> {
        if self.sim.is_none() {
            self.sim = Some(Sim::start().await?);
        }
        Ok(self.sim.as_ref().map(|s| s.base.clone()).unwrap_or_default())
    }

    /// "Given a local plain-HTTP echo server at host:port": start the origin
    /// and make the proxy dial it for that name.
    pub async fn echo_server(&mut self, host_port: &str) -> Result<()> {
        if self.origin.is_none() {
            self.origin = Some(Origin::start().await?);
        }
        let target = self.origin.as_ref().map(|o| o.addr.to_string()).unwrap_or_default();
        let named = host_port.trim().to_ascii_lowercase();
        self.dial_overrides.insert(named.clone(), target.clone());
        if let Some(b) = &self.ldef {
            b.state.add_dial_override(&named, &target);
        }
        if let Some(s) = &self.stack {
            s.hosting.runtime.add_dial_override(&named, &target);
        }
        if let Some(f) = &self.fresh_box {
            f.state.add_dial_override(&named, &target);
        }
        Ok(())
    }

    fn mailbox_choice(&self) -> MailboxChoice {
        if self.device_feature() {
            MailboxChoice::Fake { down: !self.mailbox_declared }
        } else if let Some(m) = &self.mailbox {
            MailboxChoice::Real { base: m.base.clone() }
        } else {
            MailboxChoice::Fake { down: true }
        }
    }

    /// "Given a running localdefender …": boot the box once.
    pub async fn ensure_box(&mut self) -> Result<()> {
        if self.ldef.is_some() {
            return Ok(());
        }
        let sim = self.ensure_sim().await?;
        let choice = self.mailbox_choice();
        self.box_opts.dial_overrides = self.dial_overrides.clone();
        let dir = self.run_dir.join("box");
        self.ldef = Some(LocalDefender::start(dir, self.box_opts.clone(), choice, sim, None).await?);
        Ok(())
    }

    /// Restart the box with the current options (same data dir, same
    /// identity and session, same fake mailbox).
    pub async fn restart_box(&mut self) -> Result<()> {
        let fake = match self.ldef.take() {
            Some(old) => {
                old.stop();
                old.fake.clone()
            }
            None => None,
        };
        tokio::time::sleep(Duration::from_millis(100)).await;
        let sim = self.ensure_sim().await?;
        let choice = self.mailbox_choice();
        self.box_opts.dial_overrides = self.dial_overrides.clone();
        let dir = self.run_dir.join("box");
        self.ldef = Some(LocalDefender::start(dir, self.box_opts.clone(), choice, sim, fake).await?);
        Ok(())
    }

    /// The running box.
    pub fn ldef(&self) -> Result<&LocalDefender> {
        self.ldef.as_ref().ok_or_else(|| anyhow!("no running localdefender in this scenario"))
    }

    /// Wait until the box completed its mailbox setup (A-4).
    pub async fn wait_registered(&self, secs: u64) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            if self.ldef()?.state.session().is_some() {
                return Ok(());
            }
            if !deadline.tick().await {
                bail!("the box did not register with the mailbox within {secs} s");
            }
        }
    }

    // ----- simulated boxes and aliases -------------------------------------

    /// The simulated box registered under `alias`.
    pub fn registered(&self, alias: &str) -> Result<RegisteredBox> {
        self.boxes.get(alias).cloned().ok_or_else(|| anyhow!("no registered box with mailbox {alias:?} in this scenario"))
    }

    /// The simulated box whose pseudonym alias is `alias`.
    pub fn box_for_pseudonym(&self, alias: &str) -> Result<RegisteredBox> {
        let hex = self.pseudonym_of(alias)?;
        self.boxes.values().find(|b| b.pseudonym() == hex).cloned().ok_or_else(|| anyhow!("no registered box has pseudonym {alias:?}"))
    }

    /// Resolve a pseudonym alias (`"P"`), a literal 64-hex pseudonym, or
    /// "the box's pseudonym".
    pub fn pseudonym_of(&self, alias: &str) -> Result<String> {
        if let Some(hex) = self.pseudonyms.get(alias) {
            return Ok(hex.clone());
        }
        if alias.len() == 64 && alias.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok(alias.to_string());
        }
        Err(anyhow!("unknown pseudonym {alias:?}"))
    }

    /// "That transaction": the first of the transactions last listed.
    pub fn that_transaction(&self) -> Result<&Value> {
        self.transactions.first().ok_or_else(|| anyhow!("no transaction was listed before this step"))
    }

    /// Substitute `{pseudonym}`, `{customer_id}`, `{id}`, `{seq}` and
    /// pseudonym aliases used as whole path segments (`/internal/consent/P`).
    pub fn resolve_path(&self, path: &str) -> Result<String> {
        let mut p = path.to_string();
        if p.contains("{pseudonym}") {
            p = p.replace("{pseudonym}", self.ldef()?.pseudonym());
        }
        if p.contains("{customer_id}") {
            let id = self.that_transaction()?.get("customer_id").and_then(Value::as_str).ok_or_else(|| anyhow!("that transaction has no customer_id"))?;
            p = p.replace("{customer_id}", id);
        }
        if p.contains("{id}") {
            let id = self.notice_id.as_deref().ok_or_else(|| anyhow!("no notice was recorded before this step"))?;
            p = p.replace("{id}", id);
        }
        if p.contains("{seq}") {
            let seq = self.event_seq.ok_or_else(|| anyhow!("no audit event was recorded before this step"))?;
            p = p.replace("{seq}", &seq.to_string());
        }
        let (path_part, query) = match p.split_once('?') {
            Some((a, b)) => (a.to_string(), Some(b.to_string())),
            None => (p.clone(), None),
        };
        let resolved: Vec<String> = path_part.split('/').map(|seg| self.pseudonyms.get(seg).cloned().unwrap_or_else(|| seg.to_string())).collect();
        let mut out = resolved.join("/");
        if let Some(q) = query {
            out.push('?');
            out.push_str(&q);
        }
        Ok(out)
    }

    // ----- HTTP ------------------------------------------------------------

    /// Store a response as "the response".
    pub async fn record(&mut self, resp: reqwest::Response) -> Result<()> {
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        let json = serde_json::from_str(&text).unwrap_or(Value::Null);
        self.last = Response { status, text, json };
        Ok(())
    }

    /// Send `method path` to `base` with an optional bearer and JSON body,
    /// recording the response.
    pub async fn call(&mut self, base: &str, method: &str, path: &str, token: Option<&str>, body: Option<&str>) -> Result<()> {
        let method = reqwest::Method::from_bytes(method.as_bytes()).with_context(|| format!("bad method {method:?}"))?;
        let mut req = self.http.request(method, format!("{base}{path}"));
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        if let Some(b) = body {
            req = req.header(reqwest::header::CONTENT_TYPE, "application/json").body(b.to_string());
        }
        let resp = req.send().await.with_context(|| format!("request to {base}{path}"))?;
        self.record(resp).await
    }

    /// A management-API call as the customer (bearer `MD_MGMT_TOKEN`).
    pub async fn mgmt(&mut self, method: &str, path: &str, body: Option<&str>) -> Result<()> {
        self.mgmt_as(method, path, body, Some(MGMT_TOKEN)).await
    }

    /// A management-API call with an explicit (or no) token.
    pub async fn mgmt_as(&mut self, method: &str, path: &str, body: Option<&str>, token: Option<&str>) -> Result<()> {
        let base = self.ldef()?.mgmt_base.clone();
        let path = self.resolve_path(path)?;
        self.call(&base, method, &path, token, body).await
    }

    /// The token a Layer-1 path needs: `layer2Token` for `/v2`, `layer1Token` for `/internal`.
    pub fn layer1_token_for(path: &str) -> Option<&'static str> {
        if path.starts_with("/v2") {
            Some(L2_TOKEN)
        } else if path.starts_with("/internal") {
            Some(L1_TOKEN)
        } else {
            None
        }
    }

    /// A Layer-1 call with the token its side needs.
    pub async fn layer1_call(&mut self, method: &str, path: &str, body: Option<&str>) -> Result<()> {
        let token = Self::layer1_token_for(path);
        self.layer1_call_as(method, path, body, token).await
    }

    /// A Layer-1 call with an explicit (or no) token.
    pub async fn layer1_call_as(&mut self, method: &str, path: &str, body: Option<&str>, token: Option<&str>) -> Result<()> {
        let base = self.layer1()?.base.clone();
        let path = self.resolve_path(path)?;
        self.call(&base, method, &path, token, body).await
    }

    /// Split `"GET /path"` into method and path.
    pub fn split_call(call: &str) -> Result<(String, String)> {
        let (m, p) = call.trim().split_once(' ').ok_or_else(|| anyhow!("expected \"METHOD /path\", got {call:?}"))?;
        Ok((m.to_string(), p.trim().to_string()))
    }

    // ----- increment 2: the hosting layer (R116) ------------------------------------

    /// "Given the hosted stack is running …": the real mailbox (admin side
    /// open), Layer-1, the inference simulator, then the payments simulator,
    /// the hosting controller with the in-process runtime and the portal.
    pub async fn ensure_stack(&mut self, options: PortalOptions) -> Result<()> {
        if self.stack.is_some() {
            return Ok(());
        }
        self.ensure_mailbox().await?;
        self.ensure_layer1().await?;
        let inference = self.ensure_sim().await?;
        let mailbox_base = self.mailbox()?.base.clone();
        let stack = Stack::start(&self.run_dir, &mailbox_base, &inference, options).await?;
        for (named, target) in &self.dial_overrides {
            stack.hosting.runtime.add_dial_override(named, target);
        }
        self.stack = Some(stack);
        Ok(())
    }

    /// The hosting layer, which must be running.
    pub fn stack(&self) -> Result<&Stack> {
        self.stack.as_ref().ok_or_else(|| anyhow!("the hosted stack is not running in this scenario (add `Given the hosted stack is running …`)"))
    }

    /// The portal's base URL.
    pub fn portal_base(&self) -> Result<String> {
        Ok(self.stack()?.portal.base.clone())
    }

    /// `alias@example.test`.
    pub fn email_for(alias: &str) -> String {
        format!("{}@example.test", alias.trim().to_ascii_lowercase().replace(' ', "."))
    }

    /// The customer the feature calls `alias`, created on first mention.
    pub fn customer_mut(&mut self, alias: &str) -> &mut Customer {
        self.customers.entry(alias.to_string()).or_insert_with(|| Customer { alias: alias.to_string(), email: Self::email_for(alias), proxy_password: None })
    }

    /// The customer the feature calls `alias`, who must have been introduced.
    pub fn customer(&self, alias: &str) -> Result<&Customer> {
        self.customers.get(alias).ok_or_else(|| anyhow!("no customer {alias:?} in this scenario"))
    }

    /// One browser request as `actor` against the portal (or an absolute
    /// URL); the response is recorded as "the page" and as "the response".
    pub async fn browse(&mut self, actor: &str, method: &str, path_or_url: &str, form: Option<&[(&str, &str)]>, headers: &[(&str, &str)]) -> Result<()> {
        let url = if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") { path_or_url.to_string() } else { format!("{}{path_or_url}", self.portal_base()?) };
        let http = self.http_nr.clone();
        let browser = self.browsers.entry(actor.to_string()).or_default();
        let page = hosted::browse(&http, browser, method, &url, form, headers).await?;
        self.last = Response { status: page.status, text: page.text.clone(), json: serde_json::from_str(&page.text).unwrap_or(Value::Null) };
        self.page = page;
        Ok(())
    }

    /// [`browse`](Self::browse) with an arbitrary body and `Content-Type`.
    pub async fn browse_raw(&mut self, actor: &str, method: &str, path_or_url: &str, body: Option<(&str, Vec<u8>)>, headers: &[(&str, &str)]) -> Result<()> {
        let url = if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") { path_or_url.to_string() } else { format!("{}{path_or_url}", self.portal_base()?) };
        let http = self.http_nr.clone();
        let browser = self.browsers.entry(actor.to_string()).or_default();
        let page = hosted::browse_raw(&http, browser, method, &url, body, headers).await?;
        self.last = Response { status: page.status, text: page.text.clone(), json: serde_json::from_str(&page.text).unwrap_or(Value::Null) };
        self.page = page;
        Ok(())
    }

    /// The session's CSRF token of `actor`, scraped from the account page.
    pub async fn csrf(&mut self, actor: &str) -> Result<String> {
        self.browse(actor, "GET", "/account", None, &[]).await?;
        ensure_status(&self.page, 200, "the account page (needed for the CSRF token)")?;
        hosted::csrf_token(&self.page.text).ok_or_else(|| anyhow!("no CSRF token on the account page of {actor}"))
    }

    /// A form POST as `actor` with the session's CSRF token added.
    pub async fn post_form(&mut self, actor: &str, path: &str, fields: &[(&str, &str)]) -> Result<()> {
        let csrf = self.csrf(actor).await?;
        let mut all: Vec<(&str, &str)> = fields.to_vec();
        all.push(("csrf", csrf.as_str()));
        self.browse(actor, "POST", path, Some(&all), &[]).await
    }

    /// The hosted container of `alias`, from all three sides.
    pub fn container_of(&self, alias: &str) -> Result<ContainerRef> {
        let stack = self.stack()?;
        let email = self.customer(alias)?.email.clone();
        let store = stack.portal.state.store();
        let user = store.user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("the portal has no account for {alias}"))?;
        let container = store.live_container_for_user(&user.id).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("the portal shows no live container for {alias}"))?;
        let row = stack.hosting.state.store.customer(&container.hosting_customer_id).map_err(|e| anyhow!("hosting store: {e}"))?.ok_or_else(|| anyhow!("hosting has no customer {}", container.hosting_customer_id))?;
        let handle_id = row.handle.as_ref().map(|h| h.id.clone()).ok_or_else(|| anyhow!("hosting holds no runtime handle for {alias}'s container"))?;
        let runtime = &stack.hosting.runtime;
        let state = runtime.state(&handle_id).ok_or_else(|| anyhow!("no in-process container {handle_id} for {alias}"))?;
        let proxy_addr = runtime.proxy_addr(&handle_id).ok_or_else(|| anyhow!("no proxy listener for {handle_id}"))?;
        let dir = runtime.data_dir(&handle_id).ok_or_else(|| anyhow!("no data directory for {handle_id}"))?;
        Ok(ContainerRef { customer_id: container.hosting_customer_id, handle_id, row, state, proxy_addr, dir })
    }

    /// The (purged) hosting customer id of `alias`'s last container, live or not.
    pub fn last_container_customer_id(&self, alias: &str) -> Result<String> {
        let stack = self.stack()?;
        let email = self.customer(alias)?.email.clone();
        let store = stack.portal.state.store();
        let user = store.user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("the portal has no account for {alias}"))?;
        let containers = store.containers_for_user(&user.id).map_err(|e| anyhow!("portal store: {e}"))?;
        containers.last().map(|c| c.hosting_customer_id.clone()).ok_or_else(|| anyhow!("the portal holds no container row for {alias}"))
    }

    /// Wait until `state` holds a mailbox session (A-4 setup done).
    pub async fn wait_state_registered(state: &md_localdefender::AppState, secs: u64) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            if state.session().is_some() {
                return Ok(());
            }
            if !deadline.tick().await {
                bail!("the box did not register with the mailbox within {secs} s");
            }
        }
    }

    /// The mailbox client a fresh LocalDefender uses: the running box's fake
    /// in a `@device` feature (same mailbox, R81), else the real mailbox.
    pub fn fresh_box_mailbox_client(&self) -> Result<Arc<dyn MailboxClient>> {
        if let Some(f) = self.ldef.as_ref().and_then(|b| b.fake.clone()) {
            return Ok(f);
        }
        let base = self.mailbox()?.base.clone();
        Ok(Arc::new(md_localdefender::ReqwestMailbox::new(&base).map_err(|e| anyhow!("mailbox client: {e}"))?))
    }

    /// The fresh LocalDefender, which must have been started.
    pub fn fresh_box(&self) -> Result<&RunningBox> {
        self.fresh_box.as_ref().ok_or_else(|| anyhow!("no fresh localdefender in this scenario (add `Given a fresh localdefender awaiting import`)"))
    }

    /// The last export, which must have happened.
    pub fn export(&self) -> Result<&ExportCapture> {
        self.export.as_ref().ok_or_else(|| anyhow!("no bundle was exported before this step"))
    }

    /// Snapshot what the exporting box looks like right after an export.
    pub fn capture_export(state: &md_localdefender::AppState, export: &Value) -> Result<ExportCapture> {
        let field = |k: &str| export.get(k).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| anyhow!("the export has no {k}: {export}"));
        Ok(ExportCapture {
            bundle_id: field("bundle_id")?,
            migration_key: field("migration_key")?,
            bundle: export.get("bundle").cloned().ok_or_else(|| anyhow!("the export has no bundle"))?,
            chain_length: state.audit_len().map_err(|e| anyhow!("audit: {e}"))?,
            consent_seq: state.consent_seq(),
            switchboard: state.switchboard(),
            pseudonym: state.pseudonym().map_err(|e| anyhow!("{e}"))?.to_string(),
            mailbox_id: state.session().map(|s| s.mailbox_id),
        })
    }
}

/// Assert a page's status.
pub fn ensure_status(page: &Page, expected: u16, what: &str) -> Result<()> {
    if page.status != expected {
        bail!("{what} answered {}, expected {expected}: {}", page.status, page.text.chars().take(600).collect::<String>());
    }
    Ok(())
}

impl Drop for AcceptanceWorld {
    fn drop(&mut self) {
        if let Some(b) = &self.ldef {
            b.stop();
        }
        if let Some(f) = &self.fresh_box {
            f.stop();
        }
        if let Some(s) = &self.stack {
            s.abort();
        }
        if let Some(l) = &self.layer1 {
            l.abort();
        }
        if let Some(s) = &self.sim {
            s.abort();
        }
        if let Some(m) = &self.mailbox {
            m.abort();
        }
        if let Some(o) = &self.origin {
            o.abort();
        }
        let dir = self.run_dir.clone();
        // Let the aborted tasks unwind before the files go.
        match tokio::runtime::Handle::try_current() {
            Ok(h) => {
                h.spawn(async move {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    let _ = std::fs::remove_dir_all(&dir);
                });
            }
            Err(_) => {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
}
