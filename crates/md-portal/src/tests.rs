//! Portal tests: oneshot against the router with `FakeProcessor` + `FakeHosting` and an
//! in-memory store (BRIEF2 §5 "Tests"), plus the HTTP adapters against in-test servers.

use crate::adapters::{FakeHosting, FakeProcessor, Hosting, HttpHosting, Processor, SimProcessor};
use crate::auth::{Argon2Params, SESSION_COOKIE};
use crate::{fake_state, in_memory_state, router, AppState, Config, SignupMode};
use axum::body::{to_bytes, Body, Bytes};
use axum::http::{header, HeaderMap, Method, Request, StatusCode};
use axum::routing::{any, get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const SECRET: &str = "whsec-test-secret";
const PASSWORD: &str = "correct horse battery staple";

fn test_config(mode: SignupMode) -> Config {
    Config {
        signup_mode: mode,
        invite_codes: vec!["invite-1".to_owned(), "invite-2".to_owned()],
        payments_webhook_secret: SECRET.to_owned(),
        public_url: "http://portal.test".to_owned(),
        argon2: Argon2Params::FAST_FOR_TESTS,
        admin_email: "admin@example.com".to_owned(),
        admin_password: "admin-password-123".to_owned(),
        ..Config::default()
    }
}

/// One response.
struct Resp {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Resp {
    fn location(&self) -> String {
        self.headers.get(header::LOCATION).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned()
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
}

/// Drives the router as a browser would: keeps the session cookie, adds the CSRF token to
/// every POST, records every response body for the secret scan.
struct Harness {
    state: AppState,
    hosting: Arc<FakeHosting>,
    processor: Arc<FakeProcessor>,
    cookie: Option<String>,
    pages: Vec<(String, String)>,
}

/// The CSRF token of a rendered form.
fn scrape_csrf(html: &str) -> Option<String> {
    let marker = "name=\"csrf\" value=\"";
    let i = html.find(marker)? + marker.len();
    let rest = &html[i..];
    Some(rest[..rest.find('"')?].to_owned())
}

fn form_encode(fields: &[(&str, &str)]) -> String {
    fields.iter().map(|(k, v)| format!("{}={}", crate::error::urlencode(k), crate::error::urlencode(v))).collect::<Vec<_>>().join("&")
}

impl Harness {
    fn new(mode: SignupMode) -> Self {
        Self::with_config(test_config(mode))
    }

    fn with_config(cfg: Config) -> Self {
        let (state, hosting, processor) = fake_state(&cfg);
        Self { state, hosting, processor, cookie: None, pages: Vec::new() }
    }

    fn with_hosting(cfg: Config, hosting: Arc<FakeHosting>) -> Self {
        let processor = Arc::new(FakeProcessor::new());
        let state = in_memory_state(&cfg, hosting.clone(), processor.clone());
        Self { state, hosting, processor, cookie: None, pages: Vec::new() }
    }

    async fn send(&mut self, method: &str, uri: &str, body: Option<String>, extra: &[(&str, &str)]) -> Resp {
        let mut b = Request::builder().method(method).uri(uri);
        if let Some(c) = &self.cookie {
            b = b.header(header::COOKIE, format!("{SESSION_COOKIE}={c}"));
        }
        if body.is_some() {
            b = b.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        }
        for (k, v) in extra {
            b = b.header(*k, *v);
        }
        let req = b.body(Body::from(body.unwrap_or_default())).expect("request");
        let resp = router(self.state.clone()).oneshot(req).await.expect("router answers");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        let body = String::from_utf8_lossy(&bytes).into_owned();
        for sc in headers.get_all(header::SET_COOKIE) {
            let s = sc.to_str().unwrap_or("");
            if let Some(rest) = s.strip_prefix(&format!("{SESSION_COOKIE}=")) {
                let value = rest.split(';').next().unwrap_or("");
                self.cookie = if value.is_empty() { None } else { Some(value.to_owned()) };
            }
        }
        self.pages.push((format!("{method} {uri}"), body.clone()));
        Resp { status, headers, body }
    }

    async fn get(&mut self, uri: &str) -> Resp {
        self.send("GET", uri, None, &[]).await
    }

    fn csrf(&self) -> String {
        let c = self.cookie.as_deref().expect("logged in");
        self.state.store().session_by_cookie(c).expect("store").map(|(s, _)| s.csrf_token).expect("live session")
    }

    async fn post(&mut self, uri: &str, fields: &[(&str, &str)]) -> Resp {
        let mut all: Vec<(&str, &str)> = fields.to_vec();
        let csrf = if self.cookie.is_some() { Some(self.csrf()) } else { None };
        if let Some(c) = &csrf {
            if !fields.iter().any(|(k, _)| *k == "csrf") {
                all.push(("csrf", c.as_str()));
            }
        }
        self.send("POST", uri, Some(form_encode(&all)), &[]).await
    }

    async fn post_raw(&mut self, uri: &str, fields: &[(&str, &str)]) -> Resp {
        self.send("POST", uri, Some(form_encode(fields)), &[]).await
    }

    async fn signup(&mut self, email: &str, invite: Option<&str>) -> Resp {
        let mut f = vec![("email", email), ("password", PASSWORD)];
        if let Some(i) = invite {
            f.push(("invite_code", i));
        }
        self.post_raw("/signup", &f).await
    }

    async fn login(&mut self, email: &str) -> Resp {
        self.post_raw("/login", &[("email", email), ("password", PASSWORD)]).await
    }

    fn user_id(&self, email: &str) -> String {
        self.state.store().user_by_email(email).expect("store").expect("user").id
    }

    /// `GET /checkout/{plan}` (the confirmation page) then its CSRF'd POST → the fake session id.
    async fn start_checkout(&mut self, plan: i64) -> String {
        let r = self.get(&format!("/checkout/{plan}")).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        assert!(r.body.contains("Continue to payment"), "{}", r.body);
        let csrf = scrape_csrf(&r.body).expect("csrf on the checkout page");
        let r = self.post_raw(&format!("/checkout/{plan}"), &[("csrf", &csrf)]).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
        let loc = r.location();
        assert!(loc.starts_with("http://payments.test/checkout/cs_fake_"), "{loc}");
        loc.rsplit('/').next().expect("id").to_owned()
    }

    fn webhook_body(&self, session_id: &str, plan: u32, customer_ref: &str) -> String {
        let payment_ref = self.processor.session(session_id).and_then(|s| s.payment_ref).unwrap_or_else(|| "pay_fake_x".to_owned());
        json!({
            "type": "checkout.session.completed",
            "session_id": session_id,
            "payment_ref": payment_ref,
            "amount_cents": 900,
            "currency": "USD",
            "customer_ref": customer_ref,
            "plan_code": plan,
        })
        .to_string()
    }

    async fn webhook(&mut self, body: &str, secret: &str) -> Resp {
        let sig = crate::hmac::hmac_sha3_256_hex(secret.as_bytes(), body.as_bytes());
        let saved = self.cookie.take();
        let r = self.send("POST", "/webhooks/payments", Some(body.to_owned()), &[("x-md-signature", sig.as_str()), ("content-type", "application/json")]).await;
        self.cookie = saved;
        r
    }

    /// Checkout + fake pay + signed webhook; returns the session id.
    async fn pay_plan(&mut self, plan: i64, email: &str) -> String {
        let session_id = self.start_checkout(plan).await;
        self.processor.mark_paid(&session_id);
        let body = self.webhook_body(&session_id, plan as u32, &self.user_id(email));
        let r = self.webhook(&body, SECRET).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        session_id
    }

    /// `GET /activate` (the confirmation page) then its CSRF'd POST; returns the POST's page.
    async fn activate(&mut self) -> Resp {
        let r = self.get("/activate").await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        assert!(r.body.contains("Create my hosted LocalDefender"), "{}", r.body);
        let csrf = scrape_csrf(&r.body).expect("csrf on the activation page");
        self.post_raw("/activate", &[("csrf", &csrf)]).await
    }

    fn customer_id(&self, email: &str) -> String {
        self.hosting.customer_id_for_ref(&self.user_id(email)).expect("provisioned")
    }

    fn db_dump(&self) -> String {
        self.state.store().dump_text().expect("dump")
    }
}

const ALICE: &str = "alice@example.com";

async fn signed_up_and_logged_in(mode: SignupMode) -> Harness {
    let mut h = Harness::new(mode);
    let invite = if mode == SignupMode::Invited { Some("invite-1") } else { None };
    let r = h.signup(ALICE, invite).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    h
}

/// Sign up, pay plan 0, activate; returns the harness, the activation page and the password.
async fn activated() -> (Harness, Resp, String) {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.pay_plan(0, ALICE).await;
    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let password = h.hosting.password_of(&h.customer_id(ALICE)).expect("password");
    (h, r, password)
}

// ---------------------------------------------------------------------------
// Landing, plans, sign-up, login
// ---------------------------------------------------------------------------

#[tokio::test]
async fn landing_renders_plans_and_the_gated_notice() {
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.get("/").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.headers[header::CONTENT_TYPE].to_str().expect("ct").starts_with("text/html"));
    for needle in [
        "Own your data footprint",
        "MineDefender",
        "Hosted",
        "LocalDefender Plus",
        "9.00 USD / month",
        "249.00 USD once",
        "399.00 USD once",
        "placeholder price (Q118)",
        "invite-only until counsel's review (R63)",
        "no TLS interception",
        "href=\"/login\"",
        "href=\"/signup?plan=0\"",
        "unpkg.com/htmx.org@2.0.4",
    ] {
        assert!(r.body.contains(needle), "landing lacks {needle:?}");
    }
    let r = h.get("/plans").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("LocalDefender"));
}

#[tokio::test]
async fn start_page_is_worded_for_the_visitor_and_reads_the_browser_only_in_the_page() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.get("/").await;
    for needle in ["What brings you here?", "href=\"/?for=family\"", "id=\"reveal\"", "What MineDefender never does", "href=\"/learn\"", "Get started"] {
        assert!(r.body.contains(needle), "start page lacks {needle:?}");
    }
    assert!(!r.body.contains("Your next step"), "a visitor has no next-step panel");
    // The disclosure script only writes into the page: no request, no storage.
    for banned in ["fetch(", "XMLHttpRequest", "sendBeacon", "localStorage", "document.cookie"] {
        assert!(!r.body.contains(banned), "start page script must not use {banned:?}");
    }
    let r = h.get("/?for=family").await;
    assert!(r.body.contains("See what your family"), "{}", r.body);
    let r = h.get("/?for=privacy").await;
    assert!(r.body.contains("Check for yourself who your devices talk to"));
    let r = h.get("/?for=nonsense").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Own your data footprint"));
}

#[tokio::test]
async fn logged_in_user_sees_the_next_step_at_every_stage() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/").await;
    for needle in ["Welcome back, alice", "Your next step", "Choose a plan"] {
        assert!(r.body.contains(needle), "start page lacks {needle:?}");
    }
    assert!(!r.body.contains("What brings you here?"));
    let r = h.get("/plans").await;
    assert!(r.body.contains("Your next step"), "the plans page explains the redirect");
    h.pay_plan(0, ALICE).await;
    let r = h.get("/").await;
    assert!(r.body.contains("Create my hosted LocalDefender") && r.body.contains("href=\"/activate\""), "{}", r.body);
    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = h.get("/").await;
    assert!(r.body.contains("Set up your first device") && r.body.contains("href=\"/onboarding\""), "{}", r.body);
}

#[tokio::test]
async fn learn_page_shows_the_lessons_to_anyone() {
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.get("/learn").await;
    assert_eq!(r.status, StatusCode::OK);
    for needle in ["What connection metadata reveals", "What Tier 0 does not do", "counsel review pending"] {
        assert!(r.body.contains(needle), "learn page lacks {needle:?}");
    }
}

#[tokio::test]
async fn setup_page_needs_a_container_and_reveals_the_password_only_on_the_audited_post() {
    let mut h = Harness::new(SignupMode::Open);
    assert_eq!(h.get("/setup").await.status, StatusCode::SEE_OTHER, "a visitor is sent to log in");
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    assert_eq!(h.get("/setup").await.status, StatusCode::SEE_OTHER, "no container yet");

    let (mut h, _, password) = activated().await;
    let r = h.get("/setup").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in ["Your proxy settings", "iPhone / iPad", "Android", "Firefox", "Chrome, Edge and Safari", "action=\"/setup/reveal\""] {
        assert!(r.body.contains(needle), "setup page lacks {needle:?}");
    }
    assert!(!r.body.contains(&password), "the password is not on the plain page");
    let r = h.post_raw("/setup/reveal", &[]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "reveal needs the CSRF token");
    let r = h.post("/setup/reveal", &[]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains(&password));
    // Onboarding still carries the same instructions, and the dashboard links here.
    let r = h.get("/onboarding").await;
    assert!(r.body.contains("Where to type it") && r.body.contains("Firefox"), "{}", r.body);
}

#[tokio::test]
async fn content_pages_render_built_in_text_and_legal_pages_say_they_are_drafts() {
    let mut h = Harness::new(SignupMode::Open);
    for p in crate::content::INFO_PAGES {
        let r = h.get(p.path).await;
        assert_eq!(r.status, StatusCode::OK, "{}", p.path);
        assert!(r.body.contains(crate::content::builtin_of(p.title)), "{} lacks its heading", p.path);
        assert_eq!(r.body.contains("has not been reviewed by counsel"), p.legal, "{}", p.path);
    }
    let r = h.get("/").await;
    for link in ["href=\"/about\"", "href=\"/help\"", "href=\"/contact\"", "href=\"/privacy\"", "href=\"/terms\""] {
        assert!(r.body.contains(link), "footer lacks {link}");
    }
    assert!(h.get("/login").await.body.contains("href=\"/forgot-password\""));
}

#[tokio::test]
async fn marketing_content_is_drafted_previewed_published_and_personalised_without_a_deploy() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    // A customer cannot reach the editor.
    assert_eq!(h.get("/admin/content").await.status, StatusCode::FORBIDDEN);
    let r = h.post("/admin/content/save", &[("slot", "START-HERO-HEADLINE"), ("variant", "default"), ("body", "x"), ("action", "publish")]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    h.cookie = None;
    let r = h.post_raw("/login", &[("email", "admin@example.com"), ("password", "admin-password-123")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let r = h.get("/admin/content").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("START-HERO-HEADLINE") && r.body.contains("PRIVACY-BODY") && r.body.contains("built-in text"));
    assert!(h.get("/admin").await.body.contains("href=\"/admin/content\""));

    // The editor refuses a POST without the CSRF token, an unknown slot or variant, and a multi-line headline.
    let save = |slot: &'static str, variant: &'static str, body: &'static str, action: &'static str| {
        vec![("slot", slot), ("variant", variant), ("body", body), ("action", action)]
    };
    assert_eq!(h.post_raw("/admin/content/save", &save("START-HERO-HEADLINE", "default", "x", "publish")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/content/save", &save("NO-SUCH-SLOT", "default", "x", "publish")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post("/admin/content/save", &save("START-HERO-HEADLINE", "for:nobody", "x", "publish")).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(h.post("/admin/content/save", &save("START-HERO-HEADLINE", "default", "two\nlines", "publish")).await.status, StatusCode::BAD_REQUEST);

    // A draft is invisible to the public and visible to the admin's preview.
    let r = h.post("/admin/content/save", &save("START-HERO-HEADLINE", "default", "Draft headline <b>", "draft")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(!h.get("/").await.body.contains("Draft headline"));
    let r = h.get("/?preview=1").await;
    assert!(r.body.contains("Draft headline &lt;b&gt;"), "{}", r.body);

    // Publishing goes live on the next request; each variant is published on its own.
    h.post("/admin/content/save", &save("START-HERO-HEADLINE", "default", "Everyone headline", "publish")).await;
    h.post("/admin/content/save", &save("START-HERO-HEADLINE", "for:family", "Family headline", "publish")).await;
    h.post("/admin/content/save", &save("START-HERO-KICKER", "user:alice@example.com", "Hello {first_name}, just for you", "publish")).await;
    h.post("/admin/content/save", &save("NEXT-STEP-BODY", "state:member", "Member sentence", "publish")).await;
    h.post("/admin/content/save", &save("PRIVACY-BODY", "default", "## What we keep\n\n- **Metadata** only\n- [Contact](/contact)", "publish")).await;

    h.cookie = None; // a visitor
    let r = h.get("/").await;
    assert!(r.body.contains("Everyone headline") && !r.body.contains("Family headline"), "{}", r.body);
    assert!(h.get("/?for=family").await.body.contains("Family headline"));
    assert!(!h.get("/?preview=1").await.body.contains("Draft headline"), "preview is for admins only");
    let r = h.get("/privacy").await;
    assert!(r.body.contains("<h2>What we keep</h2>") && r.body.contains("<strong>Metadata</strong>") && r.body.contains("<a href=\"/contact\">Contact</a>"), "{}", r.body);
    assert!(!r.body.contains("has not been reviewed by counsel"), "a published legal text carries no draft notice");

    // The one person, at her stage of the journey.
    let r = h.login(ALICE).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let r = h.get("/").await;
    assert!(r.body.contains("Hello alice, just for you") && r.body.contains("Member sentence"), "{}", r.body);

    // Removing a version brings the less specific text back.
    h.cookie = None;
    h.post_raw("/login", &[("email", "admin@example.com"), ("password", "admin-password-123")]).await;
    let r = h.post("/admin/content/save", &save("START-HERO-HEADLINE", "default", "", "revert")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    h.cookie = None;
    let r = h.get("/").await;
    assert!(r.body.contains("Own your data footprint") && !r.body.contains("Everyone headline"));
}

#[tokio::test]
async fn login_forwards_a_customer_to_their_private_site_with_plain_device_steps() {
    let (mut h, _, password) = activated().await;
    let c = h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").expect("container");
    let mine = crate::private::address(&c);
    assert!(mine.starts_with("/c/") && mine.len() > 3, "{mine}");

    // Logging in lands on the private site (hosting reports a site, so the relayed one,
    // `/md/<handle>/`); `/my` is the same door from the navigation. The device guide `/c/<handle>`
    // stays reachable and is where a customer without a site lands.
    let site_home = crate::private::site_address(&c);
    h.cookie = None;
    let r = h.login(ALICE).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, site_home.clone()), "{}", r.body);
    assert_eq!(h.get("/my").await.location(), site_home);

    // No device chosen and no recognisable browser: only the device buttons.
    let r = h.get(&mine).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("Which device are you setting up?") && r.body.contains(&format!("{mine}?device=iphone")), "{}", r.body);
    assert!(!r.body.contains("Your four details"));

    // A recognised browser pre-selects its device; an explicit choice wins.
    let r = h.send("GET", &mine, None, &[("user-agent", "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)")]).await;
    assert!(r.body.contains("We think you are using this right now") && r.body.contains("Configure Proxy"), "{}", r.body);
    let r = h.send("GET", &format!("{mine}?device=windows"), None, &[("user-agent", "Mozilla/5.0 (iPhone)")]).await;
    assert!(r.body.contains("Manual proxy setup") && !r.body.contains("Configure Proxy"), "{}", r.body);

    // The steps already contain the customer's own details; the password only after the audited reveal.
    for d in crate::private::Device::ALL {
        let r = h.get(&format!("{mine}?device={}", d.slug())).await;
        assert_eq!(r.status, StatusCode::OK);
        for needle in [c.proxy_host.as_str(), c.proxy_username.as_str(), "Your four details", "Check it worked", "Show my password"] {
            assert!(r.body.contains(needle), "{} page lacks {needle:?}", d.slug());
        }
        assert!(!r.body.contains(&password), "{} page shows the password unasked", d.slug());
    }
    let reveal = format!("{mine}/reveal");
    assert_eq!(h.post_raw(&reveal, &[("device", "android")]).await.status, StatusCode::FORBIDDEN, "reveal needs the CSRF token");
    let r = h.post(&reveal, &[("device", "android")]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains(&password) && r.body.contains("Proxy hostname"), "{}", r.body);

    // Step 4 reports what the customer's own container has seen.
    let r = h.get(&format!("{mine}/check")).await;
    assert!(r.body.contains("Nothing has arrived yet"), "{}", r.body);
    h.hosting.seed_class(&h.customer_id(ALICE), "example.com", "other", 1);
    let r = h.get(&format!("{mine}/check")).await;
    assert!(r.body.contains("It works.") && r.body.contains("href=\"/app\""), "{}", r.body);

    // Nobody else's handle opens, and a visitor is sent to log in and comes back here.
    assert_eq!(h.get("/c/md-00000000").await.status, StatusCode::NOT_FOUND);
    h.cookie = None;
    let r = h.get(&mine).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert!(r.location().starts_with("/login?next="), "{}", r.location());
}

#[tokio::test]
async fn a_user_without_a_container_has_no_private_site_yet() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    assert_eq!(h.get("/my").await.location(), "/plans");
    assert_eq!(h.get("/c/anything").await.location(), "/plans");
}

#[tokio::test]
async fn landing_in_open_mode_has_no_invite_notice() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.get("/").await;
    assert!(!r.body.contains("invite-only"));
    assert!(r.body.contains("Placeholder prices (Q118)"));
    let r = h.get("/signup").await;
    assert!(!r.body.contains("name=\"invite_code\""));
}

#[tokio::test]
async fn signup_refused_without_invite_in_invited_mode() {
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.signup(ALICE, None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("invite code is required"));
    let r = h.signup(ALICE, Some("not-a-code")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("unknown or already used"));
    assert!(h.state.store().user_by_email(ALICE).expect("store").is_none());
    assert!(h.cookie.is_none());
}

#[tokio::test]
async fn signup_accepted_with_invite_and_invite_is_single_use() {
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.signup(ALICE, Some("invite-1")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/plans");
    assert!(h.cookie.is_some(), "signed up users are logged in");
    let u = h.state.store().user_by_email(ALICE).expect("store").expect("user");
    assert_eq!(u.role, "customer");
    assert!(u.password_hash.starts_with("$argon2id$"));
    // The same code cannot be used twice.
    h.cookie = None;
    let r = h.signup("bob@example.com", Some("invite-1")).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    let r = h.signup("bob@example.com", Some("invite-2")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn signup_in_open_mode_needs_no_invite_and_honours_plan() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.post_raw("/signup", &[("email", ALICE), ("password", PASSWORD), ("plan", "0")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/checkout/0");
}

#[tokio::test]
async fn signup_validation_errors_are_inline() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.post_raw("/signup", &[("email", "not-an-email"), ("password", PASSWORD)]).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("valid email"));
    let r = h.post_raw("/signup", &[("email", ALICE), ("password", "short")]).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("at least 12 characters"));
    assert!(!r.body.contains("short\""), "the password is never echoed");
    let r = h.signup(ALICE, None).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    h.cookie = None;
    let r = h.signup("Alice@Example.com", None).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("already registered"));
}

#[tokio::test]
async fn login_sets_cookie_and_logout_clears_it() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.cookie = None;
    let r = h.get("/account").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/login?next=/account");

    let r = h.login(ALICE).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), "/plans", "no subscription yet → plans");
    let set_cookie = r.headers[header::SET_COOKIE].to_str().expect("cookie").to_owned();
    assert!(set_cookie.starts_with("md_session="));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    assert!(set_cookie.contains("Path=/"));
    assert!(set_cookie.contains("Max-Age=604800"));
    assert!(!set_cookie.contains("Secure"));
    let value = h.cookie.clone().expect("cookie");
    assert_eq!(value.len(), 64);
    assert!(!h.db_dump().contains(&value), "only the hash of the session id is stored");

    let r = h.get("/account").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains(ALICE));

    let r = h.post("/logout", &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let cleared = r.headers[header::SET_COOKIE].to_str().expect("cookie").to_owned();
    assert!(cleared.starts_with("md_session=;"), "{cleared}");
    assert!(cleared.contains("Max-Age=0"));
    assert!(h.cookie.is_none());
    h.cookie = Some(value);
    let r = h.get("/account").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "the old session is gone");
}

