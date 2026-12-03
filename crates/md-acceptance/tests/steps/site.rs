//! Increment 3: test payments (`MD_PAYMENTS_MODE=stub`, `/pay/test/…`), the
//! private site of a hosted customer reached through the portal relay
//! `/md/{handle}/…` (browser → portal → hosting → site stand-in → the
//! customer's real box), the hosting capacity guard and the clean-up of a
//! failed provisioning. Contract: `contracts/site/README.md`.

use super::portal::{follow_return, session_of};
use super::W;
use anyhow::{anyhow, ensure, Context, Result};
use cucumber::gherkin::Step;
use md_acceptance::hosted::{self, PortalOptions, CUSTOMER_PASSWORD, HOSTING_TOKEN};
use md_acceptance::world::ensure_status;
use md_acceptance::Deadline;
use md_portal::PaymentsMode;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::time::Duration;

const BANNER: &str = "Test payments are on: no money moves.";
/// A well-formed session id nobody ever created (64 hex).
const MADE_UP_SESSION: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn docstring(step: &Step) -> Result<String> {
    step.docstring.clone().ok_or_else(|| anyhow!("this step needs a docstring body"))
}

// ----- the stack -------------------------------------------------------------------

any_step!(r#"^the portal runs with test payments "(on|off)"$"# =>
    /// `MD_PAYMENTS_MODE=stub` (on) or `sim` (off): the portal restarted (fresh store).
    async fn portal_payments_mode(w: &mut W, state: String) -> Result<()> {
        let mut options: PortalOptions = w.stack()?.portal.options.clone();
        options.payments_mode = if state == "on" { PaymentsMode::Stub } else { PaymentsMode::Sim };
        let stack = w.stack.as_mut().ok_or_else(|| anyhow!("the hosted stack is not running"))?;
        stack.restart_portal(options).await?;
        w.browsers.clear();
        w.customers.clear();
        Ok(())
    });

any_step!(r#"^hosting accepts at most (\d+) customers?$"# =>
    /// `MD_MAX_CUSTOMERS`: hosting restarted (fresh `hosting.db`) before any customer exists.
    async fn hosting_max_customers(w: &mut W, n: u32) -> Result<()> {
        ensure!(w.customers.is_empty(), "hosting can only be restarted before the first customer");
        let stack = w.stack.as_mut().ok_or_else(|| anyhow!("the hosted stack is not running"))?;
        stack.restart_hosting(Some(n)).await
    });

any_step!(r#"^the creation of the next site container fails$"# =>
    /// The runtime refuses the next `-site` container (as a daemon without the image would).
    async fn next_site_creation_fails(w: &mut W) -> Result<()> {
        w.stack()?.hosting.runtime.fail_next_site_creates(1);
        Ok(())
    });

// ----- test payments (A-11, R116, R36) -----------------------------------------------

/// The CSRF'd `POST /checkout/{plan}` of a stub checkout: 303 to `{portal}/pay/test/{64 hex}`.
async fn start_test_checkout(w: &mut W, alias: &str, plan: u32) -> Result<()> {
    w.browse(alias, "GET", &format!("/checkout/{plan}"), None, &[]).await?;
    ensure_status(&w.page, 200, &format!("the checkout confirmation page of plan {plan}"))?;
    let csrf = hosted::csrf_token(&w.page.text).ok_or_else(|| anyhow!("no CSRF token on the checkout page of {alias}"))?;
    w.browse(alias, "POST", &format!("/checkout/{plan}"), Some(&[("csrf", csrf.as_str())]), &[]).await?;
    ensure_status(&w.page, 303, &format!("checkout of plan {plan}"))?;
    let location = w.page.location.clone().unwrap_or_default();
    let prefix = format!("{}/pay/test/", w.portal_base()?);
    let id = location.strip_prefix(&prefix).ok_or_else(|| anyhow!("checkout redirected to {location:?}, expected {prefix}<id>"))?.to_string();
    ensure!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()), "the test session id is not 64 hex characters: {id:?}");
    w.checkout_sessions.insert(alias.to_string(), id);
    Ok(())
}

any_step!(r#"^"([^"]+)" starts a test checkout for plan (\d+)$"# =>
    async fn customer_starts_test_checkout(w: &mut W, alias: String, plan: u32) -> Result<()> {
        start_test_checkout(w, &alias, plan).await
    });