#[tokio::test]
async fn login_wrong_password_is_401_without_detail() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.cookie = None;
    let r = h.post_raw("/login", &[("email", ALICE), ("password", "wrong password here")]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert!(r.body.contains("Wrong email or password"));
    let r = h.post_raw("/login", &[("email", "nobody@example.com"), ("password", PASSWORD)]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert!(r.body.contains("Wrong email or password"));
    assert!(h.cookie.is_none());
}

#[tokio::test]
async fn session_expiry_logs_out() {
    let mut h = Harness::with_config(Config { session_ttl_secs: 0, ..test_config(SignupMode::Open) });
    let r = h.signup(ALICE, None).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert!(h.cookie.is_some());
    let r = h.get("/account").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "an expired session is no session");
    assert!(r.location().starts_with("/login"));
    let r = h.get("/api/me/container").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "JSON under /api/");
    assert_eq!(r.json()["error"], "login_required");
}

#[tokio::test]
async fn cookie_secure_flag_follows_config() {
    let mut h = Harness::with_config(Config { cookie_secure: true, ..test_config(SignupMode::Open) });
    let r = h.signup(ALICE, None).await;
    let set_cookie = r.headers[header::SET_COOKIE].to_str().expect("cookie").to_owned();
    assert!(set_cookie.contains("; Secure"), "{set_cookie}");
}

#[tokio::test]
async fn login_next_only_accepts_local_paths() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.cookie = None;
    let r = h.post_raw("/login", &[("email", ALICE), ("password", PASSWORD), ("next", "https://evil.test/")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/plans");
    h.cookie = None;
    let r = h.post_raw("/login", &[("email", ALICE), ("password", PASSWORD), ("next", "/checkout/1")]).await;
    assert_eq!(r.location(), "/checkout/1");
}

// ---------------------------------------------------------------------------
// Checkout, webhook, return
// ---------------------------------------------------------------------------

#[tokio::test]
async fn checkout_creates_pending_and_redirects_to_the_processor() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.start_checkout(0).await;
    let created = h.processor.created();
    assert_eq!(created.len(), 1);
    assert_eq!(created[0].amount_cents, 900);
    assert_eq!(created[0].currency, "USD");
    assert_eq!(created[0].plan_code, 0);
    assert_eq!(created[0].customer_ref, h.user_id(ALICE));
    assert_eq!(created[0].success_url, "http://portal.test/checkout/return");
    assert_eq!(created[0].cancel_url, "http://portal.test/plans?notice=cancelled");
    let sub = h.state.store().subscription_by_checkout(&session_id).expect("store").expect("subscription");
    assert_eq!(sub.status, "pending_payment");
    assert_eq!(sub.plan_code, 0);
    assert!(h.hosting.provisioned().is_empty(), "no container before activation (R116)");
}

#[tokio::test]
async fn checkout_requires_login_and_a_known_plan() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.get("/checkout/0").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/login?next=/checkout/0");
    let r = h.get("/checkout/7").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/checkout/7").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert!(h.processor.created().is_empty());
    // The GET only confirms (QA2 F2); the POST needs the CSRF token.
    let r = h.get("/checkout/0").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Continue to payment") && r.body.contains("Hosted") && r.body.contains("placeholder price (Q118)"));
    assert!(h.processor.created().is_empty(), "GET /checkout creates nothing");
    assert!(h.state.store().subscriptions_for_user(&h.user_id(ALICE)).expect("store").is_empty());
    let r = h.post_raw("/checkout/0", &[]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(h.processor.created().is_empty());
    let r = h.post("/checkout/0", &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(h.processor.created().len(), 1);
}

#[tokio::test]
async fn webhook_with_bad_signature_is_401() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.start_checkout(0).await;
    h.processor.mark_paid(&session_id);
    let body = h.webhook_body(&session_id, 0, &h.user_id(ALICE));
    let r = h.webhook(&body, "wrong-secret").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = h.send("POST", "/webhooks/payments", Some(body.clone()), &[("content-type", "application/json")]).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "no header");
    let sub = h.state.store().subscription_by_checkout(&session_id).expect("store").expect("sub");
    assert_eq!(sub.status, "pending_payment");
    // A closed webhook (empty secret) refuses everything.
    let mut closed = Harness::with_config(Config { payments_webhook_secret: String::new(), ..test_config(SignupMode::Open) });
    let r = closed.webhook(&body, "").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn webhook_with_good_signature_activates_once() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.start_checkout(0).await;
    h.processor.mark_paid(&session_id);
    let body = h.webhook_body(&session_id, 0, &h.user_id(ALICE));
    let r = h.webhook(&body, SECRET).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["status"], "activated");
    let sub = h.state.store().subscription_by_checkout(&session_id).expect("store").expect("sub");
    assert_eq!(sub.status, "active");
    assert!(sub.payment_ref.as_deref().unwrap_or("").starts_with("pay_fake_"));
    assert!(sub.activated_at.is_some());
    assert_eq!(h.state.store().payment_count().expect("count"), 1);
    // Redelivery is idempotent.
    let r = h.webhook(&body, SECRET).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["status"], "already_active");
    assert_eq!(h.state.store().payment_count().expect("count"), 1);
    // Unknown session and other event types are acknowledged and ignored; a mismatch is 409.
    let other = body.replace(&session_id, "cs_fake_unknown");
    let r = h.webhook(&other, SECRET).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    let mismatch = body.replace("\"plan_code\":0", "\"plan_code\":1");
    let r = h.webhook(&mismatch, SECRET).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = h.webhook(r#"{"type":"charge.refunded"}"#, SECRET).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn return_path_is_idempotent_with_the_webhook() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.pay_plan(0, ALICE).await;
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/activate");
    assert_eq!(h.state.store().payment_count().expect("count"), 1);

    // Return path alone (no webhook yet) also activates.
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.start_checkout(0).await;
    h.processor.mark_paid(&session_id);
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.location(), "/activate");
    let sub = h.state.store().subscription_by_checkout(&session_id).expect("store").expect("sub");
    assert_eq!(sub.status, "active");
    let body = h.webhook_body(&session_id, 0, &h.user_id(ALICE));
    let r = h.webhook(&body, SECRET).await;
    assert_eq!(r.json()["status"], "already_active");
    assert_eq!(h.state.store().payment_count().expect("count"), 1);
    // Someone else's session is not found.
    h.cookie = None;
    h.signup("bob@example.com", None).await;
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn return_unpaid_or_cancelled() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session_id = h.start_checkout(0).await;
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
    assert!(r.body.contains("Payment not completed"));
    h.processor.mark_cancelled(&session_id);
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.location(), "/plans?notice=cancelled");
    let sub = h.state.store().subscription_by_checkout(&session_id).expect("store").expect("sub");
    assert_eq!(sub.status, "cancelled");
    assert!(sub.cancelled_at.is_some());
    let r = h.get("/plans?notice=cancelled").await;
    assert!(r.body.contains("nothing was charged"));
}

// ---------------------------------------------------------------------------
// Activation, onboarding
// ---------------------------------------------------------------------------

#[tokio::test]
async fn activate_provisions_a_container_and_shows_the_password_once() {
    let (mut h, r, password) = activated().await;
    assert!(r.body.contains("shown only on this page"));
    let c = h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").expect("container");
    assert_eq!(c.proxy_host, "localhost");
    assert_eq!(c.proxy_port, 20000);
    assert!(c.proxy_username.starts_with("md-"));
    assert_eq!(c.hosting_customer_id, h.customer_id(ALICE));
    assert!(r.body.contains(&c.proxy_username));
    assert!(r.body.contains(&format!("<code>{}</code>", c.proxy_port)));
    assert!(r.body.contains(&password), "the password is shown once");
    assert!(!h.db_dump().contains(&password), "the password is never stored");
    assert_eq!(h.hosting.provisioned().len(), 1);
    assert_eq!(h.state.store().onboarding_step(&h.user_id(ALICE)).expect("step"), 1);

    // A second visit (GET or POST) does not provision again and does not show the password.
    let r = h.get("/activate").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("already activated"));
    assert!(!r.body.contains(&password));
    let r = h.post("/activate", &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("already activated"));
    assert!(!r.body.contains(&password));
    assert_eq!(h.hosting.provisioned().len(), 1);
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 50).expect("audit");
    assert!(audit.iter().any(|a| a.event == "container.provisioned"));
    assert!(audit.iter().any(|a| a.event == "proxy_password.shown"));
}

#[tokio::test]
async fn checkout_and_activate_gets_change_nothing_posts_do() {
    // QA2 F2: no state change on GET; the CSRF'd POST does the work.
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/checkout/0").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("action=\"/checkout/0\""));
    assert!(h.processor.created().is_empty());
    assert!(h.state.store().subscriptions_for_user(&h.user_id(ALICE)).expect("store").is_empty());
    h.pay_plan(0, ALICE).await;
    let r = h.get("/activate").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Create my hosted LocalDefender"));
    assert!(r.body.contains("action=\"/activate\""));
    assert!(h.hosting.provisioned().is_empty(), "GET /activate creates nothing");
    let r = h.get("/activate").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(h.hosting.provisioned().is_empty());
    let r = h.post_raw("/activate", &[]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(h.hosting.provisioned().is_empty());
    let r = h.post("/activate", &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Write the password down now"));
    assert_eq!(h.hosting.provisioned().len(), 1);
    // An active plan with a chosen plan already active: the GET redirects, creates nothing.
    let r = h.get("/checkout/0").await;
    assert_eq!(r.location(), "/account?notice=already");
    assert_eq!(h.processor.created().len(), 1);
}

#[tokio::test]
async fn activate_without_subscription_or_with_plan_1_does_not_provision() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/activate").await;
    assert_eq!(r.location(), "/plans?notice=no_subscription");
    h.pay_plan(1, ALICE).await;
    let r = h.get("/activate").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/account?notice=ships");
    let r = h.post("/activate", &[]).await;
    assert_eq!(r.location(), "/account?notice=ships");
    assert!(h.hosting.provisioned().is_empty(), "plan 1 ships a box; nothing is hosted");
    let r = h.get("/account?notice=ships").await;
    assert!(r.body.contains("Your LocalDefender ships"));
    assert!(r.body.contains("No hosted container"));
}

#[tokio::test]
async fn onboarding_steps_advance_by_post() {
    let (mut h, _, password) = activated().await;
    let r = h.get("/onboarding").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Step 1"));
    assert!(r.body.contains("macOS") && r.body.contains("Windows") && r.body.contains("Android"));
    assert!(r.body.contains("localhost") && r.body.contains("20000"));
    assert!(!r.body.contains(&password), "step 1 shows no password by default");

    let r = h.post("/onboarding/next", &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/onboarding");
    let r = h.get("/onboarding").await;
    assert!(r.body.contains("Step 2"));
    assert!(r.body.contains("Nothing seen yet"));
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 3);
    let r = h.get("/onboarding").await;
    assert!(r.body.contains("We saw your first connection"), "{}", r.body);
    let r = h.get("/onboarding/verify").await;
    assert!(r.body.contains("We saw your first connection"));

    let r = h.post("/onboarding/next", &[]).await;
    assert_eq!(r.location(), "/onboarding");
    let r = h.get("/onboarding").await;
    assert!(r.body.contains("Step 3"));
    assert!(r.body.contains("Egress") && r.body.contains("Capture") && r.body.contains("never sells"));
    let r = h.post("/onboarding/next", &[]).await;
    assert_eq!(r.location(), "/app");
    let r = h.get("/onboarding").await;
    assert_eq!(r.location(), "/app", "done onboarding goes to the dashboard");
}

#[tokio::test]
async fn onboarding_show_again_reveals_the_password_once_and_audits() {
    let (mut h, _, password) = activated().await;
    let r = h.post("/onboarding/reveal", &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains(&password));
    assert!(r.body.contains("shown again just this once"));
    let r = h.get("/onboarding").await;
    assert!(!r.body.contains(&password));
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 50).expect("audit");
    assert_eq!(audit.iter().filter(|a| a.event == "proxy_password.revealed").count(), 1);
    assert!(!h.db_dump().contains(&password));
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

#[tokio::test]
async fn dashboard_renders_the_switchboard_from_the_fake() {
    let (mut h, _, _) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 2);
    let r = h.get("/app").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("<code>doubleclick.net</code>"));
    assert!(r.body.contains("advertising"));
    assert!(r.body.contains("Enable egress"));
    assert!(r.body.contains("Enable capture"));
    assert!(r.body.contains("Tier 0 never sells"));
    assert!(r.body.contains("notice.raised"));
    assert!(r.body.contains("new class doubleclick.net"));
    assert!(r.body.contains("cdn.doubleclick.net"), "tracker view destinations");
    assert!(r.body.contains("counsel review pending"));
    assert!(r.body.contains("Where your data sits"));
    assert!(r.body.contains("action=\"/app/ask\""));
}

#[tokio::test]
async fn dashboard_waits_until_the_container_is_healthy() {
    let hosting = Arc::new(FakeHosting::with_status_sequence(&["provisioning", "running", "healthy"]));
    let mut h = Harness::with_hosting(test_config(SignupMode::Open), hosting);
    h.signup(ALICE, None).await;
    h.pay_plan(0, ALICE).await;
    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK);
    let r = h.get("/app").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains("Your container is starting"), "{}", r.body);
    assert!(r.body.contains("<code>running</code>"));
    let r = h.get("/app").await;
    assert!(r.body.contains("Your switchboard"), "{}", r.body);
    let c = h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").expect("c");
    assert_eq!(c.status, "healthy");
}

#[tokio::test]
async fn dashboard_without_container_redirects() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/app").await;
    assert_eq!(r.location(), "/plans");
    h.pay_plan(0, ALICE).await;
    let r = h.get("/app").await;
    assert_eq!(r.location(), "/activate");
}

#[tokio::test]
async fn switch_toggle_posts_the_right_put() {
    let (mut h, _, _) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 1);
    let r = h.post("/app/switch/doubleclick.net", &[("switch", "egress"), ("value", "on")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), "/app");
    let calls = h.hosting.mgmt_calls();
    let put = calls.iter().find(|c| c.method == "PUT").expect("a PUT reached the fake");
    assert_eq!(put.customer_id, cid);
    assert_eq!(put.path, "v1/switchboard/doubleclick.net");
    assert_eq!(put.body, Some(json!({ "egress": true })));
    assert_eq!(h.hosting.gate(&cid, "doubleclick.net", "egress"), Some(true));
    let r = h.get("/app").await;
    assert!(r.body.contains("<span class=\"on\">on</span>"));
    assert!(r.body.contains("switch.changed"));
    assert!(r.body.contains("doubleclick.net: egress on, capture off"));
    assert!(r.body.contains("Undo"));
    // Off again, and the refused forms.
    let r = h.post("/app/switch/doubleclick.net", &[("switch", "capture"), ("value", "off")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    let r = h.post("/app/switch/doubleclick.net", &[("switch", "refine_and_sell"), ("value", "on")]).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = h.post("/app/switch/unknown.example", &[("switch", "egress"), ("value", "on")]).await;
    assert_eq!(r.status, StatusCode::CONFLICT, "the box's 400 becomes a 409 page without its wording");
}

#[tokio::test]
async fn notice_action_reaches_the_fake() {
    let (mut h, _, _) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "metrics.apple.com", "telemetry", 1);
    let id = h.hosting.notice_ids(&cid).pop().expect("notice");
    let r = h.post(&format!("/app/notices/{id}/enable_capture"), &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let calls = h.hosting.mgmt_calls();
    assert!(calls.iter().any(|c| c.method == "POST" && c.path == format!("v1/notices/{id}/enable_capture")));
    assert_eq!(h.hosting.gate(&cid, "metrics.apple.com", "capture"), Some(true));
    assert!(h.hosting.notice_ids(&cid).is_empty(), "the notice is resolved");
    let r = h.post(&format!("/app/notices/{id}/explode"), &[]).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn undo_reaches_the_fake() {
    let (mut h, _, _) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 1);
    h.post("/app/switch/doubleclick.net", &[("switch", "egress"), ("value", "on")]).await;
    let seq = h.hosting.events_of(&cid).iter().find(|(_, t)| t == "switch.changed").map(|(s, _)| *s).expect("event");
    let r = h.post(&format!("/app/activity/{seq}/undo"), &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(h.hosting.mgmt_calls().iter().any(|c| c.method == "POST" && c.path == format!("v1/activity/{seq}/undo")));
    assert_eq!(h.hosting.gate(&cid, "doubleclick.net", "egress"), Some(false));
    let r = h.get("/app").await;
    assert!(r.body.contains("<code>undo</code>"));
    assert!(r.body.contains(&format!("undid #{seq}")));
    let r = h.post("/app/activity/999/undo", &[]).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn ask_reaches_the_fake_and_shows_the_answer() {
    let (mut h, _, _) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 1);
    let r = h.post("/app/ask", &[("question", "What does doubleclick.net see?")]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("Canned answer (fake box) to: What does doubleclick.net see?"));
    assert!(r.body.contains("md-canned-1"));
    let call = h.hosting.mgmt_calls().into_iter().find(|c| c.path == "v1/education/ask").expect("ask call");
    assert_eq!(call.method, "POST");
    assert_eq!(call.body, Some(json!({ "question": "What does doubleclick.net see?" })));
    let r = h.post("/app/ask", &[("question", "   ")]).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn csrf_missing_or_wrong_is_403() {
    let (mut h, _, _) = activated().await;
    let r = h.post_raw("/logout", &[]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = h.post_raw("/onboarding/next", &[("csrf", "0000")]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = h.post_raw("/app/switch/doubleclick.net", &[("switch", "egress"), ("value", "on"), ("csrf", "nope")]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(h.hosting.mgmt_calls().iter().all(|c| c.method != "PUT"));
    let r = h.post_raw("/account/migrate/confirm", &[]).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert!(h.hosting.purged().is_empty());
    assert!(h.cookie.is_some(), "still logged in");
}

// ---------------------------------------------------------------------------
// Account, upgrade, migration
// ---------------------------------------------------------------------------

#[tokio::test]
async fn account_shows_state_and_the_upgrade_path() {
    let (mut h, _, password) = activated().await;
    let r = h.get("/account").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains(ALICE));
    assert!(r.body.contains("Hosted (plan 0)"));
    assert!(r.body.contains("<code>active</code>"));
    assert!(r.body.contains("<code>healthy</code>"));
    assert!(r.body.contains("href=\"/checkout/1\""), "Upgrade to LocalDefender");
    assert!(!r.body.contains("Migrate my data"), "no box plan yet");
    assert!(!r.body.contains(&password), "no password on the account page");
    assert!(r.body.contains("container.provisioned"), "audit trail");
}

#[tokio::test]
async fn upgrade_then_export_shows_the_key_once() {
    let (mut h, _, _) = activated().await;
    h.pay_plan(1, ALICE).await;
    let r = h.get("/account").await;
    assert!(r.body.contains("Migrate my data to my LocalDefender"), "{}", r.body);
    assert!(!r.body.contains("href=\"/checkout/1\""), "no second upgrade offer");
    let r = h.post("/account/migrate/export", &[]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(h.hosting.exports(), 1);
    let key = h.hosting.migration_keys().pop().expect("key");
    assert!(r.body.contains(&key), "the key is shown");
    assert!(r.body.contains("shown only once"));
    assert!(r.body.contains("data:application/json;base64,"));
    assert!(r.body.contains("paste the key and upload the bundle"));
    assert!(r.body.contains("action=\"/account/migrate/confirm\""));
    assert!(!h.db_dump().contains(&key), "the key is stored nowhere");
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 50).expect("audit");
    let row = audit.iter().find(|a| a.event == "migration.exported").expect("audited");
    assert!(!row.detail.clone().unwrap_or_default().contains(&key));
    let r = h.get("/account").await;
    assert!(!r.body.contains(&key), "and never shown again");
    // Without a box plan, export and confirm are refused.
    let mut h2 = signed_up_and_logged_in(SignupMode::Open).await;
    h2.pay_plan(0, ALICE).await;
    h2.activate().await;
    let r = h2.post("/account/migrate/export", &[]).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(h2.hosting.exports(), 0);
}

#[tokio::test]
async fn export_with_accept_json_returns_the_bundle_object() {
    let (mut h, _, _) = activated().await;
    h.pay_plan(1, ALICE).await;
    let csrf = h.csrf();
    let r = h.send("POST", "/account/migrate/export", Some(form_encode(&[("csrf", &csrf)])), &[("accept", "application/json")]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let v = r.json();
    assert!(v["bundle_id"].as_str().unwrap_or("").starts_with("bundle-"));
    assert_eq!(v["bundle"]["alg"], "AES-256-GCM");
    assert!(v["bundle"]["ct"].is_string() && v["bundle"]["nonce"].is_string());
    assert_eq!(v["migration_key"], h.hosting.migration_keys().pop().expect("key"));
}

#[tokio::test]
async fn confirm_calls_purge_and_marks_migrated() {
    let (mut h, _, _) = activated().await;
    h.pay_plan(1, ALICE).await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 1);
    h.post("/account/migrate/export", &[]).await;
    let r = h.post("/account/migrate/confirm", &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), "/account?notice=migrated");
    assert_eq!(h.hosting.purged(), vec![cid.clone()]);
    let events = h.hosting.events_of(&cid);
    assert_eq!(events.last().map(|(_, t)| t.as_str()), Some("hosting.purge"), "hosting.purge is the box's last event");
    let subs = h.state.store().subscriptions_for_user(&h.user_id(ALICE)).expect("store");
    let plan0 = subs.iter().find(|s| s.plan_code == 0).expect("plan 0");
    assert_eq!(plan0.status, "migrated");
    let plan1 = subs.iter().find(|s| s.plan_code == 1).expect("plan 1");
    assert_eq!(plan1.status, "active");
    assert!(h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").is_none());
    let all = h.state.store().containers_for_user(&h.user_id(ALICE)).expect("store");
    assert_eq!(all[0].status, "purged");
    assert!(all[0].purged_at.is_some());
    let r = h.get("/account?notice=migrated").await;
    assert!(r.body.contains("hosting.purge"));
    assert!(r.body.contains("<code>migrated</code>"));
    assert!(r.body.contains("Purged containers"));
    // Nothing left to migrate; the dashboard has no container to show.
    let r = h.post("/account/migrate/confirm", &[]).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = h.get("/app").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/account?notice=ships");
}

// ---------------------------------------------------------------------------
// Admin, API
// ---------------------------------------------------------------------------

#[tokio::test]
async fn admin_pages_403_for_customers_and_render_for_admin() {
    let (mut h, _, password) = activated().await;
    let r = h.get("/admin").await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    h.cookie = None;
    let r = h.post_raw("/login", &[("email", "admin@example.com"), ("password", "admin-password-123")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let r = h.get("/admin").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains(ALICE));
    assert!(r.body.contains("Users (2)"));
    assert!(r.body.contains("Subscriptions (1)"));
    assert!(r.body.contains("Containers (1)"));
    assert!(r.body.contains(&h.customer_id(ALICE)));
    assert!(!r.body.contains(&password));
    for s in h.hosting.secrets() {
        assert!(!r.body.contains(&s));
    }
    let r = h.get("/admin").await;
    assert_eq!(r.status, StatusCode::OK);
    // Anonymous: redirected to log in.
    h.cookie = None;
    let r = h.get("/admin").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn api_me_container_json_and_reveal_audited() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/api/me/container").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.json()["error"], "no_container");
    h.pay_plan(0, ALICE).await;
    h.activate().await;
    let password = h.hosting.password_of(&h.customer_id(ALICE)).expect("pw");
    let r = h.get("/api/me/container").await;
    assert_eq!(r.status, StatusCode::OK);
    let v = r.json();
    assert_eq!(v["status"], "healthy");
    assert_eq!(v["proxy"]["host"], "localhost");
    assert_eq!(v["proxy"]["port"], 20000);
    assert!(v["proxy"]["username"].as_str().unwrap_or("").starts_with("md-"));
    assert!(v["proxy"].get("password").is_none());
    let r = h.get("/api/me/container?reveal=true").await;
    let v = r.json();
    assert_eq!(v["proxy"]["password"], password);
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 50).expect("audit");
    assert!(audit.iter().any(|a| a.event == "proxy_password.revealed" && a.detail.as_deref() == Some("api/me/container")));
    h.cookie = None;
    let r = h.get("/api/me/container").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn healthz_and_unknown_routes() {
    let mut h = Harness::new(SignupMode::Open);
    let r = h.get("/healthz").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["service"], "md-portal");
    assert_eq!(r.json()["version"], env!("CARGO_PKG_VERSION"));
    let r = h.get("/nope").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

// ---------------------------------------------------------------------------
// The secret scan and the full journey
// ---------------------------------------------------------------------------

#[tokio::test]
async fn no_secret_string_in_any_rendered_page() {
    let (mut h, _, password) = activated().await;
    let cid = h.customer_id(ALICE);
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 2);
    h.get("/").await;
    h.get("/plans").await;
    h.get("/account").await;
    h.get("/onboarding").await;
    h.post("/onboarding/reveal", &[]).await;
    h.post("/onboarding/next", &[]).await;
    h.get("/onboarding").await;
    h.get("/onboarding/verify").await;
    h.post("/onboarding/next", &[]).await;
    h.get("/onboarding").await;
    h.post("/onboarding/next", &[]).await;
    h.get("/app").await;
    h.post("/app/switch/doubleclick.net", &[("switch", "egress"), ("value", "on")]).await;
    h.get("/app").await;
    h.post("/app/activity/2/undo", &[]).await;
    h.post("/app/ask", &[("question", "what do they see?")]).await;
    h.get("/api/me/container").await;
    h.get("/api/me/container?reveal=true").await;
    h.pay_plan(1, ALICE).await;
    h.get("/account").await;
    h.post("/account/migrate/export", &[]).await;
    h.post("/account/migrate/confirm", &[]).await;
    h.get("/account?notice=migrated").await;
    h.get("/app").await;
    h.get("/activate").await;
    h.get("/nope").await;
    h.post_raw("/logout", &[]).await;

    let secrets = h.hosting.secrets();
    let keys = h.hosting.migration_keys();
    assert!(secrets.len() >= 4 && !keys.is_empty());
    let password_allowed = |uri: &str| uri == "POST /activate" || uri == "POST /onboarding/reveal" || uri == "GET /api/me/container?reveal=true";
    let key_allowed = |uri: &str| uri == "POST /account/migrate/export";
    let mut password_shown = 0;
    for (uri, body) in &h.pages {
        for s in &secrets {
            if keys.contains(s) && key_allowed(uri) {
                continue;
            }
            assert!(!body.contains(s), "{uri} leaks a secret ({})", &s[..10]);
        }
        if body.contains(&password) {
            assert!(password_allowed(uri), "{uri} shows the proxy password");
            password_shown += 1;
        }
    }
    assert_eq!(password_shown, 3, "activation, one audited reveal, one audited API reveal");
    let dump = h.db_dump();
    for s in secrets.iter().chain(std::iter::once(&password)) {
        assert!(!dump.contains(s), "the portal database holds a secret");
    }
    assert!(!dump.contains(h.cookie.as_deref().unwrap_or("none-set")));
}

#[tokio::test]
async fn full_journey_with_the_fakes() {
    // signup → login → checkout → webhook → activate → onboarding → dashboard switch →
    // upgrade → export (key shown once) → confirm → purge called, status migrated.
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.signup(ALICE, Some("invite-2")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    h.cookie = None;
    let r = h.login(ALICE).await;
    assert_eq!(r.location(), "/plans");

    let session_id = h.start_checkout(0).await;
    assert!(h.hosting.provisioned().is_empty(), "nothing hosted before payment and activation");
    h.processor.mark_paid(&session_id);
    let body = h.webhook_body(&session_id, 0, &h.user_id(ALICE));
    assert_eq!(h.webhook(&body, SECRET).await.json()["status"], "activated");
    let r = h.get(&format!("/checkout/return?session_id={session_id}")).await;
    assert_eq!(r.location(), "/activate");

    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK);
    let cid = h.customer_id(ALICE);
    let password = h.hosting.password_of(&cid).expect("pw");
    assert!(r.body.contains(&password));
    assert_eq!(h.hosting.provisioned(), vec![cid.clone()], "exactly one container");

    for _ in 0..3 {
        let r = h.get("/onboarding").await;
        assert_eq!(r.status, StatusCode::OK);
        h.post("/onboarding/next", &[]).await;
    }
    h.hosting.seed_class(&cid, "doubleclick.net", "advertising", 2);
    let r = h.get("/app").await;
    assert!(r.body.contains("doubleclick.net"));
    let r = h.post("/app/switch/doubleclick.net", &[("switch", "egress"), ("value", "on")]).await;
    assert_eq!(r.location(), "/app");
    assert_eq!(h.hosting.gate(&cid, "doubleclick.net", "egress"), Some(true));

    let upgrade = h.start_checkout(1).await;
    h.processor.mark_paid(&upgrade);
    let body = h.webhook_body(&upgrade, 1, &h.user_id(ALICE));
    assert_eq!(h.webhook(&body, SECRET).await.json()["status"], "activated");
    let r = h.get(&format!("/checkout/return?session_id={upgrade}")).await;
    assert_eq!(r.location(), "/activate");
    let r = h.get("/activate").await;
    assert!(r.body.contains("already activated"), "the hosted container stays until migration");

    let r = h.post("/account/migrate/export", &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    let key = h.hosting.migration_keys().pop().expect("key");
    assert!(r.body.contains(&key));
    let r = h.post("/account/migrate/confirm", &[]).await;
    assert_eq!(r.location(), "/account?notice=migrated");
    assert_eq!(h.hosting.purged(), vec![cid.clone()]);
    assert_eq!(h.hosting.events_of(&cid).last().map(|(_, t)| t.clone()), Some("hosting.purge".to_owned()));
    let subs = h.state.store().subscriptions_for_user(&h.user_id(ALICE)).expect("store");
    assert_eq!(subs.iter().find(|s| s.plan_code == 0).map(|s| s.status.as_str()), Some("migrated"));
    let r = h.get("/account").await;
    assert!(r.body.contains("<code>migrated</code>") && r.body.contains("<code>purged</code>"));
    let dump = h.db_dump();
    assert!(!dump.contains(&password) && !dump.contains(&key));
    for s in h.hosting.secrets() {
        assert!(!dump.contains(&s));
    }
}

// ---------------------------------------------------------------------------
// Store, config, HMAC
// ---------------------------------------------------------------------------

#[test]
fn migrations_are_additive_and_seed_the_plans() {
    let conn = rusqlite::Connection::open_in_memory().expect("db");
    // 1 = the portal's tables; 2 = the marketing content table; 3 = the content editors; 4 = the orders;
    // 5 = the test-payment stub's sessions (all additive).
    assert_eq!(crate::store::migrate(&conn).expect("migrate"), 6);
    assert_eq!(crate::store::migrate(&conn).expect("again"), 6);
    let store = crate::store::Store::new(conn).expect("store");
    let plans = store.list_plans().expect("plans");
    assert_eq!(plans.len(), 3);
    assert_eq!((plans[0].code, plans[0].name.as_str(), plans[0].price_cents, plans[0].period.as_str()), (0, "Hosted", 900, "monthly"));
    assert_eq!((plans[1].code, plans[1].price_cents, plans[1].period.as_str()), (1, 24900, "one_time"));
    assert_eq!((plans[2].code, plans[2].name.as_str(), plans[2].price_cents), (2, "LocalDefender Plus", 39900));
    assert!(plans.iter().all(|p| p.placeholder));
    for m in crate::store::migrations() {
        md_core::migrations::check_additive(m.version, &m.sql).expect("additive");
    }
}

#[test]
fn config_defaults_and_parsing() {
    let c = Config::default();
    assert_eq!(c.bind, "0.0.0.0:8000");
    assert_eq!(c.public_url, "http://localhost:8000");
    assert_eq!(c.signup_mode, SignupMode::Invited);
    assert_eq!(c.hosting_url, "http://hosting:8104");
    assert_eq!(c.payments_url, "http://payments-sim:8103");
    assert_eq!(c.payments_mode, crate::PaymentsMode::Sim);
    assert!(!c.cookie_secure);
    assert_eq!(c.session_ttl_secs, 7 * 24 * 3600);
    assert_eq!(SignupMode::parse("OPEN"), SignupMode::Open);
    assert_eq!(SignupMode::parse("anything"), SignupMode::Invited);
    assert_eq!(Config::parse_list(" a, ,b ,"), vec!["a", "b"]);
    let dbg = format!("{:?}", Config { admin_password: "hunter2hunter2".to_owned(), hosting_token: "tok".to_owned(), ..c });
    assert!(!dbg.contains("hunter2") && !dbg.contains("tok\""), "{dbg}");
}

#[test]
fn hmac_known_answer_matches_the_simulator() {
    let key: Vec<u8> = (0u8..32).collect();
    assert_eq!(crate::hmac::hmac_sha3_256_hex(&key, b"Sample message for keylen<blocklen"), "4fe8e202c4f058e8dddc23d8c34e467343e23555e24fc2f025d598f558f67205");
}

// ---------------------------------------------------------------------------
// The HTTP adapters against in-test servers
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Seen {
    calls: Mutex<Vec<(String, String, String, Value)>>,
}

async fn fake_hosting_server(seen: Arc<Seen>) -> String {
    let s = seen.clone();
    let record = move |method: Method, uri: axum::http::Uri, headers: HeaderMap, body: Bytes| {
        let s = s.clone();
        async move {
            let auth = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
            let json: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            let path = uri.path_and_query().map(|p| p.as_str().to_owned()).unwrap_or_default();
            s.calls.lock().expect("lock").push((method.to_string(), path.clone(), auth.clone(), json));
            if auth != "Bearer hosting-token" {
                return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "unauthorized", "message": "bearer" })));
            }
            let body = match (method.as_str(), path.as_str()) {
                ("POST", "/v1/customers") => json!({ "customer_id": "cust-1", "status": "provisioning", "proxy": { "host": "localhost", "port": 20000, "username": "md-abcd1234", "password": "pw-once" } }),
                ("GET", "/v1/customers/cust-1") => json!({ "status": "healthy", "proxy": { "host": "localhost", "port": 20000, "username": "md-abcd1234" }, "created_at": "2026-11-12T00:00:00.000Z" }),
                ("GET", "/v1/customers/cust-1?reveal=true") => json!({ "status": "healthy", "proxy": { "host": "localhost", "port": 20000, "username": "md-abcd1234", "password": "pw-once" } }),
                ("PUT", "/v1/customers/cust-1/mgmt/v1/switchboard/doubleclick.net") => json!({ "class": "doubleclick.net", "changed": true }),
                ("GET", "/v1/customers/cust-1/mgmt/v1/activity?limit=20") => json!([]),
                ("POST", "/v1/customers/cust-1/export") => json!({ "bundle_id": "b-1", "migration_key": "k", "bundle": { "alg": "AES-256-GCM", "nonce": "n", "ct": "c" }, "size_bytes": 3 }),
                ("POST", "/v1/customers/cust-1/purge") => json!({ "status": "purged", "purged_at": "2026-11-12T01:00:00.000Z" }),
                ("GET", "/v1/customers/cust-1/mgmt/v1/nope") => return (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found", "message": "no" }))),
                _ => return (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found", "message": "no" }))),
            };
            (StatusCode::OK, Json(body))
        }
    };
    let app = Router::new().route("/{*path}", any(record));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn http_hosting_adapter_matches_the_hosting_api_shapes() {
    let seen = Arc::new(Seen::default());
    let base = fake_hosting_server(seen.clone()).await;
    let h = HttpHosting::new(&format!("{base}/"), "hosting-token");

    let rec = h.provision("user-1").await.expect("provision");
    assert_eq!(rec.customer_id, "cust-1");
    assert_eq!(rec.proxy.password.as_deref(), Some("pw-once"));
    assert_eq!(rec.proxy.port, 20000);
    let st = h.status("cust-1", false).await.expect("status");
    assert_eq!(st.customer_id, "cust-1", "filled from the request when the answer omits it");
    assert_eq!(st.status, "healthy");
    assert!(st.proxy.password.is_none());
    let st = h.status("cust-1", true).await.expect("status reveal");
    assert_eq!(st.proxy.password.as_deref(), Some("pw-once"));
    let m = h.mgmt("cust-1", Method::PUT, "/v1/switchboard/doubleclick.net", Some(json!({ "egress": true }))).await.expect("mgmt");
    assert_eq!(m.status, 200);
    assert_eq!(m.body["changed"], true);
    let m = h.mgmt("cust-1", Method::GET, "v1/activity?limit=20", None).await.expect("mgmt");
    assert_eq!(m.body, json!([]));
    let m = h.mgmt("cust-1", Method::GET, "v1/nope", None).await.expect("mgmt passthrough");
    assert_eq!(m.status, 404, "box refusals pass through as status + body");
    let e = h.export("cust-1").await.expect("export");
    assert_eq!(e["bundle_id"], "b-1");
    let p = h.purge("cust-1").await.expect("purge");
    assert_eq!((p.status.as_str(), p.purged_at.as_str()), ("purged", "2026-11-12T01:00:00.000Z"));
    let err = h.status("cust-9", false).await.expect_err("404");
    assert_eq!(err, crate::adapters::HostingError::Status { status: 404, code: "not_found".to_owned() });
    let wrong = HttpHosting::new(&base, "wrong");
    let err = wrong.provision("user-1").await.expect_err("401");
    assert!(matches!(err, crate::adapters::HostingError::Status { status: 401, .. }));
    let down = HttpHosting::new("http://127.0.0.1:9", "hosting-token");
    assert_eq!(down.status("cust-1", false).await.expect_err("down"), crate::adapters::HostingError::Transport);

    let calls = seen.calls.lock().expect("lock").clone();
    assert_eq!(calls[0].0, "POST");
    assert_eq!(calls[0].1, "/v1/customers");
    assert_eq!(calls[0].3, json!({ "customer_ref": "user-1" }));
    assert!(calls.iter().take(8).all(|c| c.2 == "Bearer hosting-token"), "every call carries MD_HOSTING_TOKEN");
    assert_eq!(calls[3].1, "/v1/customers/cust-1/mgmt/v1/switchboard/doubleclick.net");
    assert_eq!(calls[3].3, json!({ "egress": true }));
}

#[tokio::test]
async fn sim_processor_adapter_matches_the_simulator_api_shapes() {
    let seen = Arc::new(Seen::default());
    let s = seen.clone();
    let app = Router::new()
        .route(
            "/v1/checkout/sessions",
            post(move |headers: HeaderMap, Json(body): Json<Value>| {
                let s = s.clone();
                async move {
                    let auth = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
                    s.calls.lock().expect("lock").push(("POST".to_owned(), "/v1/checkout/sessions".to_owned(), auth.clone(), body));
                    if auth != "Bearer api-key" {
                        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "unauthorized" })));
                    }
                    (StatusCode::CREATED, Json(json!({ "id": "cs_sim_1", "url": "http://localhost:8103/checkout/cs_sim_1", "status": "open" })))
                }
            }),
        )
        .route(
            "/v1/checkout/sessions/{id}",
            get(|axum::extract::Path(id): axum::extract::Path<String>| async move {
                if id == "cs_sim_1" {
                    (StatusCode::OK, Json(json!({ "id": "cs_sim_1", "status": "paid", "payment_ref": "pay_sim_1", "amount_cents": 900, "currency": "USD", "plan_code": 0, "customer_ref": "user-1", "created_at": "x", "webhook_attempts": 1, "webhook_delivered": true })))
                } else {
                    (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found" })))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    let p = SimProcessor::new(&format!("http://{addr}"), "api-key");
    let req = crate::adapters::CheckoutRequest {
        amount_cents: 900,
        currency: "USD".to_owned(),
        plan_code: 0,
        customer_ref: "user-1".to_owned(),
        success_url: "http://portal.test/checkout/return".to_owned(),
        cancel_url: "http://portal.test/plans".to_owned(),
    };
    let s = p.create_checkout_session(req.clone()).await.expect("create");
    assert_eq!((s.id.as_str(), s.url.as_str(), s.status.as_str()), ("cs_sim_1", "http://localhost:8103/checkout/cs_sim_1", "open"));
    let st = p.retrieve("cs_sim_1").await.expect("retrieve");
    assert_eq!(st.status, "paid");
    assert_eq!(st.payment_ref.as_deref(), Some("pay_sim_1"));
    assert_eq!(st.amount_cents, 900);
    let err = p.retrieve("cs_sim_2").await.expect_err("404");
    assert!(matches!(err, crate::adapters::ProcessorError::Status { status: 404, .. }));
    let calls = seen.calls.lock().expect("lock").clone();
    assert_eq!(calls[0].2, "Bearer api-key");
    assert_eq!(calls[0].3, serde_json::to_value(&req).expect("json"));
    let wrong = SimProcessor::new(&format!("http://{addr}"), "nope");
    assert!(matches!(wrong.create_checkout_session(req).await.expect_err("401"), crate::adapters::ProcessorError::Status { status: 401, .. }));
}

// ---------------------------------------------------------------------------
// Content slots on every page, the built-in text in the editor, the content-editor role
// ---------------------------------------------------------------------------

/// How a table row asks for its page.
enum Req {
    Get(String),
    Post(String, Vec<(&'static str, &'static str)>),
}

/// One row of the slot table: the slot, the request whose response shows it, and the text
/// that shows when nothing is published (`None`: the registry's built-in text).
struct Spec {
    slot: &'static str,
    req: Req,
    builtin: Option<String>,
}

fn get_spec(slot: &'static str, path: &str) -> Spec {
    Spec { slot, req: Req::Get(path.to_owned()), builtin: None }
}

fn with_builtin(mut s: Spec, text: String) -> Spec {
    s.builtin = Some(text);
    s
}

/// The page markup of `text` shown by a slot of this kind.
fn shown(kind: crate::content::Kind, text: &str) -> String {
    crate::content::render_text(kind, text).into_string()
}

/// Publish a unique marker for `spec.slot` (default variant), assert it shows, remove it,
/// assert the built-in text is back; also assert the built-in text shows with nothing stored.
async fn check_slot(h: &mut Harness, spec: &Spec, covered: &mut std::collections::BTreeSet<&'static str>) {
    let slot = crate::content::slot(spec.slot).unwrap_or_else(|| panic!("no slot {}", spec.slot));
    let builtin = spec.builtin.clone().or_else(|| slot.builtin.map(str::to_owned)).unwrap_or_else(|| panic!("{} needs an explicit built-in text", spec.slot));
    let expect_builtin = if builtin.is_empty() { None } else { Some(shown(slot.kind, &builtin)) };
    let marker = format!("MARKER-{}-zq", spec.slot);
    let store = h.state.store();
    assert!(crate::content::rows(store).expect("rows").iter().all(|r| r.slot != spec.slot), "{} starts with nothing stored", spec.slot);

    async fn fetch(h: &mut Harness, req: &Req) -> Resp {
        match req {
            Req::Get(p) => h.get(p).await,
            Req::Post(p, f) => h.post(p, f).await,
        }
    }

    let r = fetch(h, &spec.req).await;
    assert!(matches!(r.status.as_u16(), 200 | 202 | 503), "{}: {} {}", spec.slot, r.status, r.body);
    if let Some(b) = &expect_builtin {
        assert!(r.body.contains(b.as_str()), "{}: the page lacks its built-in text {b:?}", spec.slot);
    }
    assert!(!r.body.contains(&marker));

    crate::content::publish(h.state.store(), spec.slot, "default", &marker, "table-test").expect("publish");
    let r = fetch(h, &spec.req).await;
    assert!(r.body.contains(&marker), "{}: the published marker is not on the page\n{}", spec.slot, r.body);

    crate::content::revert(h.state.store(), spec.slot, "default").expect("revert");
    let r = fetch(h, &spec.req).await;
    assert!(!r.body.contains(&marker), "{}: the marker is still there after removing it", spec.slot);
    if let Some(b) = &expect_builtin {
        assert!(r.body.contains(b.as_str()), "{}: the built-in text did not come back", spec.slot);
    }
    covered.insert(spec.slot);
}

fn variant_text(slot: &str, variant: &str) -> String {
    crate::start::builtin_for_variant(slot, variant).unwrap_or_else(|| panic!("{slot} {variant}"))
}

#[tokio::test]
async fn every_slot_is_reachable_on_a_page_shows_a_published_marker_and_gets_its_built_in_text_back() {
    use std::collections::BTreeSet;
    let mut covered: BTreeSet<&'static str> = BTreeSet::new();

    // A visitor.
    let mut h = Harness::new(SignupMode::Open);
    let mut visitor = vec![
        with_builtin(get_spec("START-HERO-KICKER", "/"), variant_text("START-HERO-KICKER", "state:visitor")),
        with_builtin(get_spec("START-HERO-HEADLINE", "/"), variant_text("START-HERO-HEADLINE", "default")),
        with_builtin(get_spec("START-HERO-LEAD", "/"), variant_text("START-HERO-LEAD", "default")),
    ];
    for id in [
        "START-REVEAL-TITLE", "START-REVEAL-INTRO", "START-REVEAL-OUTRO", "START-HOW-TITLE", "START-HOW-1-TITLE", "START-HOW-1-BODY", "START-HOW-2-TITLE", "START-HOW-2-BODY",
        "START-HOW-3-TITLE", "START-HOW-3-BODY", "START-BENEFITS-TITLE", "START-BENEFIT-1-TITLE", "START-BENEFIT-1-BODY", "START-BENEFIT-2-TITLE", "START-BENEFIT-2-BODY",
        "START-BENEFIT-3-TITLE", "START-BENEFIT-3-BODY", "START-BENEFIT-4-TITLE", "START-BENEFIT-4-BODY", "START-PLANS-TITLE",
    ] {
        visitor.push(get_spec(id, "/"));
    }
    for id in [
        "BOX-TITLE", "BOX-LEAD", "BOX-BENEFIT-1-TITLE", "BOX-BENEFIT-1-BODY", "BOX-BENEFIT-2-TITLE", "BOX-BENEFIT-2-BODY", "BOX-BENEFIT-3-TITLE", "BOX-BENEFIT-3-BODY",
        "BOX-BENEFIT-4-TITLE", "BOX-BENEFIT-4-BODY", "BOX-MODELS-TITLE", "BOX-MODELS-INTRO", "BOX-TRANSFER-TITLE", "BOX-TRANSFER-BODY", "BOX-PACKAGE-TITLE", "BOX-PACKAGE-BODY",
    ] {
        visitor.push(get_spec(id, "/localdefender"));
    }
    visitor.push(get_spec("LEARN-TITLE", "/learn"));
    visitor.push(get_spec("LEARN-INTRO", "/learn"));
    visitor.push(get_spec("PLANS-TITLE", "/plans"));
    visitor.push(get_spec("PLANS-INTRO", "/plans"));
    for p in crate::content::INFO_PAGES {
        visitor.push(get_spec(p.title, p.path));
        visitor.push(get_spec(p.body, p.path));
    }
    visitor.push(get_spec("SIGNUP-TITLE", "/signup"));
    visitor.push(get_spec("LOGIN-TITLE", "/login"));
    for w in crate::views::NOTICE_WORDS {
        let id = crate::content::SLOTS.iter().find(|s| s.id == crate::views::notice_slot(w)).expect("notice slot").id;
        visitor.push(get_spec(id, &format!("/plans?notice={w}")));
    }
    for spec in &visitor {
        check_slot(&mut h, spec, &mut covered).await;
    }

    // Logged in, no plan yet.
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let session = h.start_checkout(0).await;
    let member = vec![
        with_builtin(get_spec("NEXT-STEP-BODY", "/"), variant_text("NEXT-STEP-BODY", "state:member")),
        get_spec("CHECKOUT-TITLE", "/checkout/0"),
        get_spec("CHECKOUT-EXPLAIN", "/checkout/0"),
        get_spec("PAYRESULT-PENDING-TITLE", &format!("/checkout/return?session_id={session}")),
        get_spec("PAYRESULT-PENDING-BODY", &format!("/checkout/return?session_id={session}")),
        get_spec("ORDER-TITLE", "/order/1"),
        get_spec("ORDER-INTRO", "/order/1"),
        get_spec("ORDER-ADDRESS-TITLE", "/order/2"),
        get_spec("ORDER-NEXT-EXPLAIN", "/order/2"),
        get_spec("ORDERSTATUS-TITLE", "/account/order"),
        get_spec("ORDERSTATUS-NONE", "/account/order"),
        get_spec("TRANSFER-TITLE", "/account/transfer"),
        get_spec("TRANSFER-UNAVAILABLE-NO-PLAN", "/account/transfer"),
        get_spec("ACCT-TITLE", "/account"),
        get_spec("ACCT-SUBSCRIPTIONS-TITLE", "/account"),
        get_spec("ACCT-CONTAINER-TITLE", "/account"),
        get_spec("ACCT-AUDIT-TITLE", "/account"),
        get_spec("DATA-TITLE", "/account/data"),
        get_spec("DATA-INTRO", "/account/data"),
        get_spec("DATA-CONNECTIONS-TITLE", "/account/data"),
        get_spec("DATA-CONNECTIONS-BODY", "/account/data"),
        get_spec("DATA-SWITCHBOARD-TITLE", "/account/data"),
        get_spec("DATA-SWITCHBOARD-BODY", "/account/data"),
        get_spec("DATA-AUDIT-TITLE", "/account/data"),
        get_spec("DATA-AUDIT-BODY", "/account/data"),
        get_spec("DATA-SITE-TITLE", "/account/data"),
        get_spec("DATA-SITE-BODY", "/account/data"),
        get_spec("DATA-ACCOUNT-TITLE", "/account/data"),
        get_spec("DATA-ACCOUNT-BODY", "/account/data"),
        get_spec("DATA-EVERYTHING-TITLE", "/account/data"),
        get_spec("DATA-EVERYTHING-BODY", "/account/data"),
        get_spec("DATA-BUNDLE-EXPLAIN", "/account/data"),
        get_spec("DATA-NO-CONTAINER", "/account/data"),
    ];
    for spec in &member {
        check_slot(&mut h, spec, &mut covered).await;
    }

    // Paid, not activated.
    h.processor.mark_paid(&session);
    let body = h.webhook_body(&session, 0, &h.user_id(ALICE));
    assert_eq!(h.webhook(&body, SECRET).await.status, StatusCode::OK);
    check_slot(&mut h, &get_spec("ACTIVATE-TITLE", "/activate"), &mut covered).await;
    // The page shown when the hosted service is full (503).
    h.hosting.set_provision_refusal(Some((409, "at_capacity")));
    for id in ["ACTIVATE-FULL-TITLE", "ACTIVATE-FULL-BODY"] {
        check_slot(&mut h, &Spec { slot: id, req: Req::Post("/activate".to_owned(), vec![]), builtin: None }, &mut covered).await;
    }
    h.hosting.set_provision_refusal(None);

    // Activated: onboarding, set-up, the private site, the dashboard, then the box plan and migration.
    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK);
    let uid = h.user_id(ALICE);
    let cust = h.customer_id(ALICE);
    let c = h.state.store().live_container_for_user(&uid).expect("store").expect("container");
    let mine = crate::private::address(&c);
    let mut stage: Vec<Spec> = vec![
        get_spec("ACTIVATE-READY-TITLE", "/activate"),
        get_spec("ONB-TITLE", "/onboarding"),
        get_spec("ONB-1-TITLE", "/onboarding"),
        get_spec("ONB-2-TITLE", "/onboarding"),
        get_spec("ONB-3-TITLE", "/onboarding"),
        get_spec("SETUP-INTRO", "/setup"),
    ];
    for id in [
        "PRIVATE-TITLE", "PRIVATE-INTRO", "PRIVATE-STEP-1-TITLE", "PRIVATE-STEP-2-TITLE", "PRIVATE-STEP-2-INTRO", "PRIVATE-STEP-3-NOTE", "PRIVATE-STEP-4-TITLE",
        "PRIVATE-CHECK-WAITING", "PRIVATE-CHECK-WAITING-NORMAL",
    ] {
        stage.push(get_spec(id, &format!("{mine}?device=iphone")));
    }
    // The htmx fragment carries the same slot text as the full page.
    stage.push(get_spec("PRIVATE-CHECK-WAITING", &format!("{mine}/check")));
    stage.push(get_spec("PRIVATE-CHECK-WAITING-NORMAL", &format!("{mine}/check")));
    stage.push(with_builtin(get_spec("PRIVATE-STEP-3-TITLE", &format!("{mine}?device=iphone")), "On your iPhone or iPad, do this".to_owned()));
    stage.push(with_builtin(get_spec("PRIVATE-STEP-3-TITLE", &format!("{mine}?device=mac")), "On your Mac, do this".to_owned()));
    for spec in &stage {
        check_slot(&mut h, spec, &mut covered).await;
    }
    // Onboarding steps 2 (nothing seen yet; the fragment too) and 3.
    h.state.store().set_onboarding_step(&uid, 2).expect("step");
    for spec in [get_spec("ONB-2-WAITING", "/onboarding"), get_spec("ONB-2-WAITING", "/onboarding/verify")] {
        check_slot(&mut h, &spec, &mut covered).await;
    }
    h.state.store().set_onboarding_step(&uid, 3).expect("step");
    for spec in [get_spec("ONB-3-EGRESS", "/onboarding"), get_spec("ONB-3-CAPTURE", "/onboarding")] {
        check_slot(&mut h, &spec, &mut covered).await;
    }
    // The dashboard of a container that has seen nothing.
    h.state.store().set_onboarding_step(&uid, 4).expect("step");
    let dash = vec![
        get_spec("DASH-TITLE", "/app"),
        get_spec("DASH-NOTICES-TITLE", "/app"),
        get_spec("DASH-NOTICES-EMPTY", "/app"),
        get_spec("DASH-SWITCH-TITLE", "/app"),
        get_spec("DASH-ACTIVITY-TITLE", "/app"),
        get_spec("DASH-ACTIVITY-EMPTY", "/app"),
        get_spec("DASH-TRACKER-TITLE", "/app"),
        get_spec("DASH-LESSONS-TITLE", "/app"),
        get_spec("DASH-ASK-TITLE", "/app"),
        get_spec("DASH-ASK-HELP", "/app"),
        Spec { slot: "ANSWER-TITLE", req: Req::Post("/app/ask".to_owned(), vec![("question", "What does it see?")]), builtin: None },
    ];
    for spec in &dash {
        check_slot(&mut h, spec, &mut covered).await;
    }
    // After the first connection arrives: "it works".
    h.hosting.seed_class(&cust, "example.com", "other", 1);
    for spec in [
        get_spec("PRIVATE-CHECK-WORKS", &format!("{mine}?device=iphone")),
        get_spec("PRIVATE-CHECK-WORKS", &format!("{mine}/check")),
        get_spec("PRIVATE-CHECK-WORKS-NEXT", &format!("{mine}?device=iphone")),
        get_spec("PRIVATE-CHECK-WORKS-NEXT", &format!("{mine}/check")),
    ] {
        check_slot(&mut h, &spec, &mut covered).await;
    }
    // A LocalDefender plan: the migrate section, the export page, then the purged history.
    h.pay_plan(1, ALICE).await;
    let migrate = vec![
        get_spec("ACCT-MIGRATE-TITLE", "/account"),
        get_spec("ACCT-MIGRATE-EXPLAIN", "/account"),
        Spec { slot: "MIGRATE-TITLE", req: Req::Post("/account/migrate/export".to_owned(), vec![]), builtin: None },
        Spec { slot: "MIGRATE-STEP-1", req: Req::Post("/account/migrate/export".to_owned(), vec![]), builtin: None },
        Spec { slot: "MIGRATE-STEP-2", req: Req::Post("/account/migrate/export".to_owned(), vec![]), builtin: None },
        Spec { slot: "MIGRATE-STEP-3", req: Req::Post("/account/migrate/export".to_owned(), vec![]), builtin: None },
    ];
    for spec in &migrate {
        check_slot(&mut h, spec, &mut covered).await;
    }
    // The order the payment placed, and the guided transfer, while a container is live.
    let mut shop = vec![get_spec("ORDERSTATUS-PLACED", "/account/order")];
    for n in 1..=4 {
        shop.push(get_spec(["TRANSFER-STEP-1-TITLE", "TRANSFER-STEP-2-TITLE", "TRANSFER-STEP-3-TITLE", "TRANSFER-STEP-4-TITLE"][n - 1], "/account/transfer"));
        shop.push(get_spec(["TRANSFER-STEP-1-BODY", "TRANSFER-STEP-2-BODY", "TRANSFER-STEP-3-BODY", "TRANSFER-STEP-4-BODY"][n - 1], "/account/transfer"));
    }
    shop.push(get_spec("TRANSFER-INTRO", "/account/transfer"));
    for spec in &shop {
        check_slot(&mut h, spec, &mut covered).await;
    }
    let order = h.state.store().latest_order_for_user(&uid).expect("store").expect("order");
    let address = crate::store::Address { full_name: "Ada".into(), line1: "1 Street".into(), city: "Town".into(), postal_code: "12345".into(), country: "Land".into(), ..Default::default() };
    assert!(h.state.store().update_order_address(order.id, &address).expect("address"));
    assert!(h.state.store().ship_order(order.id, "").expect("ship"));
    for id in ["ORDERSTATUS-SHIPPED", "ORDERSTATUS-ARRIVES-TITLE", "ORDERSTATUS-ARRIVES-BODY"] {
        check_slot(&mut h, &get_spec(id, "/account/order"), &mut covered).await;
    }
    assert!(h.state.store().deliver_order(order.id).expect("deliver"));
    check_slot(&mut h, &get_spec("ORDERSTATUS-DELIVERED", "/account/order"), &mut covered).await;
    assert_eq!(h.post("/account/migrate/confirm", &[]).await.status, StatusCode::SEE_OTHER);
    for spec in [get_spec("ORDERSTATUS-MOVED", "/account/order"), get_spec("TRANSFER-UNAVAILABLE-NOTHING", "/account/transfer")] {
        check_slot(&mut h, &spec, &mut covered).await;
    }
    check_slot(&mut h, &get_spec("ACCT-PURGED-TITLE", "/account"), &mut covered).await;

    // The container is still starting: the waiting page of the dashboard.
    let hosting = Arc::new(FakeHosting::with_status_sequence(&["running"]));
    let mut w = Harness::with_hosting(test_config(SignupMode::Open), hosting);
    w.signup(ALICE, None).await;
    w.pay_plan(0, ALICE).await;
    w.activate().await;
    for spec in [get_spec("DASH-WAIT-TITLE", "/app"), get_spec("DASH-WAIT-BODY", "/app")] {
        check_slot(&mut w, &spec, &mut covered).await;
    }

    // The container does not answer: hosting purged it behind the portal's back.
    let (mut d, _, _) = activated().await;
    let uid = d.user_id(ALICE);
    let cust = d.customer_id(ALICE);
    let c = d.state.store().live_container_for_user(&uid).expect("store").expect("container");
    let mine = crate::private::address(&c);
    d.hosting.purge(&cust).await.expect("purge at hosting");
    d.state.store().set_onboarding_step(&uid, 2).expect("step");
    for spec in [
        get_spec("PRIVATE-CHECK-STARTING", &format!("{mine}?device=iphone")),
        get_spec("PRIVATE-CHECK-STARTING", &format!("{mine}/check")),
        get_spec("ONB-2-DOWN", "/onboarding"),
        get_spec("ONB-2-DOWN", "/onboarding/verify"),
    ] {
        check_slot(&mut d, &spec, &mut covered).await;
    }

    // The test-payment page (stub mode only).
    let mut t = signed_up_stub().await;
    let id = t.stub_checkout(0).await;
    let path = format!("/pay/test/{id}");
    for slot in ["PAYSTUB-TITLE", "PAYSTUB-INTRO", "PAYSTUB-NEXT"] {
        check_slot(&mut t, &get_spec(slot, &path), &mut covered).await;
    }

    // Nothing is left out: every slot of the registry was reached on a page.
    let missing: Vec<&str> = crate::content::SLOTS.iter().map(|s| s.id).filter(|id| !covered.contains(id)).collect();
    assert!(missing.is_empty(), "slots with no page in this test: {missing:?}");
}

async fn login_as(h: &mut Harness, email: &str, password: &str) {
    h.cookie = None;
    let r = h.post_raw("/login", &[("email", email), ("password", password)]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
}

#[tokio::test]
async fn the_editor_shows_the_built_in_text_of_a_section() {
    let mut h = Harness::new(SignupMode::Open);
    login_as(&mut h, "admin@example.com", "admin-password-123").await;

    // One built-in text: shown as it is.
    let r = h.get("/admin/content/edit?slot=START-HOW-TITLE").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("Built-in text") && r.body.contains(">How it works</pre>"), "{}", r.body);
    let r = h.get("/admin/content/edit?slot=ABOUT-BODY").await;
    assert!(r.body.contains("[See how it works](/) or [read the lessons](/learn)."), "a rich built-in text is shown as its source: {}", r.body);
    let r = h.get("/admin/content/edit?slot=PLANS-INTRO").await;
    assert!(r.body.contains("empty: the page shows nothing here"), "{}", r.body);

    // Audience-dependent: the variant being edited selects the wording.
    let r = h.get("/admin/content/edit?slot=START-HERO-HEADLINE&variant=for%3Afamily").await;
    assert!(r.body.contains("depends on the audience") && r.body.contains("See what your family's devices tell the internet"), "{}", r.body);
    assert!(!r.body.contains("Own your data footprint") && !r.body.contains("Find out what the internet already knows"), "only the selected wording: {}", r.body);
    let r = h.get("/admin/content/edit?slot=START-HERO-HEADLINE&variant=default").await;
    assert!(r.body.contains("Own your data footprint") && !r.body.contains("See what your family"), "{}", r.body);
    // Stage-dependent: `state:member` selects the next-step sentence of that stage.
    let r = h.get("/admin/content/edit?slot=NEXT-STEP-BODY&variant=state%3Amember").await;
    assert!(r.body.contains("You have an account. Choose a plan") && !r.body.contains("Your plan is paid."), "{}", r.body);
    // A variant that selects none lists them all.
    let r = h.get("/admin/content/edit?slot=START-HERO-HEADLINE&variant=state%3Amember").await;
    assert!(r.body.contains("does not select one of them") && r.body.contains("for:curious") && r.body.contains("Own your data footprint"), "{}", r.body);
    let r = h.get("/admin/content/edit?slot=START-HERO-KICKER&variant=state%3Avisitor").await;
    assert!(r.body.contains("MineDefender · your data, your switches") && !r.body.contains("Welcome back"), "{}", r.body);

    // The list is grouped by page, in registry order.
    let r = h.get("/admin/content").await;
    assert!(r.body.contains("<th colspan=\"5\">Private site /c/&lt;handle&gt;</th>") && r.body.contains("PRIVATE-CHECK-WORKS"), "{}", r.body);
    let first = r.body.find("START-HERO-KICKER").expect("start");
    let later = r.body.find("DASH-TITLE").expect("dashboard");
    assert!(first < later);
}

#[tokio::test]
async fn a_published_system_message_shows_on_the_plans_page() {
    let mut h = Harness::new(SignupMode::Open);
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.post("/admin/content/save", &[("slot", "NOTICE-CANCELLED"), ("variant", "default"), ("body", "Nothing was charged, promise."), ("action", "publish")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    h.cookie = None;
    let r = h.get("/plans?notice=cancelled").await;
    assert!(r.body.contains("<div class=\"notice\">Nothing was charged, promise.</div>"), "{}", r.body);
    assert!(!r.body.contains("Payment cancelled; nothing was charged"));
    // The other messages keep their built-in text, and an unknown word shows nothing.
    assert!(h.get("/plans?notice=ships").await.body.contains("Your LocalDefender ships."));
    assert!(h.get("/login?notice=logged_out").await.body.contains("You are logged out."));
    let r = h.get("/plans?notice=nonsense").await;
    assert!(r.body.contains("<div class=\"notice\"></div>"), "an unknown word renders an empty notice, as before");
}

#[tokio::test]
async fn a_content_editor_edits_the_marketing_text_but_not_the_legal_text_and_not_the_admin_page() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let alice = h.user_id(ALICE);
    let admin = h.user_id("admin@example.com");
    let grant = format!("/admin/users/{alice}/content-editor/grant");
    let revoke = format!("/admin/users/{alice}/content-editor/revoke");

    // A customer: no editor, no navigation link, cannot grant herself the role.
    assert_eq!(h.get("/admin/content").await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.get("/admin/content/edit?slot=START-HOW-TITLE").await.status, StatusCode::FORBIDDEN);
    assert!(!h.get("/").await.body.contains("href=\"/admin/content\""));
    assert_eq!(h.post(&grant, &[]).await.status, StatusCode::FORBIDDEN, "a customer cannot grant the role");
    let save = |slot: &'static str, body: &'static str, action: &'static str| vec![("slot", slot), ("variant", "default"), ("body", body), ("action", action)];
    assert_eq!(h.post("/admin/content/save", &save("START-HOW-TITLE", "x", "publish")).await.status, StatusCode::FORBIDDEN);

    // The administrator sees a button per customer; granting needs the CSRF token.
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.get("/admin").await;
    assert!(r.body.contains(&format!("action=\"{grant}\"")) && r.body.contains("Make content editor"), "{}", r.body);
    assert!(!r.body.contains("Remove content editor"));
    assert_eq!(h.post_raw(&grant, &[]).await.status, StatusCode::FORBIDDEN, "no CSRF token, no grant");
    assert_eq!(h.post_raw(&grant, &[("csrf", "wrong")]).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/users/no-such-user/content-editor/grant", &[]).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post(&format!("/admin/users/{admin}/content-editor/grant"), &[]).await.status, StatusCode::CONFLICT, "an administrator needs no grant");
    let r = h.post(&grant, &[]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/admin"), "{}", r.body);
    let r = h.get("/admin").await;
    assert!(r.body.contains(&format!("action=\"{revoke}\"")) && r.body.contains("Remove content editor"), "{}", r.body);
    let audit = h.state.store().audit_for_user(&admin, 50).expect("audit");
    assert!(audit.iter().any(|a| a.event == "content_editor.granted" && a.detail.as_deref() == Some(ALICE)), "{audit:?}");
    assert!(h.state.store().user_by_id(&alice).expect("store").expect("user").content_editor);

    // The editor: the content pages, not the admin page; a link in the navigation; previews.
    login_as(&mut h, ALICE, PASSWORD).await;
    let r = h.get("/admin/content").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("You are a content editor") && r.body.contains("legal: administrator publishes"), "{}", r.body);
    assert!(r.body.contains("<a href=\"/admin/content\">Content</a>") && !r.body.contains("<a href=\"/admin\">Admin</a>"), "{}", r.body);
    assert_eq!(h.get("/admin").await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post(&revoke, &[]).await.status, StatusCode::FORBIDDEN, "an editor cannot revoke either");
    assert_eq!(h.post(&format!("/admin/users/{admin}/content-editor/revoke"), &[]).await.status, StatusCode::FORBIDDEN);

    // Everything but the legal texts can be published, and goes live.
    let r = h.get("/admin/content/edit?slot=START-HOW-TITLE").await;
    assert!(r.body.contains("value=\"publish\"") && r.body.contains("Save draft"), "{}", r.body);
    let r = h.post("/admin/content/save", &save("START-HOW-TITLE", "Three easy steps", "publish")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(h.get("/").await.body.contains("Three easy steps"));
    let r = h.post("/admin/content/save", &save("START-HOW-TITLE", "", "revert")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);

    // The legal texts: a draft only. The buttons are hidden and say why; the server refuses too.
    let r = h.get("/admin/content/edit?slot=PRIVACY-BODY").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(!r.body.contains("value=\"publish\"") && !r.body.contains("value=\"revert\"") && r.body.contains("value=\"draft\""), "{}", r.body);
    assert!(r.body.contains("only an administrator can publish it"), "{}", r.body);
    let r = h.post("/admin/content/save", &save("PRIVACY-BODY", "Draft privacy text from marketing", "draft")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    let r = h.post("/admin/content/save", &save("PRIVACY-BODY", "Draft privacy text from marketing", "publish")).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
    assert!(r.body.contains("administrator"), "a clear message: {}", r.body);
    assert_eq!(h.post("/admin/content/save", &save("PRIVACY-BODY", "", "revert")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/content/save", &save("TERMS-TITLE", "Terms!", "publish")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/content/save", &save("PRIVACY-BODY", "x", "draft")).await.status, StatusCode::SEE_OTHER, "drafting stays allowed");
    h.post("/admin/content/save", &save("PRIVACY-BODY", "Draft privacy text from marketing", "draft")).await;
    // The editor previews drafts; the public does not see them.
    assert!(h.get("/privacy?preview=1").await.body.contains("Draft privacy text from marketing"));
    assert!(!h.get("/privacy").await.body.contains("Draft privacy text from marketing"));
    let audit = h.state.store().audit_for_user(&alice, 50).expect("audit");
    assert!(audit.iter().any(|a| a.event == "content.published" && a.detail.as_deref() == Some("START-HOW-TITLE default")), "{audit:?}");
    assert!(audit.iter().all(|a| !(a.event == "content.published" && a.detail.as_deref().unwrap_or("").starts_with("PRIVACY"))), "{audit:?}");

    // An administrator publishes it; the editor's draft was waiting in the editor.
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.get("/admin/content/edit?slot=PRIVACY-BODY").await;
    assert!(r.body.contains("value=\"publish\"") && r.body.contains("Draft privacy text from marketing"), "{}", r.body);
    assert_eq!(h.post("/admin/content/save", &save("PRIVACY-BODY", "Counsel-approved privacy text", "publish")).await.status, StatusCode::SEE_OTHER);
    assert!(h.get("/privacy").await.body.contains("Counsel-approved privacy text"));
    assert_eq!(h.post("/admin/content/save", &save("PRIVACY-BODY", "", "revert")).await.status, StatusCode::SEE_OTHER);

    // Revoking takes the editor away on her next request.
    let r = h.post(&revoke, &[]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/admin"), "{}", r.body);
    let audit = h.state.store().audit_for_user(&admin, 50).expect("audit");
    assert!(audit.iter().any(|a| a.event == "content_editor.revoked" && a.detail.as_deref() == Some(ALICE)), "{audit:?}");
    login_as(&mut h, ALICE, PASSWORD).await;
    assert_eq!(h.get("/admin/content").await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/content/save", &save("START-HOW-TITLE", "x", "publish")).await.status, StatusCode::FORBIDDEN);
    assert!(!h.get("/privacy?preview=1").await.body.contains("Draft privacy text"), "no preview once revoked");
    assert!(!h.get("/").await.body.contains("href=\"/admin/content\""));
}

// ---------------------------------------------------------------------------
// My data (/account/data) and change password
// ---------------------------------------------------------------------------

const DATA_PARTS: [(&str, &str); 6] = [
    ("connections.csv", "text/csv"),
    ("connections.json", "application/json"),
    ("switchboard.json", "application/json"),
    ("audit-chain.json", "application/json"),
    ("account.json", "application/json"),
    ("everything.json", "application/json"),
];

/// An activated user whose box has seen two classes and a few awkward hosts.
async fn activated_with_data() -> (Harness, String, String) {
    let (h, _, password) = activated().await;
    let cust = h.customer_id(ALICE);
    h.hosting.seed_class(&cust, "example.com", "other", 2);
    h.hosting.seed_class(&cust, "tracker.test", "advertising", 1);
    h.hosting.seed_connection(&cust, "example.com", "=HYPERLINK(\"http://evil.example\")", 443, 10, 20);
    h.hosting.seed_connection(&cust, "example.com", "a,b\"c.example", 8080, 30, 40);
    h.hosting.seed_connection(&cust, "example.com", "+cmd.example", 443, 1, 2);
    (h, cust, password)
}

fn attachment_name(r: &Resp) -> String {
    r.headers.get(header::CONTENT_DISPOSITION).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned()
}

#[tokio::test]
async fn my_data_page_offers_what_exists_for_each_kind_of_user() {
    // Not logged in: sent to log in.
    let mut v = Harness::new(SignupMode::Open);
    assert_eq!(v.get("/account/data").await.status, StatusCode::SEE_OTHER);
    assert_eq!(v.get("/account/data/account.json").await.status, StatusCode::SEE_OTHER);

    // No plan, no container: only the account download, and the plain sentence.
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/account/data").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("/account/data/account.json"));
    assert!(r.body.contains("/account/data/everything.json"));
    for dead in ["connections.csv", "connections.json", "switchboard.json", "audit-chain.json"] {
        assert!(!r.body.contains(&format!("/account/data/{dead}")), "{dead} offered without a container");
    }
    assert!(r.body.contains(&shown(crate::content::Kind::Line, crate::content::builtin_of("DATA-NO-CONTAINER"))));
    assert!(r.body.contains("href=\"/account\""), "the bundle explanation links to the account page");
    // A container download without a container is refused, not empty.
    assert_eq!(h.get("/account/data/connections.csv").await.status, StatusCode::CONFLICT);
    // The account download and everything.json still work and say why there is no container.
    let e = h.get("/account/data/everything.json").await;
    assert_eq!(e.status, StatusCode::OK, "{}", e.body);
    let ej = e.json();
    assert!(ej["container"].is_null());
    assert!(ej["reason"].as_str().is_some_and(|s| s.contains("no live container")));
    assert_eq!(ej["format_version"], 1);

    // Activated: every part.
    let (mut a, _, _) = activated().await;
    let r = a.get("/account/data").await;
    assert_eq!(r.status, StatusCode::OK);
    for (p, _) in DATA_PARTS {
        assert!(r.body.contains(&format!("/account/data/{p}")), "{p} not offered");
    }
    assert!(!r.body.contains(&shown(crate::content::Kind::Line, crate::content::builtin_of("DATA-NO-CONTAINER"))));
    assert!(r.body.contains("That cap is not reached"));
    // Linked from the account page and the dashboard.
    assert!(a.get("/account").await.body.contains("href=\"/account/data\""));
    a.state.store().set_onboarding_step(&a.user_id(ALICE), 4).expect("step");
    assert!(a.get("/app").await.body.contains("href=\"/account/data\""));

    // Purged after a migration: no dead links, the account file stays.
    a.pay_plan(1, ALICE).await;
    assert_eq!(a.post("/account/migrate/confirm", &[]).await.status, StatusCode::SEE_OTHER);
    let r = a.get("/account/data").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(!r.body.contains("/account/data/connections.csv"));
    assert!(r.body.contains("/account/data/account.json"));
    assert!(r.body.contains(&shown(crate::content::Kind::Line, crate::content::builtin_of("DATA-NO-CONTAINER"))));
    let acct = a.get("/account/data/account.json").await.json();
    assert_eq!(acct["containers"][0]["status"], "purged");
    assert!(acct["containers"][0]["purged_at"].is_string());
}

#[tokio::test]
async fn every_download_is_an_attachment_with_the_right_type_and_parses() {
    let (mut h, _cust, _) = activated_with_data().await;
    let date = md_core::time::now().format("%Y-%m-%d").to_string();
    for (p, ct) in DATA_PARTS {
        let r = h.get(&format!("/account/data/{p}")).await;
        assert_eq!(r.status, StatusCode::OK, "{p}: {}", r.body);
        let (stem, ext) = p.rsplit_once('.').expect("ext");
        assert_eq!(attachment_name(&r), format!("attachment; filename=\"minedefender-{stem}-{date}.{ext}\""), "{p}");
        let got = r.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("");
        assert!(got.starts_with(ct), "{p}: {got}");
        assert_eq!(r.headers.get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()), Some("no-store"), "{p}");
        if ext == "json" {
            assert!(!r.json().is_null(), "{p} is not JSON: {}", r.body);
        }
    }
    // CSV: header row, then the 3 + 3 seeded rows.
    let csv = h.get("/account/data/connections.csv").await.body;
    let lines: Vec<&str> = csv.split("\r\n").filter(|l| !l.is_empty()).collect();
    assert_eq!(lines[0], "ts_start,ts_end,dst_host,dst_port,protocol,class,bytes_up,bytes_down,schema_version");
    assert_eq!(lines.len(), 1 + 6, "{csv}");
    assert!(csv.contains("cdn.example.com,443,connect,example.com,1200,8800,1"));
    // The JSON holds the same rows.
    let cj = h.get("/account/data/connections.json").await.json();
    assert_eq!(cj["rows"].as_array().expect("rows").len(), 6);
    assert_eq!(cj["truncated"], false);
    assert_eq!(cj["limit"], 10_000);
    assert_eq!(cj["rows"][0]["dst_host"], "+cmd.example", "newest first");
    // Switchboard: classes with the three switches, and the notices.
    let sb = h.get("/account/data/switchboard.json").await.json();
    assert_eq!(sb["classes"]["example.com"]["egress"], false);
    assert_eq!(sb["classes"]["example.com"]["refine_and_sell"], false);
    assert_eq!(sb["classes"]["tracker.test"]["category"], "advertising");
    assert_eq!(sb["notices"].as_array().expect("notices").len(), 2);
    // Account: the paid plan, its payment, the container, the trail.
    let ac = h.get("/account/data/account.json").await.json();
    assert_eq!(ac["account"]["email"], ALICE);
    assert_eq!(ac["subscriptions"][0]["status"], "active");
    assert_eq!(ac["payments"][0]["currency"], "USD");
    assert_eq!(ac["payments"][0]["amount_cents"], 900);
    assert!(ac["payments"][0]["reference"].is_string());
    assert!(ac["containers"][0]["proxy_username"].as_str().is_some_and(|u| u.starts_with("md-")));
    assert!(ac["audit_trail"].as_array().expect("trail").iter().any(|e| e["event"] == "container.provisioned"));
    // Everything: every key.
    let ev = h.get("/account/data/everything.json").await.json();
    for k in ["format_version", "exported_at", "account", "container", "connections", "switchboard", "audit_chain"] {
        assert!(ev.get(k).is_some_and(|v| !v.is_null()), "everything.json lacks {k}");
    }
    assert!(ev.get("reason").is_none());
    assert_eq!(ev["connections"]["rows"].as_array().expect("rows").len(), 6);
    // Audit chain: ordered, linked, with the box's verification and the how-to note.
    let ch = h.get("/account/data/audit-chain.json").await.json();
    let events = ch["events"].as_array().expect("events");
    assert!(events.len() >= 2);
    let mut prev = "0".repeat(64);
    for (i, e) in events.iter().enumerate() {
        assert_eq!(e["seq"], i as u64 + 1);
        assert_eq!(e["prev_hash"], prev.as_str());
        for k in ["ts", "event_type", "payload", "hash"] {
            assert!(e.get(k).is_some(), "event lacks {k}");
        }
        prev = e["hash"].as_str().expect("hash").to_owned();
    }
    assert_eq!(ch["verification"]["ok"], true);
    assert_eq!(ch["verification"]["length"], events.len());
    assert!(ch["how_to_verify"].as_str().is_some_and(|s| s.contains("previous event's hash")));
    assert_eq!(ch["truncated"], false);
}

#[tokio::test]
async fn no_download_holds_a_secret_or_another_users_data() {
    let (mut h, cust, password) = activated_with_data().await;
    // Another customer exists, with an email and a container of their own.
    let mut b = Harness::with_hosting(test_config(SignupMode::Open), h.hosting.clone());
    b.state = h.state.clone();
    let other_email = "bob@example.com";
    b.cookie = None;
    assert_eq!(b.signup(other_email, None).await.status, StatusCode::SEE_OTHER);
    b.pay_plan(0, other_email).await;
    b.activate().await;
    let other_cust = b.customer_id(other_email);
    b.hosting.seed_class(&other_cust, "bobs-class.test", "other", 1);
    b.hosting.seed_event(&other_cust, "notice.raised", json!({ "class": "bobs-class.test" }));

    // The alice session; an event with fields the portal cannot classify.
    h.hosting.seed_event(&cust, "anchor.sent", json!({ "chain_length": 1, "head_hash": "ab", "receipt_id": "RECEIPT-XYZ", "reason": "test" }));
    h.hosting.seed_event(&cust, "anchor.local", json!({ "chain_length": 1, "path": "/var/lib/box/anchor-PATH.json" }));
    let hash = h.state.store().user_by_email(ALICE).expect("store").expect("user").password_hash;
    let cookie = h.cookie.clone().expect("cookie");
    let csrf = h.csrf();
    let mut secrets: Vec<String> = h.hosting.secrets();
    secrets.extend([password, hash, cookie, csrf.clone(), PASSWORD.to_owned(), "RECEIPT-XYZ".to_owned(), "anchor-PATH".to_owned(), "invite-1".to_owned(), "bobs-class.test".to_owned(), other_email.to_owned()]);
    assert!(secrets.iter().all(|s| s.len() > 6));
    let mut seen_omitted = false;
    for (p, _) in DATA_PARTS {
        let r = h.get(&format!("/account/data/{p}")).await;
        assert_eq!(r.status, StatusCode::OK, "{p}");
        for s in &secrets {
            assert!(!r.body.contains(s.as_str()), "{p} contains a secret or another user's data: {s}");
        }
        if p == "audit-chain.json" {
            let omitted: Vec<String> = r.json()["events"].as_array().expect("events").iter().filter_map(|e| e.get("payload_fields_omitted")).map(Value::to_string).collect();
            seen_omitted = omitted.iter().any(|o| o.contains("receipt_id")) && omitted.iter().any(|o| o.contains("path"));
        }
    }
    assert!(seen_omitted, "dropped payload fields are named in the file");
    // The page itself too.
    // The page carries its own CSRF token in the log-out form; nothing else secret.
    let page = h.get("/account/data").await.body;
    for s in secrets.iter().filter(|s| **s != csrf) {
        assert!(!page.contains(s.as_str()), "page contains {s}");
    }
}

#[tokio::test]
async fn an_admins_account_file_does_not_name_the_accounts_they_changed() {
    let mut h = Harness::new(SignupMode::Open);
    assert_eq!(h.signup("target@example.com", None).await.status, StatusCode::SEE_OTHER);
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let target = h.user_id("target@example.com");
    assert_eq!(h.post(&format!("/admin/users/{target}/content-editor/grant"), &[]).await.status, StatusCode::SEE_OTHER);
    let r = h.get("/account/data/account.json").await;
    assert!(r.body.contains("content_editor.granted"));
    assert!(!r.body.contains("target@example.com"));
}

#[tokio::test]
async fn csv_hosts_from_the_network_cannot_run_as_formulas_and_are_quoted() {
    let (mut h, _, _) = activated_with_data().await;
    let csv = h.get("/account/data/connections.csv").await.body;
    // The leading quote; the comma inside quotes force RFC 4180 quoting; the + host too.
    assert!(csv.contains(",\"'=HYPERLINK(\"\"http://evil.example\"\")\",443,"), "{csv}");
    assert!(csv.contains(",\"a,b\"\"c.example\",8080,"), "{csv}");
    assert!(csv.contains(",'+cmd.example,443,"), "{csv}");
    for line in csv.split("\r\n").skip(1) {
        assert!(!line.split(',').any(|c| c.starts_with('=')), "an unquoted formula cell in {line}");
    }
}

#[tokio::test]
async fn each_download_is_audited_and_the_account_file_shows_it() {
    let (mut h, _, _) = activated_with_data().await;
    let uid = h.user_id(ALICE);
    let count = |h: &Harness| h.state.store().audit_for_user(&uid, 1000).expect("audit").iter().filter(|a| a.event == "data.downloaded").count();
    assert_eq!(count(&h), 0);
    for (i, (p, _)) in DATA_PARTS.iter().enumerate() {
        assert_eq!(h.get(&format!("/account/data/{p}")).await.status, StatusCode::OK);
        assert_eq!(count(&h), i + 1, "{p}");
    }
    let parts: Vec<String> = h.state.store().audit_for_user(&uid, 1000).expect("audit").iter().filter(|a| a.event == "data.downloaded").filter_map(|a| a.detail.clone()).collect();
    for want in ["connections", "switchboard", "audit-chain", "account", "everything"] {
        assert!(parts.iter().any(|p| p == want), "{want} not audited: {parts:?}");
    }
    let trail = h.get("/account/data/account.json").await.json();
    let rows: Vec<&Value> = trail["audit_trail"].as_array().expect("trail").iter().filter(|e| e["event"] == "data.downloaded").collect();
    assert_eq!(rows.len(), 7, "six earlier downloads and this one");
    assert_eq!(rows.last().expect("last")["detail"], "account");
    // Merely opening the page records nothing.
    let before = count(&h);
    h.get("/account/data").await;
    assert_eq!(count(&h), before);
}

#[tokio::test]
async fn the_connection_cap_and_the_audit_paging_are_reported_and_followed() {
    let (mut h, _, _) = activated().await;
    let cust = h.customer_id(ALICE);
    // More connections than one fetch can return: the file says so.
    h.hosting.seed_class(&cust, "big.example", "other", crate::data::CONNECTION_LIMIT as u64 + 1);
    let r = h.get("/account/data/connections.json").await;
    let j = r.json();
    assert_eq!(j["truncated"], true);
    assert_eq!(j["limit"], crate::data::CONNECTION_LIMIT);
    assert_eq!(j["returned"], crate::data::CONNECTION_LIMIT);
    assert_eq!(j["total_connections"], crate::data::CONNECTION_LIMIT + 1);
    let csv = h.get("/account/data/connections.csv").await;
    assert_eq!(csv.headers.get("x-md-truncated").and_then(|v| v.to_str().ok()), Some("true"));
    assert_eq!(csv.headers.get("x-md-limit").and_then(|v| v.to_str().ok()), Some("10000"));
    let page = h.get("/account/data").await.body;
    assert!(page.contains("That cap is reached"), "{page}");
    assert!(page.contains("10000 of 10001"));
    // A smaller cap on the box is reported just as well.
    h.hosting.set_rows_cap(&cust, 3);
    let j = h.get("/account/data/connections.json").await.json();
    assert_eq!((j["returned"].as_u64(), j["truncated"].clone()), (Some(3), json!(true)));

    // The audit chain is paged through until exhausted (the box returns at most 1000 a page).
    for i in 0..2500 {
        h.hosting.seed_event(&cust, "switch.changed", json!({ "class": "example.com", "n": i }));
    }
    let before = h.hosting.mgmt_calls().len();
    let ch = h.get("/account/data/audit-chain.json").await.json();
    let events = ch["events"].as_array().expect("events");
    let n = h.hosting.events_of(&cust).len();
    assert!(n > 2500);
    assert_eq!(events.len(), n);
    assert_eq!(events.last().expect("last")["seq"], n as u64);
    assert_eq!(ch["verification"]["length"], n);
    assert_eq!(ch["truncated"], false);
    let pages = h.hosting.mgmt_calls()[before..].iter().filter(|c| c.path.starts_with("v1/audit/events")).count();
    assert_eq!(pages, n / 1000 + 1);
    assert!(events.iter().all(|e| e["payload"].get("n").is_none()), "unknown payload keys are dropped");
}

#[tokio::test]
async fn a_silent_container_gives_502_on_its_downloads_and_the_page_still_renders() {
    let (mut h, _, _) = activated_with_data().await;
    h.hosting.set_box_down(true);
    for p in ["connections.csv", "connections.json", "switchboard.json", "audit-chain.json", "everything.json"] {
        let r = h.get(&format!("/account/data/{p}")).await;
        assert_eq!(r.status, StatusCode::BAD_GATEWAY, "{p}");
        assert!(r.headers.get(header::CONTENT_DISPOSITION).is_none(), "{p}");
    }
    let uid = h.user_id(ALICE);
    assert!(h.state.store().audit_for_user(&uid, 1000).expect("audit").iter().all(|a| a.event != "data.downloaded"), "a failed download is not recorded as handed over");
    let page = h.get("/account/data").await;
    assert_eq!(page.status, StatusCode::OK);
    assert!(page.body.contains("did not answer"));
    // The account file does not need the container.
    assert_eq!(h.get("/account/data/account.json").await.status, StatusCode::OK);
    h.hosting.set_box_down(false);
    assert_eq!(h.get("/account/data/connections.csv").await.status, StatusCode::OK);
}

#[tokio::test]
async fn change_password_checks_everything_then_signs_the_other_sessions_out() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let hash = |h: &Harness| h.state.store().user_by_email(ALICE).expect("store").expect("user").password_hash;
    let original = hash(&h);
    let page = h.get("/account").await.body;
    assert!(page.contains("Change my password"));
    assert!(page.contains("action=\"/account/password\""));

    let new = "a brand new passphrase";
    let cases: [(&[(&str, &str)], &str); 4] = [
        (&[("current_password", "not the password"), ("new_password", new), ("repeat_password", new)], "The current password is not right."),
        (&[("current_password", PASSWORD), ("new_password", "short"), ("repeat_password", "short")], "The new password must be at least 12 characters."),
        (&[("current_password", PASSWORD), ("new_password", new), ("repeat_password", "something else entirely")], "The two new passwords do not match."),
        (&[("current_password", PASSWORD), ("new_password", PASSWORD), ("repeat_password", PASSWORD)], "The new password must be different from the current one."),
    ];
    for (fields, message) in cases {
        let r = h.post("/account/password", fields).await;
        assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert!(r.body.contains(message), "{message}: {}", r.body);
        assert_eq!(hash(&h), original, "{message}: the hash must not change");
        for (_, v) in fields {
            if v.len() > 6 {
                assert!(!r.body.contains(&format!("value=\"{v}")), "a password was put back into the form");
            }
        }
    }
    // CSRF is required: nothing changes without it, or with a wrong one.
    let fields = [("current_password", PASSWORD), ("new_password", new), ("repeat_password", new)];
    assert_eq!(h.post_raw("/account/password", &fields).await.status, StatusCode::FORBIDDEN);
    let mut wrong = fields.to_vec();
    wrong.push(("csrf", "not-the-token"));
    assert_eq!(h.post_raw("/account/password", &wrong).await.status, StatusCode::FORBIDDEN);
    assert_eq!(hash(&h), original);

    // A second session of the same user, in another browser.
    let mut second = Harness::with_hosting(test_config(SignupMode::Open), h.hosting.clone());
    second.state = h.state.clone();
    assert_eq!(second.login(ALICE).await.status, StatusCode::SEE_OTHER);
    assert_eq!(second.get("/account").await.status, StatusCode::OK);

    let r = h.post("/account/password", &fields).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), "/account?notice=password_changed");
    assert_ne!(hash(&h), original);
    assert!(!hash(&h).contains(new));
    let shown_page = h.get("/account?notice=password_changed").await.body;
    assert!(shown_page.contains("Your password was changed."));
    // The current session stays; the other is gone.
    assert_eq!(h.get("/account").await.status, StatusCode::OK);
    assert_eq!(second.get("/account").await.status, StatusCode::SEE_OTHER);
    // The new password logs in, the old one does not.
    let mut fresh = Harness::with_hosting(test_config(SignupMode::Open), h.hosting.clone());
    fresh.state = h.state.clone();
    assert_eq!(fresh.post_raw("/login", &[("email", ALICE), ("password", PASSWORD)]).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(fresh.post_raw("/login", &[("email", ALICE), ("password", new)]).await.status, StatusCode::SEE_OTHER);
    // Audited, without any password.
    let uid = h.user_id(ALICE);
    let trail = h.state.store().audit_for_user(&uid, 100).expect("audit");
    assert!(trail.iter().any(|a| a.event == "password.changed"));
    assert!(!h.db_dump().contains(new));
    assert!(trail.iter().all(|a| !a.detail.clone().unwrap_or_default().contains(new)));
}

// ---------------------------------------------------------------------------
// The LocalDefender shop: product page, orders, order status, transfer
// ---------------------------------------------------------------------------

const ADA: &str = "Ada Lovelace";
const STREET: &str = "12 Analytical Street";

fn address_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("full_name", ADA),
        ("line1", STREET),
        ("line2", "Flat 2"),
        ("city", "London"),
        ("region", ""),
        ("postal_code", "N1 9GU"),
        ("country", "United Kingdom"),
        ("phone", "+44 20 7946 0000"),
    ]
}

fn orders_of(h: &Harness, email: &str) -> Vec<crate::store::Order> {
    h.state.store().orders_for_user(&h.user_id(email)).expect("orders")
}

fn builtin_shown(slot: &str) -> String {
    let s = crate::content::slot(slot).expect("slot");
    shown(s.kind, s.builtin.expect("builtin"))
}

async fn order_address_for(h: &mut Harness, plan: i64) {
    let r = h.post(&format!("/order/{plan}"), &address_fields()).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, format!("/checkout/{plan}")), "{}", r.body);
}

#[tokio::test]
async fn the_localdefender_page_shows_both_models_for_a_visitor() {
    let mut h = Harness::new(SignupMode::Invited);
    let r = h.get("/localdefender").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in ["LocalDefender Plus", "249.00 USD once", "399.00 USD once", "placeholder price (Q118)", "href=\"/order/1\"", "href=\"/order/2\"", "Tier 1", "href=\"/localdefender\""] {
        assert!(r.body.contains(needle), "the page lacks {needle:?}");
    }
    assert_eq!(r.body.matches("placeholder price (Q118)").count(), 2, "one tag per model");
    // The shared footer (not part of this page) carries its own ruling tags; the page's own text has none.
    let main = &r.body[r.body.find("<main>").expect("main")..r.body.find("</main>").expect("end of main")];
    assert!(!main.contains("(R"), "no ruling tags in the page text");
    // The header link sits between Learn and Plans on every page.
    let home = h.get("/").await.body;
    let (l, b, p) = (home.find("href=\"/learn\"").expect("learn"), home.find("href=\"/localdefender\"").expect("box"), home.find("href=\"/plans\"").expect("plans"));
    assert!(l < b && b < p, "LocalDefender sits between Learn and Plans");
    // The existing plan cards keep their links.
    assert!(home.contains("href=\"/signup?plan=1\"") && home.contains("href=\"/signup?plan=2\""));
}

#[test]
fn ruling_tags_are_removed_from_plan_summaries() {
    assert_eq!(crate::shop::plain_summary("voice, push-to-talk first (R39). One-time price."), "voice, push-to-talk first. One-time price.");
    assert_eq!(crate::shop::plain_summary("Tier 1. (Real) price (R4) (R) end"), "Tier 1. (Real) price (R) end");
}

#[tokio::test]
async fn ordering_keeps_a_draft_and_payment_places_exactly_one_order_on_either_path() {
    let mut v = Harness::new(SignupMode::Open);
    let r = v.get("/order/1").await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "/login?next=/order/1");

    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let r = h.get("/order/1").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in ["name=\"full_name\"", "name=\"postal_code\"", "Continue to payment", "placeholder price (Q118)", "249.00 USD once"] {
        assert!(r.body.contains(needle), "the order page lacks {needle:?}");
    }

    // Invalid input: 422, the messages, the input kept, nothing stored.
    let r = h.post("/order/1", &[("full_name", "   "), ("line1", "bad\u{7}line"), ("city", "Paris"), ("postal_code", "1"), ("country", "U"), ("phone", "call me")]).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.body);
    for needle in ["This is required.", "control characters", "too short", "Use only digits, spaces and + - ( )."] {
        assert!(r.body.contains(needle), "no message {needle:?}");
    }
    assert!(r.body.contains("value=\"Paris\"") && r.body.contains("value=\"call me\""), "the input is kept");
    assert!(orders_of(&h, ALICE).is_empty());
    let long = "x".repeat(121);
    let r = h.post("/order/1", &[("full_name", ADA), ("line1", &long), ("city", "London"), ("postal_code", "N1 9GU"), ("country", "United Kingdom")]).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(r.body.contains("at most 120"));
    assert_eq!(h.post_raw("/order/1", &address_fields()).await.status, StatusCode::FORBIDDEN, "CSRF is required");

    // Valid: a draft, then on to the existing checkout; the form is filled in next time.
    order_address_for(&mut h, 1).await;
    let o = orders_of(&h, ALICE);
    assert_eq!((o.len(), o[0].status.as_str(), o[0].plan_code, o[0].subscription_id.clone()), (1, "draft", 1, None));
    assert_eq!((o[0].address.full_name.as_str(), o[0].address.line1.as_str(), o[0].address.phone.as_str()), (ADA, STREET, "+44 20 7946 0000"));
    assert!(h.get("/order/1").await.body.contains(&format!("value=\"{ADA}\"")));
    order_address_for(&mut h, 1).await;
    assert_eq!(orders_of(&h, ALICE).len(), 1, "posting again updates the draft");
    assert!(h.get("/account/order").await.body.contains(&builtin_shown("ORDERSTATUS-NONE")), "a draft is not an order yet");

    // Payment by the webhook, then the return page: one order, placed, address intact.
    let session = h.start_checkout(1).await;
    h.processor.mark_paid(&session);
    let r = h.webhook(&h.webhook_body(&session, 1, &h.user_id(ALICE)), SECRET).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = h.get(&format!("/checkout/return?session_id={session}")).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/activate"));
    let r = h.webhook(&h.webhook_body(&session, 1, &h.user_id(ALICE)), SECRET).await;
    assert_eq!(r.json()["status"], "already_active");
    let o = orders_of(&h, ALICE);
    assert_eq!(o.len(), 1, "{o:?}");
    let sub = h.state.store().subscription_by_checkout(&session).expect("store").expect("sub");
    assert_eq!((o[0].status.as_str(), o[0].subscription_id.as_deref()), ("placed", Some(sub.id.as_str())));
    assert_eq!((o[0].address.full_name.as_str(), o[0].address.line1.as_str(), o[0].address.city.as_str()), (ADA, STREET, "London"));
    assert!(o[0].placed_at.is_some());
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 100).expect("audit");
    assert_eq!(audit.iter().filter(|a| a.event == "order.placed").count(), 1);
    assert!(!audit.iter().any(|a| a.detail.clone().unwrap_or_default().contains(STREET)), "no address in the audit trail");

    // The return page first, then the webhook (plan 2, another user).
    let mut b = Harness::new(SignupMode::Open);
    b.signup("bob@example.com", None).await;
    order_address_for(&mut b, 2).await;
    let session = b.start_checkout(2).await;
    b.processor.mark_paid(&session);
    assert_eq!(b.get(&format!("/checkout/return?session_id={session}")).await.status, StatusCode::SEE_OTHER);
    assert_eq!(b.webhook(&b.webhook_body(&session, 2, &b.user_id("bob@example.com")), SECRET).await.status, StatusCode::OK);
    let o = orders_of(&b, "bob@example.com");
    assert_eq!((o.len(), o[0].status.as_str(), o[0].plan_code, o[0].address.full_name.as_str()), (1, "placed", 2, ADA));
}

#[tokio::test]
async fn the_old_checkout_path_makes_a_placed_order_and_asks_for_the_address() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.pay_plan(1, ALICE).await;
    let o = orders_of(&h, ALICE);
    assert_eq!((o.len(), o[0].status.as_str(), o[0].address.is_complete(), o[0].address.full_name.as_str()), (1, "placed", false, ""));
    let r = h.get("/account/order").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert!(r.body.contains("We need your delivery address"), "{}", r.body);
    assert!(r.body.contains("action=\"/account/order/address\""));
    // The account page offers the panel.
    let acct = h.get("/account").await.body;
    assert!(acct.contains("Your LocalDefender order") && acct.contains("href=\"/account/order\"") && acct.contains("Ordered"), "{acct}");

    // Invalid first: 422 with the messages, still placed and empty.
    let r = h.post("/account/order/address", &[("full_name", ADA)]).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.body);
    assert!(r.body.contains("This is required.") && r.body.contains(&format!("value=\"{ADA}\"")));
    assert_eq!(h.post_raw("/account/order/address", &address_fields()).await.status, StatusCode::FORBIDDEN);
    let r = h.post("/account/order/address", &address_fields()).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/order"), "{}", r.body);
    let r = h.get("/account/order").await;
    assert!(!r.body.contains("We need your delivery address"));
    assert!(r.body.contains(STREET) && r.body.contains("Save the corrected address"));
    let o = orders_of(&h, ALICE);
    assert_eq!((o[0].address.line1.as_str(), o[0].status.as_str()), (STREET, "placed"));
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 100).expect("audit");
    assert_eq!(audit.iter().filter(|a| a.event == "order.address_updated").count(), 1);
}