any_step!(r#"^"([^"]+)" is redirected to the test-payment page$"# =>
    /// The page lives on the portal itself, says it is a test and offers no card field.
    async fn redirected_to_test_page(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        let expected = format!("{}/pay/test/{id}", w.portal_base()?);
        ensure!(w.page.location.as_deref() == Some(expected.as_str()), "redirected to {:?}, expected {expected}", w.page.location);
        w.browse(&alias, "GET", &expected, None, &[]).await?;
        ensure_status(&w.page, 200, "the test-payment page")?;
        ensure!(w.page.text.contains("This is a test payment. No money moves and no card is needed."), "the page does not say it is a test payment");
        ensure!(w.page.text.contains("Pay (test)") && w.page.text.contains("Cancel"), "the page offers no Pay (test) / Cancel buttons");
        ensure!(!w.page.text.contains("card number") && !w.page.text.contains("name=\"card"), "the test-payment page asks for card data");
        Ok(())
    });

any_step!(r#"^the page shows the test-payments banner$"# =>
    async fn page_shows_banner(w: &mut W) -> Result<()> {
        ensure!(w.page.text.contains(BANNER), "the page does not show {BANNER:?}");
        Ok(())
    });

any_step!(r#"^the page shows no test-payments banner$"# =>
    async fn page_shows_no_banner(w: &mut W) -> Result<()> {
        ensure!(!w.page.text.contains(BANNER), "the page shows the test-payments banner while the mode is sim");
        Ok(())
    });

/// A POST to `/pay/test/{id}/{action}` as `alias` with the CSRF token of `alias`.
async fn test_pay_post(w: &mut W, actor: &str, id: &str, action: &str) -> Result<()> {
    w.post_form(actor, &format!("/pay/test/{id}/{action}"), &[]).await
}

any_step!(r#"^"([^"]+)" pays on the test-payment page$"# =>
    /// The form's `csrf` field scraped from the page itself, as a browser would send it.
    async fn customer_pays_test(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        w.browse(&alias, "GET", &format!("/pay/test/{id}"), None, &[]).await?;
        ensure_status(&w.page, 200, "the test-payment page")?;
        let csrf = hosted::csrf_token(&w.page.text).ok_or_else(|| anyhow!("no CSRF token on the test-payment page"))?;
        w.browse(&alias, "POST", &format!("/pay/test/{id}/pay"), Some(&[("csrf", csrf.as_str())]), &[]).await?;
        ensure_status(&w.page, 303, "the test-payment pay form")?;
        let to = w.page.location_path().unwrap_or_default();
        ensure!(to == format!("/checkout/return?session_id={id}"), "paying redirected to {to:?}");
        Ok(())
    });

any_step!(r#"^"([^"]+)" cancels on the test-payment page$"# =>
    async fn customer_cancels_test(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        test_pay_post(w, &alias, &id, "cancel").await?;
        ensure_status(&w.page, 303, "the test-payment cancel form")
    });

any_step!(r#"^"([^"]+)" follows the test payment's return to the portal$"# =>
    async fn customer_follows_test_return(w: &mut W, alias: String) -> Result<()> {
        follow_return(w, &alias).await
    });

any_step!(r#"^"([^"]+)" has no active subscription$"# =>
    async fn no_active_subscription(w: &mut W, alias: String) -> Result<()> {
        let email = w.customer(&alias)?.email.clone();
        let store = w.stack()?.portal.state.store();
        let user = store.user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("no account for {alias}"))?;
        let subs = store.subscriptions_for_user(&user.id).map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!subs.iter().any(|s| s.status == "active"), "{alias} has an active subscription: {:?}", subs.iter().map(|s| (s.plan_code, s.status.clone())).collect::<Vec<_>>());
        Ok(())
    });

any_step!(r#"^the payments simulator holds no checkout session$"# =>
    /// Stub mode needs no payments service: the simulator was never asked.
    async fn simulator_untouched(w: &mut W) -> Result<()> {
        let n = w.stack()?.payments.state.session_count();
        ensure!(n == 0, "the payments simulator holds {n} sessions");
        Ok(())
    });

any_step!(r#"^"([^"]+)" gets 404 from every test-payment route of a made-up session$"# =>
    /// Mode `sim`: `GET /pay/test/{id}`, `POST …/pay` and `POST …/cancel` do not exist.
    async fn no_test_routes(w: &mut W, alias: String) -> Result<()> {
        w.browse(&alias, "GET", &format!("/pay/test/{MADE_UP_SESSION}"), None, &[]).await?;
        ensure!(w.page.status == 404, "GET /pay/test/<id> answered {}", w.page.status);
        for action in ["pay", "cancel"] {
            test_pay_post(w, &alias, MADE_UP_SESSION, action).await?;
            ensure!(w.page.status == 404, "POST /pay/test/<id>/{action} answered {}", w.page.status);
        }
        Ok(())
    });

any_step!(r#"^"([^"]+)" gets 404 for every request on the test payment of "([^"]+)"$"# =>
    /// Another customer sees, pays and cancels nothing of someone else's test payment.
    async fn other_customer_gets_404(w: &mut W, actor: String, owner: String) -> Result<()> {
        let id = session_of(w, &owner)?;
        w.browse(&actor, "GET", &format!("/pay/test/{id}"), None, &[]).await?;
        ensure!(w.page.status == 404, "{actor}'s GET of {owner}'s test payment answered {}", w.page.status);
        ensure!(!w.page.text.contains("Pay (test)"), "{actor} was shown {owner}'s test payment");
        for action in ["pay", "cancel"] {
            test_pay_post(w, &actor, &id, action).await?;
            ensure!(w.page.status == 404, "{actor}'s POST {action} on {owner}'s test payment answered {}", w.page.status);
        }
        Ok(())
    });

any_step!(r#"^a stranger without a session opens the test payment of "([^"]+)"$"# =>
    async fn stranger_opens_test_payment(w: &mut W, owner: String) -> Result<()> {
        let id = session_of(w, &owner)?;
        w.browse("a stranger", "GET", &format!("/pay/test/{id}"), None, &[]).await?;
        ensure!(w.page.status == 303, "the test payment answered {} to a stranger", w.page.status);
        let to = w.page.location_path().unwrap_or_default();
        ensure!(to.starts_with("/login"), "a stranger was sent to {to:?}, expected the login page");
        Ok(())
    });

any_step!(r#"^the test payment of "([^"]+)" is still open$"# =>
    async fn test_payment_open(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        w.browse(&alias, "GET", &format!("/pay/test/{id}"), None, &[]).await?;
        ensure_status(&w.page, 200, "the test-payment page")?;
        ensure!(w.page.text.contains("Pay (test)"), "the test payment is not open any more");
        Ok(())
    });

any_step!(r#"^the test payment of "([^"]+)" shows as cancelled$"# =>
    async fn test_payment_cancelled(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        w.browse(&alias, "GET", &format!("/pay/test/{id}"), None, &[]).await?;
        ensure_status(&w.page, 200, "the test-payment page")?;
        ensure!(w.page.text.contains("cancelled") && !w.page.text.contains("Pay (test)"), "the test payment is not shown as cancelled");
        Ok(())
    });

// ----- the site, seen from hosting ----------------------------------------------------

fn handle_of(w: &W, alias: &str) -> Result<String> {
    Ok(w.container_of(alias)?.row.proxy_username)
}

fn site_name_of(w: &W, alias: &str) -> Result<String> {
    Ok(format!("{}-site", w.container_of(alias)?.row.container_name))
}

async fn hosting_customer(w: &mut W, customer_id: &str) -> Result<Value> {
    let base = w.stack()?.hosting.base.clone();
    w.call(&base, "GET", &format!("/v1/customers/{customer_id}"), Some(HOSTING_TOKEN), None).await?;
    ensure!(w.last.status == 200, "hosting answered {} for the customer: {}", w.last.status, w.last.text);
    Ok(w.last.json.clone())
}

any_step!(r#"^hosting reports a healthy site for "([^"]+)"$"# =>
    /// `GET /v1/customers/{id}` → `site.status`; the box is reported too.
    async fn hosting_reports_site(w: &mut W, alias: String) -> Result<()> {
        let customer_id = w.container_of(&alias)?.customer_id;
        let deadline = Deadline::secs(5);
        loop {
            let v = hosting_customer(w, &customer_id).await?;
            let site = v.get("site").and_then(|s| s.get("status")).and_then(Value::as_str).unwrap_or("").to_string();
            if site == "healthy" {
                return Ok(());
            }
            if !deadline.tick().await {
                ensure!(false, "hosting reports the site as {site:?}, expected healthy: {v}");
            }
        }
    });

any_step!(r#"^hosting reports the site of "([^"]+)" as "([^"]+)"$"# =>
    async fn hosting_reports_site_as(w: &mut W, alias: String, word: String) -> Result<()> {
        let customer_id = w.last_container_customer_id(&alias)?;
        let v = hosting_customer(w, &customer_id).await?;
        let site = v.get("site").and_then(|s| s.get("status")).and_then(Value::as_str).unwrap_or("").to_string();
        ensure!(site == word, "hosting reports the site as {site:?}, expected {word:?}: {v}");
        Ok(())
    });