#[tokio::test]
async fn only_the_two_boxes_can_be_ordered_and_an_owner_is_sent_to_the_status() {
    let mut v = Harness::new(SignupMode::Open);
    for p in [0, 3, 9] {
        assert_eq!(v.get(&format!("/order/{p}")).await.status, StatusCode::NOT_FOUND, "visitor {p}");
    }
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    for p in [0, 9] {
        assert_eq!(h.get(&format!("/order/{p}")).await.status, StatusCode::NOT_FOUND);
        assert_eq!(h.post(&format!("/order/{p}"), &address_fields()).await.status, StatusCode::NOT_FOUND);
    }
    h.pay_plan(1, ALICE).await;
    let r = h.get("/order/1").await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/order"));
    let r = h.post("/order/1", &address_fields()).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/order"));
    assert_eq!(h.get("/order/2").await.status, StatusCode::OK, "the other model is still orderable");
}

#[tokio::test]
async fn an_order_goes_through_its_stages_and_the_admin_moves_it_on_only_when_it_may() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let alice = h.user_id(ALICE);
    h.pay_plan(1, ALICE).await;
    let id = orders_of(&h, ALICE)[0].id;
    let admin_ship = format!("/admin/orders/{id}/ship");
    let admin_deliver = format!("/admin/orders/{id}/deliver");

    // Placed: the strip, the sentence, an editable address.
    let r = h.get("/account/order").await;
    assert!(r.body.contains(&builtin_shown("ORDERSTATUS-PLACED")) && r.body.contains("<li class=\"done\">1. Ordered (done)</li>") && r.body.contains("<li class=\"cur\">2. Shipped</li>"), "{}", r.body);
    assert!(!r.body.contains("What to do when it arrives"));

    // A customer and a content editor are refused; so is a missing token.
    for fields in [vec![], vec![("tracking_ref", "T")]] {
        assert_eq!(h.post(&admin_ship, &fields).await.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(h.post(&admin_deliver, &[]).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.get(&format!("/admin/orders/{id}")).await.status, StatusCode::FORBIDDEN);
    let admin = h.user_id("admin@example.com");
    h.state.store().set_content_editor(&alice, true, &admin).expect("grant");
    assert_eq!(h.post(&admin_ship, &[]).await.status, StatusCode::FORBIDDEN, "a content editor is not an admin");
    assert_eq!(h.post(&admin_deliver, &[]).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.get(&format!("/admin/orders/{id}")).await.status, StatusCode::FORBIDDEN);

    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    assert_eq!(h.post_raw(&admin_ship, &[]).await.status, StatusCode::FORBIDDEN, "no CSRF token");
    assert_eq!(h.post_raw(&admin_ship, &[("csrf", "wrong")]).await.status, StatusCode::FORBIDDEN);
    assert_eq!(h.post("/admin/orders/9999/ship", &[]).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post(&admin_ship, &[]).await.status, StatusCode::CONFLICT, "the address is incomplete");
    assert_eq!(h.post(&admin_deliver, &[]).await.status, StatusCode::CONFLICT, "not shipped yet");
    let r = h.get("/admin").await.body;
    assert!(r.contains("Orders (1)") && r.contains("waiting for the delivery address") && !r.contains("Mark shipped"), "{r}");

    // The customer gives the address; the admin ships it.
    login_as(&mut h, ALICE, PASSWORD).await;
    assert_eq!(h.post("/account/order/address", &address_fields()).await.status, StatusCode::SEE_OTHER);
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    assert!(h.get("/admin").await.body.contains("Mark shipped"));
    let r = h.post(&admin_ship, &[("tracking_ref", "bad\u{7}ref")]).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "{}", r.body);
    let r = h.post(&admin_ship, &[("tracking_ref", &"T".repeat(65))]).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(orders_of(&h, ALICE)[0].status, "placed");
    let r = h.post(&admin_ship, &[("tracking_ref", " TRACK-123 ")]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/admin"), "{}", r.body);
    assert_eq!(h.post(&admin_ship, &[]).await.status, StatusCode::CONFLICT, "shipped twice");
    assert!(h.get("/admin").await.body.contains("Mark delivered"));

    // Shipped: the address is read-only, the tracking reference shows, the transfer is linked.
    login_as(&mut h, ALICE, PASSWORD).await;
    let r = h.get("/account/order").await;
    assert!(r.body.contains(&builtin_shown("ORDERSTATUS-SHIPPED")) && r.body.contains("TRACK-123") && r.body.contains(STREET), "{}", r.body);
    assert!(!r.body.contains("action=\"/account/order/address\""), "no form once shipped");
    assert!(r.body.contains("What to do when it arrives") && r.body.contains("href=\"/account/transfer\""));
    assert!(r.body.contains("<li class=\"done\">2. Shipped (done)</li>"));
    assert_eq!(h.post("/account/order/address", &address_fields()).await.status, StatusCode::CONFLICT);

    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.post(&admin_deliver, &[]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/admin"), "{}", r.body);
    assert_eq!(h.post(&admin_deliver, &[]).await.status, StatusCode::CONFLICT, "delivered twice");
    assert_eq!(h.post(&admin_ship, &[]).await.status, StatusCode::CONFLICT, "no way back");

    login_as(&mut h, ALICE, PASSWORD).await;
    let r = h.get("/account/order").await;
    assert!(r.body.contains(&builtin_shown("ORDERSTATUS-DELIVERED")) && r.body.contains("<li class=\"done\">3. Delivered (done)</li>") && r.body.contains("<li class=\"cur\">4. Data moved</li>"), "{}", r.body);
    assert!(h.get("/account").await.body.contains("Delivered"));

    // Every step is on the customer's own audit trail, with the order number and no address.
    let audit = h.state.store().audit_for_user(&alice, 100).expect("audit");
    for event in ["order.placed", "order.address_updated", "order.shipped", "order.delivered"] {
        let row = audit.iter().find(|a| a.event == event).unwrap_or_else(|| panic!("{event} is not audited"));
        assert!(row.detail.clone().unwrap_or_default().contains(&format!("order {id}")), "{row:?}");
    }
    assert!(!audit.iter().any(|a| a.detail.clone().unwrap_or_default().contains(STREET) || a.detail.clone().unwrap_or_default().contains(ADA)));
}

#[tokio::test]
async fn the_admin_table_hides_the_street_and_the_order_page_shows_it() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    order_address_for(&mut h, 2).await;
    h.pay_plan(2, ALICE).await;
    let id = orders_of(&h, ALICE)[0].id;
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.get("/admin").await;
    assert_eq!(r.status, StatusCode::OK);
    for needle in [ALICE, "LocalDefender Plus", "London, United Kingdom", &format!("href=\"/admin/orders/{id}\"")] {
        assert!(r.body.contains(needle), "the admin table lacks {needle:?}");
    }
    for hidden in [STREET, "Flat 2", "N1 9GU", ADA, "+44 20"] {
        assert!(!r.body.contains(hidden), "the admin table shows {hidden:?}");
    }
    let r = h.get(&format!("/admin/orders/{id}")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in [STREET, "Flat 2", "N1 9GU", ADA, "United Kingdom", ALICE] {
        assert!(r.body.contains(needle), "the order page lacks {needle:?}");
    }
    assert_eq!(h.get("/admin/orders/9999").await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_transfer_page_is_honest_about_each_state() {
    let mut v = Harness::new(SignupMode::Open);
    assert_eq!(v.get("/account/transfer").await.status, StatusCode::SEE_OTHER);

    // No box plan: what is missing, and no action.
    let (mut h, _, _) = activated().await;
    let r = h.get("/account/transfer").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.contains(&builtin_shown("TRANSFER-UNAVAILABLE-NO-PLAN")) && r.body.contains("href=\"/localdefender\""), "{}", r.body);
    assert!(!r.body.contains("/account/migrate/export") && !r.body.contains("Import it on your LocalDefender"));

    // A box plan and a live container: four steps, the export form.
    h.pay_plan(1, ALICE).await;
    assert!(h.get("/account").await.body.contains("href=\"/account/transfer\""), "the migrate panel links to the guide");
    let r = h.get("/account/transfer").await;
    for needle in ["Export your data", "Import it on your LocalDefender", "Check your data is on the box", "Remove the hosted copy", "action=\"/account/migrate/export\"", "shown only once", "permanent", "Not done yet"] {
        assert!(r.body.contains(needle), "the transfer page lacks {needle:?}");
    }
    assert!(r.body.contains(&builtin_shown("TRANSFER-STEP-2-BODY")) && !r.body.contains("first-start page"));
    assert!(!r.body.contains("<span class=\"on\">Done</span>"));
    assert!(!r.body.contains("action=\"/account/migrate/confirm\""), "no removal choice before an export exists");
    assert!(r.body.contains("This is your choice.") && r.body.contains("Export your data first (step 1)"));

    // After an export, step 1 is done with its time.
    assert_eq!(h.post("/account/migrate/export", &[]).await.status, StatusCode::OK);
    let at = h.state.store().last_audit_event(&h.user_id(ALICE), "migration.exported").expect("audit").expect("row").at;
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains(&format!("<span class=\"on\">Done</span> · {at}")), "{}", r.body);
    assert_eq!(r.body.matches("<span class=\"on\">Done</span>").count(), 1);
    assert!(r.body.contains("action=\"/account/migrate/export\""), "exporting again is allowed");
    assert!(r.body.contains("action=\"/account/migrate/confirm\"") && r.body.contains("name=\"consent\" value=\"yes\" required"), "after an export, step 4 offers the removal with an explicit consent tick");
    assert!(h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").is_some(), "showing the choice removes nothing");

    // After the purge: nothing left to move, step 4 done, no action.
    assert_eq!(h.post("/account/migrate/confirm", &[]).await.status, StatusCode::SEE_OTHER);
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains(&builtin_shown("TRANSFER-UNAVAILABLE-NOTHING")), "{}", r.body);
    assert_eq!(r.body.matches("<span class=\"on\">Done</span>").count(), 2, "steps 1 and 4 are done");
    assert!(!r.body.contains("action=\"/account/migrate/confirm\""), "nothing left to remove, so no removal choice");
    assert!(!r.body.contains("action=\"/account/migrate/export\""));

    // A box plan with no hosted container at all: nothing to move, no steps.
    let mut b = signed_up_and_logged_in(SignupMode::Open).await;
    b.pay_plan(1, ALICE).await;
    let r = b.get("/account/transfer").await;
    assert!(r.body.contains(&builtin_shown("TRANSFER-UNAVAILABLE-NOTHING")), "{}", r.body);
    assert!(!r.body.contains("Import it on your LocalDefender") && !r.body.contains("action=\"/account/migrate/export\""));
}

#[tokio::test]
async fn the_delivery_address_never_reaches_hosting_or_the_processor() {
    let (mut h, _, _) = activated().await;
    order_address_for(&mut h, 1).await;
    h.pay_plan(1, ALICE).await;
    assert_eq!(h.post("/account/migrate/export", &[]).await.status, StatusCode::OK);
    assert_eq!(h.get("/account/data/everything.json").await.status, StatusCode::OK);
    assert_eq!(h.post("/account/migrate/confirm", &[]).await.status, StatusCode::SEE_OTHER);
    let calls = format!("{:?}", h.hosting.mgmt_calls());
    assert!(calls.contains("v1/"), "the fake recorded calls: {calls}");
    let seen = format!("{calls} {:?} {:?} {:?}", h.hosting.provisioned(), h.hosting.purged(), h.hosting.secrets());
    let sent = format!("{:?}", h.processor.created());
    assert!(sent.contains("plan_code"), "the fake recorded checkout requests: {sent}");
    for needle in [ADA, STREET, "Flat 2", "N1 9GU", "London", "United Kingdom", "7946"] {
        assert!(!seen.contains(needle), "hosting saw {needle:?}");
        assert!(!sent.contains(needle), "the processor saw {needle:?}");
    }
    assert!(h.db_dump().contains(STREET), "it is kept in the portal database");
}

#[tokio::test]
async fn my_data_holds_my_orders_and_never_another_customers() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    order_address_for(&mut h, 1).await;
    h.pay_plan(1, ALICE).await;
    // A draft for the other model is the customer's data too.
    order_address_for(&mut h, 2).await;

    let mut b = Harness::new(SignupMode::Open);
    b.state = h.state.clone();
    b.processor = h.processor.clone();
    b.hosting = h.hosting.clone();
    assert_eq!(b.signup("bob@example.com", None).await.status, StatusCode::SEE_OTHER);
    let r = b.post("/order/2", &[("full_name", "Bob Builder"), ("line1", "1 Brick Lane"), ("city", "Leeds"), ("postal_code", "LS1 1AA"), ("country", "United Kingdom")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    b.pay_plan(2, "bob@example.com").await;

    let r = h.get("/account/data/account.json").await;
    assert_eq!(r.status, StatusCode::OK);
    let doc = r.json();
    let orders = doc["orders"].as_array().expect("orders");
    assert_eq!(orders.len(), 2, "{doc}");
    let placed = orders.iter().find(|o| o["status"] == "placed").expect("placed");
    assert_eq!(placed["plan_code"], 1);
    assert_eq!(placed["plan"], "LocalDefender");
    for (k, v) in [("full_name", ADA), ("line1", STREET), ("line2", "Flat 2"), ("city", "London"), ("postal_code", "N1 9GU"), ("country", "United Kingdom"), ("phone", "+44 20 7946 0000")] {
        assert_eq!(placed[k], v, "{k}");
    }
    assert!(placed["region"].is_null() && placed["tracking_ref"].is_null() && placed["shipped_at"].is_null() && placed["delivered_at"].is_null());
    assert!(placed["placed_at"].is_string() && placed["created_at"].is_string());
    let mut keys: Vec<&str> = placed.as_object().expect("object").keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["city", "country", "created_at", "delivered_at", "full_name", "line1", "line2", "phone", "placed_at", "plan", "plan_code", "postal_code", "region", "shipped_at", "status", "tracking_ref"]
    );
    assert!(orders.iter().any(|o| o["status"] == "draft" && o["plan_code"] == 2));
    for (p, _) in DATA_PARTS.iter().filter(|(p, _)| *p == "account.json" || *p == "everything.json") {
        let body = h.get(&format!("/account/data/{p}")).await.body;
        for other in ["Bob Builder", "1 Brick Lane", "Leeds", "bob@example.com"] {
            assert!(!body.contains(other), "{p} holds another customer's {other:?}");
        }
        assert!(body.contains(STREET));
    }
    let everything = h.get("/account/data/everything.json").await.json();
    assert_eq!(everything["account"]["orders"].as_array().map(Vec::len), Some(2));
    // And Bob sees only his own.
    let bob = b.get("/account/data/account.json").await.json();
    assert_eq!(bob["orders"].as_array().map(Vec::len), Some(1));
    assert!(!bob.to_string().contains(ADA));
}

// ---------------------------------------------------------------------------
// Test payments (MD_PAYMENTS_MODE=stub)
// ---------------------------------------------------------------------------

fn stub_config() -> Config {
    Config { payments_mode: crate::PaymentsMode::Stub, ..test_config(SignupMode::Open) }
}

impl Harness {
    /// The real `StubProcessor` over the in-memory store (the `FakeProcessor` field is unused).
    fn stub() -> Self {
        let cfg = stub_config();
        let hosting = Arc::new(FakeHosting::new());
        let state = in_memory_state(&cfg, hosting.clone(), Arc::new(crate::paystub::StubProcessor::new(&cfg.public_url)));
        Self { state, hosting, processor: Arc::new(FakeProcessor::new()), cookie: None, pages: Vec::new() }
    }

    /// `GET /checkout/{plan}` then its POST in stub mode → the stub session id.
    async fn stub_checkout(&mut self, plan: i64) -> String {
        let r = self.get(&format!("/checkout/{plan}")).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.body);
        let csrf = scrape_csrf(&r.body).expect("csrf");
        let r = self.post_raw(&format!("/checkout/{plan}"), &[("csrf", &csrf)]).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
        let loc = r.location();
        let id = loc.strip_prefix("http://portal.test/pay/test/").unwrap_or_else(|| panic!("{loc}"));
        assert_eq!(id.len(), 64);
        id.to_owned()
    }

    fn stub_status(&self, id: &str) -> String {
        self.state.store().conn().expect("conn").query_row("SELECT status FROM stub_payments WHERE id = ?1", [id], |r| r.get(0)).expect("row")
    }
}

async fn signed_up_stub() -> Harness {
    let mut h = Harness::stub();
    let r = h.signup(ALICE, None).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    h
}

fn active_subs(h: &Harness, email: &str) -> usize {
    h.state.store().subscriptions_for_user(&h.user_id(email)).expect("subs").iter().filter(|s| s.status == "active").count()
}

const BANNER: &str = "Test payments are on: no money moves.";

#[tokio::test]
async fn test_payment_pages_are_404_and_nothing_changes_when_the_mode_is_not_stub() {
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    let id = "a".repeat(64);
    assert_eq!(h.get(&format!("/pay/test/{id}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post(&format!("/pay/test/{id}/pay"), &[]).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post(&format!("/pay/test/{id}/cancel"), &[]).await.status, StatusCode::NOT_FOUND);
    h.cookie = None;
    assert_eq!(h.get(&format!("/pay/test/{id}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.post_raw(&format!("/pay/test/{id}/pay"), &[]).await.status, StatusCode::NOT_FOUND);
    let r = h.get("/plans").await;
    assert!(!r.body.contains("Test payments") && !r.body.contains("testbanner"));
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    for p in ["/plans", "/checkout/0", "/admin"] {
        assert!(!h.get(p).await.body.contains("Test payments"), "{p}");
    }
}

#[test]
fn payments_mode_parses_sim_stub_and_refuses_anything_else() {
    use crate::PaymentsMode;
    assert_eq!(Config::default().payments_mode, PaymentsMode::Sim);
    assert_eq!(PaymentsMode::parse("sim"), Ok(PaymentsMode::Sim));
    assert_eq!(PaymentsMode::parse(" Stub "), Ok(PaymentsMode::Stub));
    let e = PaymentsMode::parse("real").expect_err("unknown");
    assert!(e.contains("MD_PAYMENTS_MODE") && e.contains("sim") && e.contains("stub") && e.contains("real"), "{e}");
    assert!(PaymentsMode::parse("").is_err());
}

#[tokio::test]
async fn a_test_payment_activates_a_hosted_plan_through_the_normal_return_path() {
    let mut h = signed_up_stub().await;
    let r = h.get("/checkout/0").await;
    assert!(r.body.contains(BANNER), "{}", r.body);
    let id = h.stub_checkout(0).await;
    assert_eq!(h.stub_status(&id), "open");

    let r = h.get(&format!("/pay/test/{id}")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in [BANNER, "Test payment", "This is a test payment. No money moves and no card is needed.", "Hosted", "9.00 USD", "placeholder price (Q118)", "/pay", "/cancel"] {
        assert!(r.body.contains(needle), "{needle}: {}", r.body);
    }
    assert!(!r.body.contains("card number") && !r.body.contains("name=\"card"));

    let r = h.post(&format!("/pay/test/{id}/pay"), &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert_eq!(r.location(), format!("http://portal.test/checkout/return?session_id={id}"));
    assert_eq!(h.stub_status(&id), "paid");
    assert_eq!(active_subs(&h, ALICE), 0, "paying alone activates nothing; the return path does");

    let r = h.get(&format!("/checkout/return?session_id={id}")).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, "/activate".to_owned()), "{}", r.body);
    assert_eq!(active_subs(&h, ALICE), 1);
    let pays = h.state.store().payments_for_user(&h.user_id(ALICE)).expect("payments");
    assert_eq!(pays.len(), 1);
    assert_eq!((pays[0].amount_cents, pays[0].currency.as_str(), pays[0].source.as_str()), (900, "USD", "return"));
    assert_eq!(pays[0].payment_ref, format!("stub_{}", &id[..12]));
    let r = h.activate().await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);

    // The page of a paid session shows its state and a way on, not the buttons.
    let r = h.get(&format!("/pay/test/{id}")).await;
    assert!(r.body.contains("paid") && r.body.contains("/checkout/return?session_id=") && !r.body.contains("/cancel\""), "{}", r.body);
}

#[tokio::test]
async fn a_test_payment_for_a_box_plan_places_the_order_with_the_address() {
    let mut h = signed_up_stub().await;
    order_address_for(&mut h, 1).await;
    let id = h.stub_checkout(1).await;
    assert_eq!(h.post(&format!("/pay/test/{id}/pay"), &[]).await.status, StatusCode::SEE_OTHER);
    let r = h.get(&format!("/checkout/return?session_id={id}")).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, "/activate".to_owned()), "{}", r.body);
    let orders = orders_of(&h, ALICE);
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].status, "placed");
    assert_eq!((orders[0].address.full_name.as_str(), orders[0].address.line1.as_str()), (ADA, STREET));
    assert_eq!(h.state.store().payments_for_user(&h.user_id(ALICE)).expect("p").len(), 1);
}

#[tokio::test]
async fn cancelling_a_test_payment_goes_back_to_the_plans_and_blocks_paying() {
    let mut h = signed_up_stub().await;
    let id = h.stub_checkout(0).await;
    let r = h.post(&format!("/pay/test/{id}/cancel"), &[]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), "http://portal.test/plans?notice=cancelled");
    assert_eq!(h.stub_status(&id), "cancelled");
    let r = h.get("/plans?notice=cancelled").await;
    assert!(r.body.contains("nothing was charged"), "{}", r.body);
    assert_eq!(active_subs(&h, ALICE), 0);
    assert_eq!(h.post(&format!("/pay/test/{id}/pay"), &[]).await.status, StatusCode::CONFLICT);
    assert_eq!(h.stub_status(&id), "cancelled");
    // The return page agrees: cancelled.
    let r = h.get(&format!("/checkout/return?session_id={id}")).await;
    assert_eq!(r.location(), "/plans?notice=cancelled");
    assert_eq!(active_subs(&h, ALICE), 0);
    // A cancelled session shows its state, no buttons.
    let r = h.get(&format!("/pay/test/{id}")).await;
    assert!(r.body.contains("cancelled") && !r.body.contains("Pay (test)"), "{}", r.body);

    // A paid session cannot be cancelled.
    let id2 = h.stub_checkout(1).await;
    assert_eq!(h.post(&format!("/pay/test/{id2}/pay"), &[]).await.status, StatusCode::SEE_OTHER);
    assert_eq!(h.post(&format!("/pay/test/{id2}/cancel"), &[]).await.status, StatusCode::CONFLICT);
    assert_eq!(h.stub_status(&id2), "paid");
}

#[tokio::test]
async fn paying_and_returning_twice_gives_one_subscription_one_payment_and_one_order() {
    let mut h = signed_up_stub().await;
    let id = h.stub_checkout(1).await;
    for _ in 0..2 {
        let r = h.post(&format!("/pay/test/{id}/pay"), &[]).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    }
    for _ in 0..2 {
        let r = h.get(&format!("/checkout/return?session_id={id}")).await;
        assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    }
    assert_eq!(active_subs(&h, ALICE), 1);
    assert_eq!(h.state.store().payments_for_user(&h.user_id(ALICE)).expect("p").len(), 1);
    assert_eq!(orders_of(&h, ALICE).len(), 1);
}

#[tokio::test]
async fn only_the_owner_reaches_a_test_payment_and_a_visitor_is_sent_to_log_in() {
    let mut h = signed_up_stub().await;
    let id = h.stub_checkout(0).await;
    assert_eq!(h.post_raw("/logout", &[("csrf", &h.csrf())]).await.status, StatusCode::SEE_OTHER);
    let r = h.signup("bob@example.com", None).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    for path in [format!("/pay/test/{id}"), format!("/pay/test/{id}/pay"), format!("/pay/test/{id}/cancel")] {
        let r = if path.ends_with(&id) { h.get(&path).await } else { h.post(&path, &[]).await };
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(h.get(&format!("/pay/test/{}", "0".repeat(64))).await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.get("/pay/test/short").await.status, StatusCode::NOT_FOUND);
    assert_eq!(h.stub_status(&id), "open");
    // A visitor.
    h.cookie = None;
    let r = h.get(&format!("/pay/test/{id}")).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert!(r.location().starts_with("/login"), "{}", r.location());
    assert!(h.post_raw(&format!("/pay/test/{id}/pay"), &[]).await.location().starts_with("/login"));
    assert!(h.post_raw(&format!("/pay/test/{id}/cancel"), &[]).await.location().starts_with("/login"));
    assert_eq!(h.stub_status(&id), "open");
}

#[tokio::test]
async fn test_payment_posts_need_the_csrf_token_and_ignore_forged_fields() {
    let mut h = signed_up_stub().await;
    let id = h.stub_checkout(0).await;
    for action in ["pay", "cancel"] {
        let r = h.post_raw(&format!("/pay/test/{id}/{action}"), &[]).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{action}: {}", r.body);
        let r = h.post_raw(&format!("/pay/test/{id}/{action}"), &[("csrf", "wrong")]).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{action}");
        assert_eq!(h.stub_status(&id), "open");
    }
    // Amount and plan come from the stored session.
    let r = h.post(&format!("/pay/test/{id}/pay"), &[("amount_cents", "1"), ("plan", "2"), ("plan_code", "2")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    h.get(&format!("/checkout/return?session_id={id}")).await;
    let pays = h.state.store().payments_for_user(&h.user_id(ALICE)).expect("p");
    assert_eq!((pays.len(), pays[0].amount_cents), (1, 900));
    let subs = h.state.store().subscriptions_for_user(&h.user_id(ALICE)).expect("subs");
    assert_eq!((subs.len(), subs[0].plan_code), (1, 0));
}

#[tokio::test]
async fn the_test_banner_is_on_the_four_pages_and_the_admin_page_names_the_mode() {
    let mut h = signed_up_stub().await;
    let id = h.stub_checkout(0).await;
    for p in ["/plans".to_owned(), "/checkout/0".to_owned(), format!("/pay/test/{id}")] {
        let r = h.get(&p).await;
        assert_eq!(r.status, StatusCode::OK, "{p}");
        assert!(r.body.contains(BANNER), "{p}");
    }
    h.cookie = None;
    assert!(h.get("/plans").await.body.contains(BANNER), "visitors see it on the plans too");
    login_as(&mut h, "admin@example.com", "admin-password-123").await;
    let r = h.get("/admin").await;
    assert!(r.body.contains(BANNER) && r.body.contains("Payments mode: <code>stub</code>"), "{}", r.body);
}

// ---------------------------------------------------------------------------
// The private-site relay (/md/{handle}/...), landing, links and the data download
// ---------------------------------------------------------------------------

const CSP_EXPECTED: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

fn hv(r: &Resp, name: &str) -> Option<String> {
    r.headers.get(name).and_then(|v| v.to_str().ok()).map(str::to_owned)
}

impl Harness {
    /// A request with exactly the given headers (plus this session's cookie), for the relay tests.
    async fn raw(&self, method: &str, uri: &str, headers: &[(&str, &str)], body: Vec<u8>) -> Resp {
        let mut b = Request::builder().method(method).uri(uri);
        if let Some(c) = &self.cookie {
            b = b.header(header::COOKIE, format!("{SESSION_COOKIE}={c}"));
        }
        for (k, v) in headers {
            b = b.header(*k, *v);
        }
        let resp = router(self.state.clone()).oneshot(b.body(Body::from(body)).expect("request")).await.expect("router answers");
        let (status, headers) = (resp.status(), resp.headers().clone());
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        Resp { status, headers, body: String::from_utf8_lossy(&bytes).into_owned() }
    }

    /// A relayed write with the session's CSRF header.
    async fn site_write(&self, method: &str, uri: &str, content_type: &str, body: &str) -> Resp {
        let csrf = self.csrf();
        self.raw(method, uri, &[("x-csrf-token", csrf.as_str()), ("content-type", content_type)], body.as_bytes().to_vec()).await
    }

    fn handle_of(&self, email: &str) -> String {
        let c = self.state.store().live_container_for_user(&self.user_id(email)).expect("store").expect("container");
        crate::private::handle(&c).to_owned()
    }
}

/// An activated Alice: the harness, her hosting customer id and her handle.
async fn site_user() -> (Harness, String, String) {
    let (h, _, _) = activated().await;
    let cust = h.customer_id(ALICE);
    let handle = h.handle_of(ALICE);
    (h, cust, handle)
}

/// A second activated customer sharing Alice's hosting and store.
async fn second_customer(h: &Harness) -> (Harness, String, String) {
    let mut b = Harness::with_hosting(test_config(SignupMode::Open), h.hosting.clone());
    b.state = h.state.clone();
    assert_eq!(b.signup("bob@example.com", None).await.status, StatusCode::SEE_OTHER);
    b.pay_plan(0, "bob@example.com").await;
    b.activate().await;
    let cust = b.customer_id("bob@example.com");
    let handle = b.handle_of("bob@example.com");
    (b, cust, handle)
}

fn canned(status: u16, content_type: Option<&str>, body: &str) -> crate::adapters::CannedSiteResponse {
    crate::adapters::CannedSiteResponse {
        status,
        content_type: content_type.map(str::to_owned),
        body: body.as_bytes().to_vec(),
        headers: vec![("Set-Cookie".to_owned(), "evil=1".to_owned()), ("Location".to_owned(), "http://evil.test/".to_owned()), ("X-Evil".to_owned(), "1".to_owned())],
    }
}

#[tokio::test]
async fn owner_gets_the_root_document_with_the_security_headers_and_their_own_token() {
    let (h, cust, handle) = site_user().await;
    let r = h.raw("GET", &format!("/md/{handle}/"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(hv(&r, "content-security-policy").as_deref(), Some(CSP_EXPECTED));
    assert_eq!(hv(&r, "x-content-type-options").as_deref(), Some("nosniff"));
    assert_eq!(hv(&r, "referrer-policy").as_deref(), Some("no-referrer"));
    assert_eq!(hv(&r, "cache-control").as_deref(), Some("no-store"));
    assert!(hv(&r, "content-type").is_some_and(|c| c.starts_with("text/html")));
    for banned in ["set-cookie", "location", "x-evil"] {
        assert!(r.headers.get(banned).is_none(), "{banned}");
    }
    let token = h.csrf();
    assert!(r.body.contains(&format!("<meta name=\"md-csrf\" content=\"{token}\">")), "{}", r.body);
    assert_eq!(r.body.matches(token.as_str()).count(), 2, "both places carry the token: {}", r.body);
    assert!(!r.body.contains("__MD_CSRF__"));
    let calls = h.hosting.site_calls(&cust);
    assert_eq!(calls.len(), 1);
    assert_eq!((calls[0].method.as_str(), calls[0].path.as_str(), calls[0].query.as_deref(), calls[0].content_type.as_deref(), calls[0].body.len()), ("GET", "/", None, None, 0));

    // A second customer's page carries their own, different token.
    let (b, _, bob_handle) = second_customer(&h).await;
    let rb = b.raw("GET", &format!("/md/{bob_handle}/"), &[], vec![]).await;
    assert_eq!(rb.status, StatusCode::OK);
    assert!(rb.body.contains(&b.csrf()) && !rb.body.contains(&token), "{}", rb.body);
    assert_ne!(b.csrf(), token);
}

#[tokio::test]
async fn the_token_is_substituted_in_the_root_document_only() {
    let (h, cust, handle) = site_user().await;
    let base = format!("/md/{handle}");
    let ph = "__MD_CSRF__";
    // An asset, a JSON route and a /ui fragment, each carrying the literal.
    let r = h.raw("GET", &format!("{base}/assets/site.js"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(hv(&r, "content-type").is_some_and(|c| c.starts_with("application/javascript")));
    assert!(r.body.contains(ph), "{}", r.body);
    h.hosting.queue_site_response(&cust, canned(200, Some("application/json"), &format!("{{\"echo\":\"{ph}\"}}")));
    let r = h.raw("GET", &format!("{base}/api/md/status"), &[], vec![]).await;
    assert!(r.body.contains(ph) && !r.body.contains(&h.csrf()), "{}", r.body);
    h.hosting.queue_site_response(&cust, canned(200, Some("text/html; charset=utf-8"), &format!("<div id=\"md-switchboard\">{ph}</div>")));
    let r = h.raw("GET", &format!("{base}/ui/switchboard"), &[], vec![]).await;
    assert!(r.body.contains(ph) && !r.body.contains(&h.csrf()), "{}", r.body);
    // The root with a non-HTML type, and with a status other than 200.
    h.hosting.queue_site_response(&cust, canned(200, Some("text/plain"), ph));
    let r = h.raw("GET", &format!("{base}/"), &[], vec![]).await;
    assert_eq!(r.body, ph);
    h.hosting.queue_site_response(&cust, canned(203, Some("text/html"), ph));
    let r = h.raw("GET", &format!("{base}/"), &[], vec![]).await;
    assert_eq!((r.status.as_u16(), r.body.as_str()), (203, ph));
    // No content type at all: octet-stream, untouched.
    h.hosting.queue_site_response(&cust, canned(200, None, ph));
    let r = h.raw("GET", &format!("{base}/"), &[], vec![]).await;
    assert_eq!((hv(&r, "content-type").as_deref(), r.body.as_str()), (Some("application/octet-stream"), ph));
}

#[tokio::test]
async fn no_trailing_slash_is_a_308_that_keeps_the_query() {
    let (h, cust, handle) = site_user().await;
    let r = h.raw("GET", &format!("/md/{handle}"), &[], vec![]).await;
    assert_eq!((r.status, r.location()), (StatusCode::PERMANENT_REDIRECT, format!("/md/{handle}/")));
    let r = h.raw("GET", &format!("/md/{handle}?a=1&b=%20x"), &[], vec![]).await;
    assert_eq!((r.status, r.location()), (StatusCode::PERMANENT_REDIRECT, format!("/md/{handle}/?a=1&b=%20x")));
    assert!(h.hosting.site_calls(&cust).is_empty());
}

#[tokio::test]
async fn only_the_owner_opens_a_handle_and_the_answers_do_not_tell_who_exists() {
    let (h, cust, handle) = site_user().await;
    let (b, bob_cust, bob_handle) = second_customer(&h).await;
    // Alice asks for Bob's handle, and for one nobody has: the same 404.
    let other = h.raw("GET", &format!("/md/{bob_handle}/"), &[], vec![]).await;
    let nobody = h.raw("GET", "/md/md-00000000/", &[], vec![]).await;
    assert_eq!((other.status, nobody.status), (StatusCode::NOT_FOUND, StatusCode::NOT_FOUND));
    assert_eq!(other.body, nobody.body);
    for (m, p) in [("PUT", "/api/md/preferences"), ("POST", "/api/md/devices"), ("DELETE", "/api/md/devices/dev1")] {
        let r = h.site_write(m, &format!("/md/{bob_handle}{p}"), "application/json", "{}").await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{m} {p}");
    }
    let r = h.raw("GET", &format!("/md/{bob_handle}"), &[], vec![]).await;
    assert_ne!(r.status, StatusCode::OK);
    assert!(h.hosting.site_calls(&cust).is_empty() && h.hosting.site_calls(&bob_cust).is_empty(), "hosting was not called for a handle that is not theirs");
    // The reverse holds too, and each owner still opens their own.
    assert_eq!(b.raw("GET", &format!("/md/{handle}/"), &[], vec![]).await.status, StatusCode::NOT_FOUND);
    assert_eq!(b.raw("GET", &format!("/md/{bob_handle}/"), &[], vec![]).await.status, StatusCode::OK);
    // A visitor is sent to log in and comes back here.
    let mut v = Harness::with_hosting(test_config(SignupMode::Open), h.hosting.clone());
    v.state = h.state.clone();
    v.cookie = None;
    let r = v.raw("GET", &format!("/md/{handle}/"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER);
    assert_eq!(r.location(), format!("/login?next=/md/{handle}/"));
    let r = v.raw("PUT", &format!("/md/{handle}/api/md/preferences"), &[], b"{}".to_vec()).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, format!("/login?next=/md/{handle}/api/md/preferences")));
    // A logged-in user without a container is sent to their next step, not in a loop.
    let mut n = signed_up_and_logged_in(SignupMode::Open).await;
    let r = n.raw("GET", &format!("/md/{handle}/"), &[], vec![]).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, "/plans".to_owned()));
    assert_eq!(n.get("/plans").await.status, StatusCode::OK);
}

#[tokio::test]
async fn every_write_needs_the_csrf_header_and_the_header_is_not_forwarded() {
    let (h, cust, handle) = site_user().await;
    let token = h.csrf();
    let writes = [("PUT", "/api/md/preferences", "{\"display_name\":\"A\"}"), ("POST", "/api/md/devices", "{\"name\":\"Phone\",\"kind\":\"phone\"}"), ("DELETE", "/api/md/devices/dev1", "")];
    for (m, p, body) in writes {
        let uri = format!("/md/{handle}{p}");
        let r = h.raw(m, &uri, &[("content-type", "application/json")], body.as_bytes().to_vec()).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{m} without the header");
        let r = h.raw(m, &uri, &[("content-type", "application/json"), ("x-csrf-token", "wrong")], body.as_bytes().to_vec()).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{m} with a wrong header");
        let form = format!("csrf={token}&x=1");
        let r = h.raw(m, &uri, &[("content-type", "application/x-www-form-urlencoded")], form.into_bytes()).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{m} with the token in a form field only");
    }
    assert!(h.hosting.site_calls(&cust).is_empty(), "hosting was not called without the header");
    // With the header the call is relayed; hosting hears method, path, content type and body only.
    let r = h.site_write("POST", &format!("/md/{handle}/api/md/devices"), "application/json", "{\"name\":\"Phone\",\"kind\":\"phone\"}").await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
    let r = h.site_write("PUT", &format!("/md/{handle}/api/md/preferences"), "application/json", "{\"display_name\":\"Alice\"}").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let r = h.site_write("DELETE", &format!("/md/{handle}/api/md/devices/dev1"), "application/json", "").await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.body);
    let calls = h.hosting.site_calls(&cust);
    assert_eq!(calls.len(), 3);
    assert_eq!((calls[0].method.as_str(), calls[0].path.as_str(), calls[0].content_type.as_deref()), ("POST", "/api/md/devices", Some("application/json")));
    assert_eq!(calls[1].body, b"{\"display_name\":\"Alice\"}");
    assert_eq!(h.hosting.site_preferences(&cust)["display_name"], "Alice");
    assert!(h.hosting.site_devices(&cust).is_empty());
    assert!(!format!("{calls:?}").contains(&token), "the token never went upstream");
}

#[tokio::test]
async fn nothing_but_the_five_things_goes_up_and_nothing_but_three_comes_back() {
    let (h, cust, handle) = site_user().await;
    h.hosting.queue_site_response(&cust, canned(200, Some("application/json"), "{\"ok\":true}"));
    let csrf = h.csrf();
    let r = h
        .raw(
            "PUT",
            &format!("/md/{handle}/api/md/preferences?x=1"),
            &[("x-csrf-token", csrf.as_str()), ("content-type", "application/json"), ("authorization", "Bearer secret-user-token"), ("x-evil", "1"), ("x-forwarded-for", "9.9.9.9"), ("origin", "http://evil.test")],
            b"{}".to_vec(),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for banned in ["set-cookie", "location", "x-evil"] {
        assert!(r.headers.get(banned).is_none(), "{banned} reached the browser");
    }
    let calls = h.hosting.site_calls(&cust);
    let dbg = format!("{calls:?}");
    for banned in ["secret-user-token", "evil", "9.9.9.9", SESSION_COOKIE, &h.cookie.clone().expect("cookie")] {
        assert!(!dbg.contains(banned), "{banned} went upstream");
    }
    assert_eq!((calls[0].content_type.as_deref(), calls[0].query.as_deref()), (Some("application/json"), Some("x=1")));
}

#[tokio::test]
async fn the_raw_path_and_query_reach_hosting_byte_for_byte() {
    let (h, cust, handle) = site_user().await;
    let tails = ["/assets/%2e%2e/x", "/a/../b", "/a/./b", "/api/md/devices/%252e", "//x", "/x%2fy", "/api/md/devices/%2E%2E%2Fidentity", "/a%5Cb"];
    for t in tails {
        let r = h.raw("GET", &format!("/md/{handle}{t}"), &[], vec![]).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{t}: {}", r.body);
        assert!(r.body.contains("not_relayed") && !r.body.contains(&cust), "{t}: {}", r.body);
    }
    let calls = h.hosting.site_calls(&cust);
    assert_eq!(calls.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), tails.to_vec(), "forwarded exactly as received, never normalised, decoded or re-encoded");
    // A percent-encoded spelling hosting accepts (decoded once: `site.js`) is forwarded raw and answered 200.
    let r = h.raw("GET", &format!("/md/{handle}/assets/site%2ejs"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(h.hosting.site_calls(&cust).pop().expect("call").path, "/assets/site%2ejs");
    // The query too, on GET.
    let r = h.raw("GET", &format!("/md/{handle}/api/md/devices?limit=5&a=%41"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    let last = h.hosting.site_calls(&cust).pop().expect("call");
    assert_eq!((last.path.as_str(), last.query.as_deref()), ("/api/md/devices", Some("limit=5&a=%41")));
    let r = h.raw("GET", &format!("/md/{handle}/api/md/status?x=1"), &[], vec![]).await;
    assert_eq!(h.hosting.site_calls(&cust).pop().expect("call").query.as_deref(), Some("x=1"));
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    // A query hosting would refuse (a character outside its set) is forwarded all the same and refused there.
    let r = h.raw("GET", &format!("/md/{handle}/api/md/status?x=a+b"), &[], vec![]).await;
    assert_eq!(h.hosting.site_calls(&cust).pop().expect("call").query.as_deref(), Some("x=a+b"));
    assert_eq!(r.status, StatusCode::FORBIDDEN, "{}", r.body);
}

#[tokio::test]
async fn bodies_up_to_64_kib_pass_and_one_byte_more_is_413() {
    let (h, cust, handle) = site_user().await;
    let pad = |n: usize| {
        let mut b = b"{\"display_name\":\"x\"}".to_vec();
        b.resize(n, b' ');
        b
    };
    let csrf = h.csrf();
    let hdrs = [("x-csrf-token", csrf.as_str()), ("content-type", "application/json")];
    let uri = format!("/md/{handle}/api/md/preferences");
    let r = h.raw("PUT", &uri, &hdrs, pad(64 * 1024)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(h.hosting.site_calls(&cust)[0].body.len(), 64 * 1024);
    let r = h.raw("PUT", &uri, &hdrs, pad(64 * 1024 + 1)).await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE, "{}", r.body);
    assert_eq!(h.hosting.site_calls(&cust).len(), 1, "hosting was not called for the oversized body");
}

#[tokio::test]
async fn a_switch_changed_through_the_site_shows_on_the_dashboard_and_the_other_way_round() {
    let (mut h, cust, handle) = site_user().await;
    h.hosting.seed_class(&cust, "example.com", "other", 1);
    h.state.store().set_onboarding_step(&h.user_id(ALICE), 4).expect("step");
    let board_uri = format!("/md/{handle}/ui/switchboard");
    // Through the JSON route.
    let r = h.site_write("PUT", &format!("/md/{handle}/api/md/switchboard/example.com"), "application/json", "{\"egress\":true}").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(h.hosting.gate(&cust, "example.com", "egress"), Some(true));
    let dash = h.get("/app").await;
    assert_eq!(dash.status, StatusCode::OK);
    assert!(dash.body.contains("example.com") && dash.body.contains("<span class=\"on\">on</span>"), "{}", dash.body);
    assert!(h.raw("GET", &board_uri, &[], vec![]).await.body.contains("data-egress=\"on\""));
    // Through the dashboard, seen from the site.
    let r = h.post("/app/switch/example.com", &[("switch", "capture"), ("value", "on")]).await;
    assert_eq!(r.status, StatusCode::SEE_OTHER, "{}", r.body);
    assert!(h.raw("GET", &board_uri, &[], vec![]).await.body.contains("data-capture=\"on\""));
    // Through the /ui fragment route (form body), and back off.
    let r = h.site_write("PUT", &format!("/md/{handle}/ui/switchboard/example.com"), "application/x-www-form-urlencoded", "switch=egress&value=off").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(h.hosting.gate(&cust, "example.com", "egress"), Some(false));
    assert!(r.body.contains("data-egress=\"off\"") && r.body.contains("data-capture=\"on\""), "{}", r.body);
    // The site never turns on the third switch.
    let r = h.site_write("PUT", &format!("/md/{handle}/api/md/switchboard/example.com"), "application/json", "{\"refine_and_sell\":true}").await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.body);
}

#[tokio::test]
async fn hosting_failures_become_a_redirect_a_waiting_page_or_a_plain_refusal() {
    let (h, cust, handle) = site_user().await;
    let root = format!("/md/{handle}/");
    // Hosting without sites: the root goes to the dashboard, the rest is a 404.
    h.hosting.set_site_disabled(&cust, true);
    let r = h.raw("GET", &root, &[], vec![]).await;
    assert_eq!((r.status, r.location()), (StatusCode::SEE_OTHER, "/app".to_owned()));
    let r = h.raw("GET", &format!("{root}api/md/status"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "{}", r.body);
    h.hosting.set_site_disabled(&cust, false);
    // The site does not answer yet: a waiting page on the root, a 502 for the API.
    h.hosting.set_site_down(&cust, true);
    let r = h.raw("GET", &root, &[], vec![]).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    for needle in ["Your private site is starting", "http-equiv=\"refresh\"", &format!("href=\"/c/{handle}\""), "href=\"/app\""] {
        assert!(r.body.contains(needle), "waiting page lacks {needle:?}: {}", r.body);
    }
    for banned in [cust.as_str(), "md-customer", "8090", "token"] {
        assert!(!r.body.contains(banned), "{banned}");
    }
    let r = h.raw("GET", &format!("{root}api/md/status"), &[], vec![]).await;
    assert_eq!(r.status, StatusCode::BAD_GATEWAY, "{}", r.body);
    h.hosting.set_site_down(&cust, false);
    // Refusals pass their status through with a fixed sentence and the stable code, nothing else.
    for (status, ct, text) in [(413u16, "text/plain", "too big for customer"), (403, "application/json", "{\"error\":\"not_relayed\",\"message\":\"customer\"}"), (409, "application/json", "{\"error\":\"customer_purged\",\"message\":\"customer\"}")] {
        let leaky = format!("{text} {cust} md-customer-{cust}-site:8090 MD_SITE_TOKEN");
        let body = if ct == "text/plain" { leaky } else { text.replace("customer", &format!("{cust} md-customer-{cust}-site:8090 MD_SITE_TOKEN")) };
        h.hosting.queue_site_response(&cust, canned(status, Some(ct), &body));
        let r = h.raw("GET", &format!("{root}api/md/status"), &[], vec![]).await;
        assert_eq!(r.status.as_u16(), status);
        for banned in [cust.as_str(), "md-customer", "8090", "TOKEN"] {
            assert!(!r.body.contains(banned), "{status}: {banned} leaked: {}", r.body);
        }
        assert!(r.headers.get("set-cookie").is_none() && r.headers.get("location").is_none());
    }
    h.hosting.queue_site_response(&cust, canned(409, Some("application/json"), "{\"error\":\"customer_purged\"}"));
    let r = h.raw("GET", &format!("{root}api/md/status"), &[], vec![]).await;
    assert!(r.json()["error"] == "customer_purged", "{}", r.body);
    // Hosting itself not answering is the portal's normal error page.
    h.hosting.set_site_unreachable(&cust, true);
    let r = h.raw("GET", &root, &[], vec![]).await;
    assert_eq!(r.status, StatusCode::BAD_GATEWAY, "{}", r.body);
    assert!(r.body.contains("MineDefender") && !r.body.contains(&cust));
}

#[tokio::test]
async fn customers_land_on_the_relayed_site_when_hosting_reports_one() {
    let (mut h, cust, handle) = site_user().await;
    let (site, guide) = (format!("/md/{handle}/"), format!("/c/{handle}"));
    let sentence = "Your private site is not answering right now. Your proxy and your dashboard still work.";
    for (word, lands_on_site) in [("healthy", true), ("starting", true), ("unhealthy", false), ("absent", false), ("rebooting-banana", false)] {
        h.hosting.set_site_status(&cust, word);
        h.cookie = None;
        let want = if lands_on_site { &site } else { &guide };
        assert_eq!(h.login(ALICE).await.location(), *want, "{word}");
        assert_eq!(h.get("/my").await.location(), *want, "{word}");
        // The links and the sentence follow the same rule.
        let link = format!("href=\"/md/{handle}/\"");
        for page in [guide.clone(), "/app".to_owned()] {
            let r = h.get(&page).await;
            assert_eq!(r.body.contains(&link) && r.body.contains("Open my private site"), lands_on_site, "{word} {page}");
            assert_eq!(r.body.contains(sentence), word == "unhealthy", "{word} {page}");
        }
    }
    // The navigation keeps pointing at /my.
    assert!(h.get("/app").await.body.contains("href=\"/my\""));
    // An older hosting says nothing about the site: that reads as absent.
    let rec: crate::adapters::CustomerRecord = serde_json::from_value(json!({ "status": "healthy", "proxy": { "host": "h", "port": 1, "username": "u" } })).expect("record");
    assert_eq!(rec.site.status, "absent");
    let rec: crate::adapters::CustomerRecord = serde_json::from_value(json!({ "status": "healthy", "proxy": { "host": "h", "port": 1, "username": "u" }, "site": { "status": "starting" } })).expect("record");
    assert_eq!((rec.site.status.as_str(), rec.site.exists()), ("starting", true));
}

#[tokio::test]
async fn the_guide_and_the_dashboard_link_to_the_site_only_when_there_is_one() {
    let (mut h, cust, handle) = site_user().await;
    let link = format!("href=\"/md/{handle}/\"");
    for page in [format!("/c/{handle}"), "/app".to_owned()] {
        let r = h.get(&page).await;
        assert!(r.body.contains(&link) && r.body.contains("Open my private site"), "{page}: {}", r.body);
    }
    h.hosting.set_site_status(&cust, "absent");
    for page in [format!("/c/{handle}"), "/app".to_owned()] {
        let r = h.get(&page).await;
        assert!(!r.body.contains(&link) && !r.body.contains("Open my private site"), "{page}");
    }
}

#[tokio::test]
async fn my_data_holds_the_private_sites_own_data_from_chosen_fields_only() {
    let (mut h, cust, _handle) = site_user().await;
    h.hosting.seed_site_preferences(&cust, json!({ "display_name": "Alice", "default_device": "iphone", "notify_new_class": false }));
    h.hosting.seed_site_device(&cust, "Kitchen tablet", "tablet");
    h.hosting.seed_site_device(&cust, "Work laptop", "computer");
    let devices = h.hosting.site_devices(&cust);
    let want = json!({
        "preferences": { "display_name": "Alice", "default_device": "iphone", "notify_new_class": false },
        "devices": [
            { "name": "Kitchen tablet", "kind": "tablet", "added_at": devices[0]["added_at"] },
            { "name": "Work laptop", "kind": "computer", "added_at": devices[1]["added_at"] },
        ],
    });
    // The page lists it, with its own wording.
    let page = h.get("/account/data").await;
    assert!(page.body.contains("/account/data/site.json") && page.body.contains("Your private site"), "{}", page.body);
    // An extra upstream field, at every level, is not handed over.
    let leak = |export: Value| canned(200, Some("application/json"), &export.to_string());
    let upstream = json!({
        "secret": "TOP-LEAK",
        "preferences": { "display_name": "Alice", "default_device": "iphone", "notify_new_class": false, "token": "PREF-LEAK" },
        "devices": [
            { "id": "dev1", "name": "Kitchen tablet", "kind": "tablet", "added_at": devices[0]["added_at"], "owner": "DEV-LEAK" },
            { "id": "dev2", "name": "Work laptop", "kind": "computer", "added_at": devices[1]["added_at"], "mgmt_token": "DEV-LEAK" },
        ],
    });
    h.hosting.queue_site_response(&cust, leak(upstream.clone()));
    let r = h.get("/account/data/site.json").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.body);
    assert_eq!(r.json(), want);
    for l in ["TOP-LEAK", "PREF-LEAK", "DEV-LEAK", "dev1"] {
        assert!(!r.body.contains(l), "{l}");
    }
    let date = md_core::time::now().format("%Y-%m-%d").to_string();
    assert_eq!(attachment_name(&r), format!("attachment; filename=\"minedefender-site-{date}.json\""));
    assert!(hv(&r, "content-type").is_some_and(|c| c.starts_with("application/json")));
    assert_eq!((hv(&r, "cache-control").as_deref(), hv(&r, "x-content-type-options").as_deref()), (Some("no-store"), Some("nosniff")));
    // everything.json has the same object under `site`.
    h.hosting.queue_site_response(&cust, leak(upstream));
    let e = h.get("/account/data/everything.json").await;
    assert_eq!(e.status, StatusCode::OK, "{}", e.body);
    assert_eq!(e.json()["site"], want);
    assert!(e.json().get("site_reason").is_none() && !e.body.contains("LEAK"));
    // Both downloads were recorded as handed over.
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 1000).expect("audit");
    assert!(audit.iter().any(|a| a.event == "data.downloaded" && a.detail.as_deref() == Some("site")));
    assert!(audit.iter().any(|a| a.event == "data.downloaded" && a.detail.as_deref() == Some("everything")));
    // The site not answering: null and a reason in everything.json, a 502 for the file of its own, nothing audited for it.
    let before = audit.iter().filter(|a| a.event == "data.downloaded" && a.detail.as_deref() == Some("site")).count();
    h.hosting.set_site_down(&cust, true);
    let e = h.get("/account/data/everything.json").await.json();
    assert!(e["site"].is_null() && e["site_reason"] == "site_unavailable", "{e}");
    assert!(e["connections"].is_object(), "the rest of the file is intact");
    assert_eq!(h.get("/account/data/site.json").await.status, StatusCode::BAD_GATEWAY);
    h.hosting.set_site_down(&cust, false);
    h.hosting.set_site_disabled(&cust, true);
    let e = h.get("/account/data/everything.json").await.json();
    assert!(e["site"].is_null() && e["site_reason"] == "site_disabled", "{e}");
    assert_eq!(h.get("/account/data/site.json").await.status, StatusCode::CONFLICT);
    let audit = h.state.store().audit_for_user(&h.user_id(ALICE), 1000).expect("audit");
    assert_eq!(audit.iter().filter(|a| a.event == "data.downloaded" && a.detail.as_deref() == Some("site")).count(), before);
    // Without a container: the site file is not offered and is refused; everything.json says why.
    let mut n = signed_up_and_logged_in(SignupMode::Open).await;
    assert!(!n.get("/account/data").await.body.contains("/account/data/site.json"));
    assert_eq!(n.get("/account/data/site.json").await.status, StatusCode::CONFLICT);
    let e = n.get("/account/data/everything.json").await.json();
    assert!(e["site"].is_null() && e["site_reason"] == "no live container", "{e}");
}

/// What an in-test hosting saw of a site call.
#[derive(Clone, Debug)]
struct SeenSite {
    method: String,
    target: String,
    header_names: Vec<String>,
    auth: String,
    content_type: String,
    body: Vec<u8>,
}

async fn site_hosting_server(seen: Arc<Mutex<Vec<SeenSite>>>) -> String {
    let handler = move |method: Method, uri: axum::http::Uri, headers: HeaderMap, body: Bytes| {
        let seen = seen.clone();
        async move {
            let target = uri.path_and_query().map(|p| p.as_str().to_owned()).unwrap_or_default();
            let get = |n: &str| headers.get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
            seen.lock().expect("lock").push(SeenSite {
                method: method.to_string(),
                target: target.clone(),
                header_names: headers.keys().map(|k| k.as_str().to_owned()).collect(),
                auth: get("authorization"),
                content_type: get("content-type"),
                body: body.to_vec(),
            });
            let mut resp = axum::response::Response::new(Body::from("hello"));
            if target.contains("/redir") {
                *resp.status_mut() = StatusCode::FOUND;
            }
            let h = resp.headers_mut();
            h.insert("content-type", "text/html".parse().expect("ct"));
            h.insert("set-cookie", "evil=1".parse().expect("hv"));
            h.insert("location", "http://127.0.0.1:9/elsewhere".parse().expect("hv"));
            h.insert("x-evil", "1".parse().expect("hv"));
            if target.contains("/big") {
                *resp.body_mut() = Body::from(vec![b'x'; 3 * 1024 * 1024]);
            }
            resp
        }
    };
    let app = Router::new().route("/{*path}", any(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve");
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn http_hosting_site_relay_sends_five_things_reads_three_and_caps_the_body() {
    let seen: Arc<Mutex<Vec<SeenSite>>> = Arc::new(Mutex::new(Vec::new()));
    let base = site_hosting_server(seen.clone()).await;
    let h = HttpHosting::new(&format!("{base}/"), "hosting-token");

    // The root document goes to `…/site`; the answer is status, content type and body.
    let r = h.site("c1", Method::GET, "/", Some("a=1"), None, Bytes::new()).await.expect("site");
    assert_eq!((r.status, r.content_type.as_deref(), r.body.as_ref()), (200, Some("text/html"), b"hello".as_ref()));
    let r = h.site("c1", Method::GET, "", None, None, Bytes::new()).await.expect("site");
    assert_eq!(r.status, 200);
    // A write: content type and body go up, with the bearer token and nothing else of the browser's.
    let r = h.site("c1", Method::PUT, "/api/md/preferences", None, Some("application/json"), Bytes::from_static(b"{\"a\":1}")).await.expect("site");
    assert_eq!(r.status, 200);
    // The raw path and query are not re-encoded or decoded.
    h.site("c1", Method::GET, "/a%41b%2fc", Some("x=%41"), None, Bytes::new()).await.expect("site");
    // A redirect is an answer, not followed; its headers are dropped by construction.
    let r = h.site("c1", Method::GET, "/redir", None, None, Bytes::new()).await.expect("site");
    assert_eq!(r.status, 302);
    // More than 2 MiB + margin is an error, not a truncated body.
    assert_eq!(h.site("c1", Method::GET, "/big", None, None, Bytes::new()).await.expect_err("too big"), crate::adapters::HostingError::Shape);

    let calls = seen.lock().expect("lock").clone();
    let targets: Vec<&str> = calls.iter().map(|c| c.target.as_str()).collect();
    assert_eq!(
        targets,
        ["/v1/customers/c1/site?a=1", "/v1/customers/c1/site", "/v1/customers/c1/site/api/md/preferences", "/v1/customers/c1/site/a%41b%2fc?x=%41", "/v1/customers/c1/site/redir", "/v1/customers/c1/site/big"]
    );
    assert!(calls.iter().all(|c| c.auth == "Bearer hosting-token"));
    assert_eq!((calls[2].method.as_str(), calls[2].content_type.as_str(), calls[2].body.as_slice()), ("PUT", "application/json", b"{\"a\":1}".as_ref()));
    let allowed = ["host", "authorization", "content-type", "content-length", "accept"];
    for c in &calls {
        for n in &c.header_names {
            assert!(allowed.contains(&n.as_str()), "unexpected request header {n}");
        }
    }

    // Dot segments and backslashes would be rewritten by the URL layer; they are refused as hosting refuses them, without a call.
    let n = calls.len();
    for p in ["/a/../b", "/a/./b", "/a/%2e%2E/b", "/a\\b"] {
        let r = h.site("c1", Method::GET, p, None, None, Bytes::new()).await.expect("answer");
        assert_eq!(r.status, 403, "{p}");
        assert!(String::from_utf8_lossy(&r.body).contains("not_relayed"));
    }
    assert_eq!(seen.lock().expect("lock").len(), n, "nothing was sent for those");
    let down = HttpHosting::new("http://127.0.0.1:9", "hosting-token");
    assert_eq!(down.site("c1", Method::GET, "/", None, None, Bytes::new()).await.expect_err("down"), crate::adapters::HostingError::Transport);
}

#[tokio::test]
async fn a_full_host_is_a_503_page_not_an_outage_and_the_subscription_is_kept() {
    for (status, code) in [(409u16, "at_capacity"), (503, "no_ports")] {
        let mut h = signed_up_and_logged_in(SignupMode::Open).await;
        h.pay_plan(0, ALICE).await;
        h.hosting.set_provision_refusal(Some((status, code)));
        let r = h.activate().await;
        assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE, "{code}: {}", r.body);
        assert!(r.body.contains("The hosted service is full right now") && r.body.contains("Nothing was created"), "{}", r.body);
        for banned in [code, "no_ports", "hosting_unavailable", "md-customer"] {
            assert!(!r.body.contains(banned), "{code}: page mentions {banned}");
        }
        let uid = h.user_id(ALICE);
        let subs = h.state.store().subscriptions_for_user(&uid).expect("subs");
        assert!(subs.iter().any(|s| s.status == "active" && s.plan_code == 0));
        assert!(h.state.store().containers_for_user(&uid).expect("containers").is_empty());
        let audit = h.state.store().audit_for_user(&uid, 100).expect("audit");
        assert!(audit.iter().any(|a| a.event == "activation.refused_capacity"));
        // Room again: the same user activates.
        h.hosting.set_provision_refusal(None);
        let r = h.activate().await;
        assert_eq!(r.status, StatusCode::OK, "{code}: {}", r.body);
        assert!(h.state.store().live_container_for_user(&uid).expect("store").is_some());
    }
    // Any other hosting failure is still a 502.
    let mut h = signed_up_and_logged_in(SignupMode::Open).await;
    h.pay_plan(0, ALICE).await;
    h.hosting.set_provision_refusal(Some((500, "boom")));
    assert_eq!(h.activate().await.status, StatusCode::BAD_GATEWAY);
    h.hosting.set_provision_refusal(Some((409, "something_else")));
    assert_eq!(h.activate().await.status, StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn the_check_code_from_the_box_brings_the_removal_prompt_and_only_consent_removes() {
    let (mut h, _, _) = activated().await;
    h.pay_plan(1, ALICE).await;
    let cid = h.customer_id(ALICE);
    let uid = h.user_id(ALICE);
    h.hosting.seed_class(&cid, "a.test", "advertising", 3);
    let live = |h: &Harness| h.state.store().live_container_for_user(&h.user_id(ALICE)).expect("store").is_some();
    let audited = |h: &Harness, event: &str| h.state.store().last_audit_event(&h.user_id(ALICE), event).expect("audit").is_some();

    // Before an export there is no code to check.
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains("The check code belongs to an export") && !r.body.contains("action=\"/account/transfer/verify\""));
    assert!(r.body.contains("Point your devices at your LocalDefender before you export"));

    // The export keeps a hash of the code; the portal never shows, returns or stores the code.
    let r = h.post("/account/migrate/export", &[]).await;
    assert_eq!(r.status, StatusCode::OK);
    let code = h.hosting.verification_codes().pop().expect("the export made a check code");
    let bare = code.replace('-', "");
    assert!(!r.body.contains(&code) && !r.body.contains(&bare) && !r.body.contains("verification"), "the export page must not show the code");
    let dump = h.db_dump();
    assert!(!dump.contains(&code) && !dump.contains(&bare), "the portal stores only a hash of the code");
    let csrf = h.csrf();
    let r = h.send("POST", "/account/migrate/export", Some(form_encode(&[("csrf", &csrf)])), &[("accept", "application/json")]).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.json().get("verification").is_none() && r.json().get("migration_key").is_some(), "the JSON export carries no check code");
    let json_code = h.hosting.verification_codes().pop().expect("second export");

    // Step 3 now takes a code; nothing is prompted yet.
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains("action=\"/account/transfer/verify\"") && !r.body.contains("class=\"overlay\""));
    assert!(r.body.contains("You have not yet confirmed with the check code"));

    // A wrong or malformed code: a plain sentence, an audit row, nothing changed.
    assert_eq!(h.post_raw("/account/transfer/verify", &[("code", &code)]).await.status, StatusCode::FORBIDDEN, "CSRF");
    for wrong in ["0000-0000-0000", "not a code", ""] {
        let r = h.post("/account/transfer/verify", &[("code", wrong)]).await;
        assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/transfer?check=nomatch"), "{wrong:?}");
    }
    let r = h.get("/account/transfer?check=nomatch").await;
    assert!(r.body.contains("That code does not match") && !r.body.contains("class=\"overlay\""));
    assert!(audited(&h, "migration.verify_failed") && !audited(&h, "migration.verified") && live(&h));

    // The right code, typed carelessly: verified, and the prompt appears by itself.
    let typed = format!("  {}  ", code.to_lowercase().replace('-', " "));
    let r = h.post("/account/transfer/verify", &[("code", &typed)]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/transfer?check=matched"));
    assert!(audited(&h, "migration.verified"));
    let r = h.get("/account/transfer").await;
    for needle in ["class=\"overlay\"", "role=\"dialog\"", "Your LocalDefender has your data", "3 connections", "Your LocalDefender is up to date", "This is your choice.", "action=\"/account/migrate/confirm\"", "name=\"consent\" value=\"yes\" required", "action=\"/account/transfer/later\"", "Not now, keep the hosted copy"] {
        assert!(r.body.contains(needle), "the prompt lacks {needle:?}: {}", r.body);
    }
    assert!(!r.body.contains("You have not yet confirmed with the check code"));
    assert!(live(&h) && h.hosting.purged().is_empty(), "verifying and prompting remove nothing");

    // The prompt is where the customer lands at login until they answer.
    assert_eq!(h.login(ALICE).await.location(), "/account/transfer");

    // It says honestly what the hosted copy has that the box has not, or that it cannot tell.
    h.hosting.seed_class(&cid, "b.test", "analytics", 2);
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains("has recorded 2 more connections") && r.body.contains("href=\"/account/data\"") && !r.body.contains("is up to date"), "{}", r.body);
    h.hosting.set_box_down(true);
    let r = h.get("/account/transfer").await;
    assert!(r.body.contains("We could not check just now") && r.body.contains("class=\"overlay\""));
    h.hosting.set_box_down(false);

    // "Not now" is an answer: recorded, the prompt stops, the choice stays, nothing is removed.
    assert_eq!(h.post_raw("/account/transfer/later", &[]).await.status, StatusCode::FORBIDDEN, "CSRF");
    let r = h.post("/account/transfer/later", &[]).await;
    assert_eq!((r.status, r.location().as_str()), (StatusCode::SEE_OTHER, "/account/transfer?check=kept"));
    let r = h.get("/account/transfer?check=kept").await;
    assert!(r.body.contains("Your hosted copy is kept") && !r.body.contains("class=\"overlay\"") && r.body.contains("action=\"/account/migrate/confirm\""));
    assert!(audited(&h, "migration.removal_declined") && live(&h) && h.hosting.purged().is_empty());
    assert_ne!(h.login(ALICE).await.location(), "/account/transfer", "an answered prompt is not asked again at login");

    // A later successful check (here: the other export's code) asks again; consent then removes.
    assert_eq!(h.post("/account/transfer/verify", &[("code", &json_code)]).await.location(), "/account/transfer?check=matched");
    assert!(h.get("/account/transfer").await.body.contains("class=\"overlay\""));
    assert_eq!(h.post("/account/migrate/confirm", &[("consent", "yes")]).await.status, StatusCode::SEE_OTHER);
    assert!(!live(&h) && h.hosting.purged() == vec![cid.clone()]);
    let r = h.get("/account/transfer").await;
    assert!(!r.body.contains("class=\"overlay\""));
    assert_eq!(r.body.matches("<span class=\"on\">Done</span>").count(), 3, "steps 1, 3 and 4 are done: {}", r.body);
    assert_eq!(h.post("/account/transfer/verify", &[("code", &code)]).await.status, StatusCode::CONFLICT, "nothing hosted is left to check against");
    let _ = uid;
}