any_step!(r#"^the site of "([^"]+)" is a second container beside the box$"# =>
    /// `md-customer-<id>-site`, with a stand-in of its own, distinct from the box.
    async fn site_is_second_container(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let name = format!("{}-site", c.row.container_name);
        let rt = &w.stack()?.hosting.runtime;
        ensure!(rt.live_sites().contains(&name), "no site container {name} (live: {:?})", rt.live_sites());
        ensure!(rt.live().contains(&c.row.container_name), "the box {} is not running", c.row.container_name);
        ensure!(c.row.site_container_name.as_deref() == Some(name.as_str()), "hosting records the site container as {:?}", c.row.site_container_name);
        ensure!(c.row.site_volume_name.as_deref() == Some(format!("{}-site-data", c.row.container_name).as_str()), "hosting records the site volume as {:?}", c.row.site_volume_name);
        Ok(())
    });

any_step!(r#"^hosting has exactly (\d+) site containers?$"# =>
    async fn hosting_site_containers(w: &mut W, n: usize) -> Result<()> {
        let got = w.stack()?.hosting.runtime.live_sites().len();
        ensure!(got == n, "{got} site containers are running, expected {n}");
        Ok(())
    });

any_step!(r#"^hosting holds no customer row$"# =>
    /// A failed provisioning leaves nothing: not even an `error` row.
    async fn hosting_holds_no_row(w: &mut W) -> Result<()> {
        let rows = w.stack()?.hosting.customers()?;
        ensure!(rows.is_empty(), "hosting still holds {} customer rows: {:?}", rows.len(), rows.iter().map(|r| (r.id.clone(), r.status.as_str().to_owned())).collect::<Vec<_>>());
        Ok(())
    });

any_step!(r#"^the customer of "([^"]+)" holds the lowest proxy port of hosting's range$"# =>
    /// The port the failed attempt reserved was released.
    async fn lowest_port(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        ensure!(c.row.proxy_port == md_hosting::config::DEFAULT_PORT_RANGE.0, "the customer got port {}, expected {}", c.row.proxy_port, md_hosting::config::DEFAULT_PORT_RANGE.0);
        Ok(())
    });

any_step!(r#"^hosting purges the customer of "([^"]+)"$"# =>
    /// `POST /v1/customers/{id}/purge`, as the portal does at the end of a migration.
    async fn hosting_purges(w: &mut W, alias: String) -> Result<()> {
        let customer_id = w.container_of(&alias)?.customer_id;
        let base = w.stack()?.hosting.base.clone();
        w.call(&base, "POST", &format!("/v1/customers/{customer_id}/purge"), Some(HOSTING_TOKEN), None).await?;
        ensure!(w.last.status == 200, "the purge answered {}: {}", w.last.status, w.last.text);
        Ok(())
    });

any_step!(r#"^the site container of "([^"]+)" is gone with its volume$"# =>
    async fn site_gone(w: &mut W, alias: String) -> Result<()> {
        let customer_id = w.last_container_customer_id(&alias)?;
        let row = w.stack()?.hosting.state.store.customer(&customer_id).map_err(|e| anyhow!("hosting store: {e}"))?.ok_or_else(|| anyhow!("no hosting row"))?;
        let name = format!("{}-site", row.container_name);
        let rt = &w.stack()?.hosting.runtime;
        ensure!(!rt.live_sites().contains(&name), "the site container {name} still runs");
        ensure!(rt.site_removed(&name), "the site container {name} was never removed through the runtime");
        Ok(())
    });

any_step!(r#"^a hosting client asks to provision the customer "([^"]+)"$"# =>
    /// `POST /v1/customers {customer_ref}` straight at hosting (the portal is not involved).
    async fn hosting_provision_direct(w: &mut W, customer_ref: String) -> Result<()> {
        let base = w.stack()?.hosting.base.clone();
        let body = json!({ "customer_ref": customer_ref }).to_string();
        w.call(&base, "POST", "/v1/customers", Some(HOSTING_TOKEN), Some(&body)).await
    });

any_step!(r#"^the response JSON has the error code "([^"]+)"$"# =>
    async fn response_error_code(w: &mut W, code: String) -> Result<()> {
        let got = w.last.json.get("error").and_then(Value::as_str).unwrap_or("");
        ensure!(got == code, "the error code is {got:?}, expected {code:?}: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^hosting's capacity answer says (\d+) of (\d+) customers, state "([^"]+)"$"# =>
    async fn capacity_answer(w: &mut W, n: u64, max: u64, state: String) -> Result<()> {
        let base = w.stack()?.hosting.base.clone();
        w.call(&base, "GET", "/v1/capacity", Some(HOSTING_TOKEN), None).await?;
        ensure!(w.last.status == 200, "GET /v1/capacity answered {}", w.last.status);
        let j = &w.last.json;
        ensure!(j["customers"] == n && j["max"] == max && j["state"] == state.as_str(), "capacity answered {j}");
        Ok(())
    });

// Activation attempted without asserting success: the answer is left in the page.
any_step!(r#"^"([^"]+)" tries to activate the hosted container$"# =>
    async fn customer_tries_activate(w: &mut W, alias: String) -> Result<()> {
        w.browse(&alias, "GET", "/activate", None, &[]).await?;
        ensure_status(&w.page, 200, "the activation confirmation page")?;
        let csrf = hosted::csrf_token(&w.page.text).ok_or_else(|| anyhow!("no CSRF token on the activation page of {alias}"))?;
        w.browse(&alias, "POST", "/activate", Some(&[("csrf", csrf.as_str())]), &[]).await?;
        if let Some(p) = hosted::dl_secret(&w.page.text, "Password") {
            w.customer_mut(&alias).proxy_password = Some(p);
        }
        Ok(())
    });

any_step!(r#"^the activation is refused with a server or conflict error$"# =>
    async fn activation_refused(w: &mut W) -> Result<()> {
        ensure!(w.page.status >= 400, "the activation was answered {} (expected an error status): {}", w.page.status, w.page.text.chars().take(300).collect::<String>());
        ensure!(hosted::dl_secret(&w.page.text, "Password").is_none(), "the refused activation still showed a password");
        Ok(())
    });

// ----- the browser on the private site -------------------------------------------------

any_step!(r#"^"([^"]+)" logs in again$"# =>
    /// A fresh login (`POST /login`): the old cookie is dropped first.
    async fn customer_logs_in(w: &mut W, alias: String) -> Result<()> {
        let email = w.customer(&alias)?.email.clone();
        w.browsers.entry(alias.clone()).or_default().cookie = None;
        w.browse(&alias, "POST", "/login", Some(&[("email", email.as_str()), ("password", CUSTOMER_PASSWORD)]), &[]).await?;
        ensure_status(&w.page, 303, "the login")
    });

any_step!(r#"^"([^"]+)" lands on her private site$"# =>
    async fn lands_on_site(w: &mut W, alias: String) -> Result<()> {
        let want = format!("/md/{}/", handle_of(w, &alias)?);
        let got = w.page.location_path().unwrap_or_default();
        ensure!(got == want, "{alias} landed on {got:?}, expected {want:?}");
        Ok(())
    });

any_step!(r#"^"([^"]+)" opens her private site$"# =>
    async fn opens_private_site(w: &mut W, alias: String) -> Result<()> {
        let h = handle_of(w, &alias)?;
        w.browse(&alias, "GET", &format!("/md/{h}/"), None, &[]).await
    });

any_step!(r#"^"([^"]+)" opens "GET ([^"]+)" on her private site$"# =>
    async fn opens_on_site(w: &mut W, alias: String, path: String) -> Result<()> {
        let h = handle_of(w, &alias)?;
        w.browse(&alias, "GET", &format!("/md/{h}{path}"), None, &[]).await
    });

any_step!(r#"^"([^"]+)" opens the private site of "([^"]+)"$"# =>
    async fn opens_site_of(w: &mut W, actor: String, owner: String) -> Result<()> {
        let h = handle_of(w, &owner)?;
        w.browse(&actor, "GET", &format!("/md/{h}/"), None, &[]).await
    });

any_step!(r#"^a stranger without a session opens the private site of "([^"]+)"$"# =>
    async fn stranger_opens_site(w: &mut W, owner: String) -> Result<()> {
        let h = handle_of(w, &owner)?;
        w.browse("a stranger", "GET", &format!("/md/{h}/"), None, &[]).await?;
        ensure!(w.page.status == 303, "the private site answered {} to a stranger", w.page.status);
        let to = w.page.location_path().unwrap_or_default();
        ensure!(to.starts_with("/login?next="), "a stranger was sent to {to:?}, expected /login?next=…");
        Ok(())
    });

any_step!(r#"^"([^"]+)" opens "GET /md/([^"/]+)" on the portal without the slash$"# =>
    async fn opens_without_slash(w: &mut W, alias: String, who: String) -> Result<()> {
        let h = if who == "{handle}" { handle_of(w, &alias)? } else { who };
        w.browse(&alias, "GET", &format!("/md/{h}"), None, &[]).await?;
        ensure!(w.page.status == 308, "GET /md/{h} answered {}, expected 308", w.page.status);
        ensure!(w.page.location_path() == Some(format!("/md/{h}/")), "redirected to {:?}", w.page.location);
        Ok(())
    });

any_step!(r#"^the page carries the session's CSRF token of "([^"]+)" and no placeholder$"# =>
    /// §7: `__MD_CSRF__` replaced by the session's token, in the `md-csrf` meta.
    async fn page_carries_csrf(w: &mut W, alias: String) -> Result<()> {
        let (html, saved_page, saved_last) = (w.page.text.clone(), w.page.clone(), w.last.clone());
        let token = w.csrf(&alias).await?;
        // The next step reads the headers of the private site's answer, not of /account.
        w.page = saved_page;
        w.last = saved_last;
        ensure!(!html.contains("__MD_CSRF__"), "the placeholder was not replaced");
        ensure!(html.contains(&format!("<meta name=\"md-csrf\" content=\"{token}\">")), "the page has no md-csrf meta with the session's token");
        ensure!(!html.contains("<script>") && !html.contains("onclick="), "the page has inline script");
        Ok(())
    });

any_step!(r#"^the response carries the portal's four security headers and no cookie$"# =>
    async fn four_headers(w: &mut W) -> Result<()> {
        let p = &w.page;
        ensure!(p.header("content-security-policy") == Some(md_portal::site::CSP), "CSP header: {:?}", p.header("content-security-policy"));
        ensure!(p.header("x-content-type-options") == Some("nosniff"), "X-Content-Type-Options: {:?}", p.header("x-content-type-options"));
        ensure!(p.header("referrer-policy") == Some("no-referrer"), "Referrer-Policy: {:?}", p.header("referrer-policy"));
        ensure!(p.header("cache-control") == Some("no-store"), "Cache-Control: {:?}", p.header("cache-control"));
        ensure!(p.header("set-cookie").is_none(), "the relayed answer sets a cookie");
        Ok(())
    });

any_step!(r#"^no site token and no management token of "([^"]+)" appears in the pages and answers seen so far$"# =>
    /// The browser never holds a site or management token (R24; contract §1).
    async fn no_tokens_in_pages(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let site_token = c.row.site_token.clone().ok_or_else(|| anyhow!("hosting holds no site token"))?;
        let mgmt_token = c.row.mgmt_token.clone();
        let h = c.row.proxy_username.clone();
        for path in ["/", "/assets/site.js", "/api/md/status", "/api/md/switchboard", "/api/md/export"] {
            w.browse(&alias, "GET", &format!("/md/{h}{path}"), None, &[]).await?;
            ensure!(!w.page.text.contains(&site_token) && !w.page.text.contains(&mgmt_token), "{path} contains a token");
            ensure!(w.page.headers.iter().all(|(_, v)| !v.contains(&site_token) && !v.contains(&mgmt_token)), "a header of {path} contains a token");
        }
        let dump = w.stack()?.portal.state.store().dump_text().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!dump.contains(&site_token) && !dump.contains(&mgmt_token), "the portal database holds a token");
        Ok(())
    });

/// `/md/{handle}` + `path` with method `method` as `alias`, with or without a CSRF header.
async fn site_request(w: &mut W, alias: &str, method: &str, path: &str, csrf: &str, body: Option<String>) -> Result<()> {
    let h = handle_of(w, alias)?;
    let token = match csrf {
        "with the" => Some(w.csrf(alias).await?),
        "with a wrong" => Some("0".repeat(64)),
        _ => None,
    };
    let mut headers: Vec<(&str, &str)> = Vec::new();
    if let Some(t) = &token {
        headers.push(("X-CSRF-Token", t.as_str()));
    }
    let body = body.map(|b| ("application/json", b.into_bytes()));
    w.browse_raw(alias, method, &format!("/md/{h}{path}"), body, &headers).await
}

any_step!(r#"^"([^"]+)" sends "([A-Z]+) ([^"]+)" to her private site (with the|without the|with a wrong) CSRF token$"# =>
    async fn sends_to_site(w: &mut W, alias: String, method: String, path: String, csrf: String) -> Result<()> {
        site_request(w, &alias, &method, &path, &csrf, None).await
    });

any_step!(r#"^"([^"]+)" sends "([A-Z]+) ([^"]+)" to her private site (with the|without the|with a wrong) CSRF token and body:$"# =>
    async fn sends_to_site_with_body(w: &mut W, alias: String, method: String, path: String, csrf: String, step: &Step) -> Result<()> {
        let body = docstring(step)?;
        site_request(w, &alias, &method, &path, &csrf, Some(body)).await
    });

any_step!(r#"^"([^"]+)" sends a body of (\d+) bytes to her private site with the CSRF token$"# =>
    async fn sends_big_body(w: &mut W, alias: String, n: usize) -> Result<()> {
        let body = format!("{{\"display_name\":\"{}\"}}", "a".repeat(n.saturating_sub(21)));
        site_request(w, &alias, "PUT", "/api/md/preferences", "with the", Some(body)).await
    });

// ----- raw request targets (what a hand-made client can send) -----------------------------

/// One HTTP/1.1 request with `target` written verbatim in the request line (the `url`
/// crate behind reqwest would collapse dot segments), `Connection: close`.
async fn raw_request(addr: SocketAddr, method: &str, target: &str, cookie: Option<&str>, extra: &[(&str, &str)]) -> Result<(u16, String)> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut req = format!("{method} {target} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Length: 0\r\n");
    if let Some(c) = cookie {
        req.push_str(&format!("Cookie: {}={c}\r\n", md_portal::auth::SESSION_COOKIE));
    }
    for (k, v) in extra {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    let mut stream = tokio::net::TcpStream::connect(addr).await.context("connect to the portal")?;
    stream.write_all(req.as_bytes()).await?;
    let mut buf = Vec::new();
    tokio::time::timeout(Duration::from_secs(15), stream.read_to_end(&mut buf)).await.context("the portal did not answer the raw request")??;
    let text = String::from_utf8_lossy(&buf).into_owned();
    let status = text.split_whitespace().nth(1).and_then(|s| s.parse::<u16>().ok()).ok_or_else(|| anyhow!("no status line in {text:?}"))?;
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    Ok((status, body))
}

any_step!(r#"^"([^"]+)" sends the raw request target "([^"]+)" to the portal with the CSRF token$"# =>
    /// `{handle}` in the target is the customer's handle; the target goes out byte for byte.
    async fn sends_raw(w: &mut W, alias: String, target: String) -> Result<()> {
        let h = handle_of(w, &alias)?;
        let token = w.csrf(&alias).await?;
        let cookie = w.browsers.get(&alias).and_then(|b| b.cookie.clone());
        let addr = w.stack()?.portal.addr;
        let (status, body) = raw_request(addr, "GET", &target.replace("{handle}", &h), cookie.as_deref(), &[("X-CSRF-Token", token.as_str())]).await?;
        w.last = md_acceptance::world::Response { status, json: serde_json::from_str(&body).unwrap_or(Value::Null), text: body };
        Ok(())
    });

// ----- the box behind the site -------------------------------------------------------------

fn chain_length(w: &W, alias: &str) -> Result<u64> {
    let c = w.container_of(alias)?;
    let chain = c.state.inner().audit.lock().map_err(|_| anyhow!("audit mutex poisoned"))?;
    chain.len().map_err(|e| anyhow!("audit chain: {e}"))
}

fn standin_calls(w: &W, alias: &str) -> Result<usize> {
    let name = site_name_of(w, alias)?;
    let site = w.stack()?.hosting.runtime.site(&name).ok_or_else(|| anyhow!("no site stand-in {name}"))?;
    Ok(site.calls().len())
}

any_step!(r#"^the audit chain length and the site's call count of "([^"]+)" are noted$"# =>
    async fn note_state(w: &mut W, alias: String) -> Result<()> {
        let (chain, calls) = (chain_length(w, &alias)?, standin_calls(w, &alias)? as u64);
        w.notes.insert(format!("chain:{alias}"), chain);
        w.notes.insert(format!("calls:{alias}"), calls);
        Ok(())
    });

any_step!(r#"^nothing reached the box or the site of "([^"]+)"$"# =>
    /// Refused at the portal or at hosting's allowlist: no call at the site, no audit event.
    async fn nothing_reached(w: &mut W, alias: String) -> Result<()> {
        let (chain, calls) = (chain_length(w, &alias)?, standin_calls(w, &alias)? as u64);
        let (chain0, calls0) = (*w.notes.get(&format!("chain:{alias}")).ok_or_else(|| anyhow!("nothing was noted"))?, w.notes[&format!("calls:{alias}")]);
        ensure!(calls == calls0, "the site stand-in served {} calls since the note", calls - calls0);
        ensure!(chain == chain0, "the audit chain of {alias}'s box grew from {chain0} to {chain}");
        Ok(())
    });

any_step!(r#"^nothing changed on the box of "([^"]+)"$"# =>
    /// The site refused the request itself (422): the box's chain did not move.
    async fn nothing_changed_on_box(w: &mut W, alias: String) -> Result<()> {
        let chain = chain_length(w, &alias)?;
        let chain0 = *w.notes.get(&format!("chain:{alias}")).ok_or_else(|| anyhow!("nothing was noted"))?;
        ensure!(chain == chain0, "the audit chain of {alias}'s box grew from {chain0} to {chain}");
        Ok(())
    });

any_step!(r#"^the audit chain of the container of "([^"]+)" holds a new "([^"]+)" event for class "([^"]+)" and still verifies$"# =>
    /// §8: the site adds nothing to the chain; the box audited the change itself (the
    /// `switch.changed` event is followed by the box's own `consent.sent`).
    async fn chain_holds_event(w: &mut W, alias: String, event_type: String, class: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let chain = c.state.inner().audit.lock().map_err(|_| anyhow!("audit mutex poisoned"))?;
        let n = chain.verify_chain().map_err(|e| anyhow!("the chain does not verify: {e}"))?;
        let events = chain.events(1, 1_000_000).map_err(|e| anyhow!("{e}"))?;
        ensure!(n as usize == events.len(), "verify reports {n} events, the chain holds {}", events.len());
        let before = w.notes.get(&format!("chain:{alias}")).copied().unwrap_or(0);
        let hit = events.iter().rev().find(|e| e.seq > before && e.event_type.to_string() == event_type && e.payload.get("class").and_then(Value::as_str) == Some(class.as_str()));
        ensure!(hit.is_some(), "no new {event_type} event for class {class} after event {before}; the chain after it: {:?}", events.iter().filter(|e| e.seq > before).map(|e| e.event_type.to_string()).collect::<Vec<_>>());
        Ok(())
    });

any_step!(r#"^the status route of "([^"]+)"'s private site reports a reachable box with a verified chain$"# =>
    async fn status_route(w: &mut W, alias: String) -> Result<()> {
        site_request(w, &alias, "GET", "/api/md/status", "without the", None).await?;
        ensure!(w.last.status == 200, "status answered {}", w.last.status);
        let j = &w.last.json;
        ensure!(j["box_reachable"] == true && j["audit"]["ok"] == true && j["classes"].as_u64().unwrap_or(0) >= 1, "status: {j}");
        Ok(())
    });

any_step!(r#"^the response JSON has the error code "([^"]+)" from the private site$"# =>
    async fn site_error_code(w: &mut W, code: String) -> Result<()> {
        let got = w.last.json.get("error").and_then(Value::as_str).unwrap_or("");
        ensure!(got == code, "the error code is {got:?}, expected {code:?}: {}", w.last.text);
        Ok(())
    });

// ----- coverage, preferences, devices, data download ------------------------------------------

any_step!(r#"^the coverage answer lists the fixed statements of the contract verbatim$"# =>
    /// Three recorded, three not recorded, three not covered — each sentence taken from
    /// `contracts/site/README.md` §5 itself.
    async fn coverage_verbatim(w: &mut W) -> Result<()> {
        let contract = std::fs::read_to_string(md_acceptance::build_root().join("contracts/site/README.md")).context("read contracts/site/README.md")?;
        for key in ["recorded", "not_recorded", "not_covered"] {
            let list = w.last.json.get(key).and_then(Value::as_array).ok_or_else(|| anyhow!("no {key} array: {}", w.last.text))?;
            ensure!(list.len() == 3, "{key} lists {} statements", list.len());
            for s in list {
                let s = s.as_str().ok_or_else(|| anyhow!("{key} holds a non-string"))?;
                ensure!(contract.contains(&format!("\"{s}\"")), "{key}: {s:?} is not a statement of the contract");
            }
        }
        Ok(())
    });

any_step!(r#"^the devices answer lists "([^"]+)" of kind "([^"]+)"$"# =>
    async fn devices_list(w: &mut W, name: String, kind: String) -> Result<()> {
        let devices = w.last.json.get("devices").and_then(Value::as_array).ok_or_else(|| anyhow!("no devices array: {}", w.last.text))?;
        ensure!(devices.iter().any(|d| d["name"] == name.as_str() && d["kind"] == kind.as_str() && d["id"].is_string() && d["added_at"].is_string()), "no such device in {devices:?}");
        Ok(())
    });

any_step!(r#"^the data download of the private site shows display name "([^"]+)" and device "([^"]+)"$"# =>
    async fn download_shows_site(w: &mut W, display: String, device: String) -> Result<()> {
        ensure_status(&w.page, 200, "GET /account/data/site.json")?;
        let j: Value = serde_json::from_str(&w.page.text).context("site.json is not JSON")?;
        ensure!(j["preferences"]["display_name"] == display.as_str(), "site.json preferences: {}", j["preferences"]);
        ensure!(j["devices"].as_array().is_some_and(|d| d.iter().any(|x| x["name"] == device.as_str())), "site.json devices: {}", j["devices"]);
        Ok(())
    });

any_step!(r#"^the everything download shows the site of "([^"]+)" with device "([^"]+)"$"# =>
    async fn everything_shows_site(w: &mut W, alias: String, device: String) -> Result<()> {
        w.browse(&alias, "GET", "/account/data/everything.json", None, &[]).await?;
        ensure_status(&w.page, 200, "GET /account/data/everything.json")?;
        let j: Value = serde_json::from_str(&w.page.text).context("everything.json is not JSON")?;
        ensure!(j["site"]["devices"].as_array().is_some_and(|d| d.iter().any(|x| x["name"] == device.as_str())), "everything.json site: {}", j["site"]);
        Ok(())
    });
