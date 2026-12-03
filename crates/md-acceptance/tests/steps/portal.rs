//! The portal through a browser (R116; A-10: every action a plain form POST
//! answered with a 303): the visitor's sign-up (A-13, R63), the landing page
//! and its placeholder plans (A-12, Q118), checkout against the payments
//! simulator (A-11), activation and the proxy password shown once (A-14),
//! the dashboard's switch toggles (R7, R40), the account page and the
//! migration export / confirm (R81, R5, A-15).

use super::{assert_status, W};
use anyhow::{anyhow, ensure, Result};
use md_acceptance::hosted::{self, PortalOptions, CUSTOMER_PASSWORD, PAYMENTS_API_KEY, WEBHOOK_SECRET};
use md_acceptance::world::ensure_status;
use md_portal::SignupMode;
use serde_json::{json, Value};

/// The browser of a visitor who has not signed up yet.
const VISITOR: &str = "the visitor";

fn parse_mode(s: &str) -> SignupMode {
    SignupMode::parse(s)
}

// ----- the stack ----------------------------------------------------------------

any_step!(r#"^the hosted stack is running with sign-up mode "([^"]+)" and invite codes "([^"]+)"$"# =>
    /// Mailbox (admin side open), Layer-1, inference simulator, payments
    /// simulator, hosting controller over the in-process runtime, portal.
    async fn hosted_stack(w: &mut W, mode: String, codes: String) -> Result<()> {
        let options = PortalOptions { signup_mode: parse_mode(&mode), invite_codes: super::list(&codes), ..PortalOptions::default() };
        w.ensure_stack(options).await
    });

any_step!(r#"^the portal runs with sign-up mode "([^"]+)"$"# =>
    /// A-13 / Q117: the portal restarted in the other mode (`open` is dev-only).
    async fn portal_mode(w: &mut W, mode: String) -> Result<()> {
        let codes = w.stack()?.portal.options.invite_codes.clone();
        let stack_options = w.stack()?.portal.options.clone();
        let stack = w.stack.as_mut().ok_or_else(|| anyhow!("the hosted stack is not running"))?;
        stack.restart_portal(PortalOptions { signup_mode: parse_mode(&mode), invite_codes: codes, ..stack_options }).await?;
        w.browsers.clear();
        w.customers.clear();
        Ok(())
    });

// ----- sign-up and log-in (A-13, R63) ------------------------------------------------

/// `POST /signup` as `alias` (the visitor's browser becomes the customer's).
async fn sign_up(w: &mut W, alias: &str, invite: Option<&str>) -> Result<()> {
    let email = w.customer_mut(alias).email.clone();
    let mut fields = vec![("email", email.as_str()), ("password", CUSTOMER_PASSWORD)];
    if let Some(code) = invite {
        fields.push(("invite_code", code));
    }
    w.browse(alias, "POST", "/signup", Some(&fields), &[]).await?;
    let visitor = w.browsers.get(alias).cloned().unwrap_or_default();
    w.browsers.insert(VISITOR.to_string(), visitor);
    Ok(())
}

pub(super) fn logged_in(w: &W, alias: &str) -> bool {
    w.browsers.get(alias).and_then(|b| b.cookie.as_ref()).is_some()
}

/// The first seeded invite code still available, when the portal is invite-only.
fn free_invite(w: &W) -> Result<Option<String>> {
    let portal = &w.stack()?.portal;
    if portal.options.signup_mode == SignupMode::Open {
        return Ok(None);
    }
    for code in &portal.options.invite_codes {
        if portal.state.store().invite_available(code).map_err(|e| anyhow!("portal store: {e}"))? {
            return Ok(Some(code.clone()));
        }
    }
    Err(anyhow!("no unused invite code is left for a new customer"))
}

any_step!(r#"^a visitor signs up as "([^"]+)" with no invite code$"# =>
    async fn visitor_signs_up_without_invite(w: &mut W, alias: String) -> Result<()> {
        sign_up(w, &alias, None).await
    });

any_step!(r#"^a visitor signs up as "([^"]+)" with invite code "([^"]+)"$"# =>
    async fn visitor_signs_up_with_invite(w: &mut W, alias: String, code: String) -> Result<()> {
        sign_up(w, &alias, Some(&code)).await
    });

any_step!(r#"^the sign-up is refused with status (\d+)$"# =>
    /// R63 @refuses: an inline error, no account, no session.
    async fn signup_refused(w: &mut W, status: u16) -> Result<()> {
        ensure!(w.page.status == status, "the sign-up was answered {}, expected {status}: {}", w.page.status, w.page.text.chars().take(400).collect::<String>());
        Ok(())
    });

any_step!(r#"^the sign-up is accepted and "([^"]+)" is logged in$"# =>
    /// R63 @permits: a 303 with the `md_session` cookie; the account page answers.
    async fn signup_accepted(w: &mut W, alias: String) -> Result<()> {
        ensure!(w.page.status == 303, "the sign-up was answered {}, expected 303: {}", w.page.status, w.page.text.chars().take(400).collect::<String>());
        ensure!(logged_in(w, &alias), "no md_session cookie was set for {alias}");
        w.browse(&alias, "GET", "/account", None, &[]).await?;
        ensure_status(&w.page, 200, "the account page")
    });

any_step!(r#"^the visitor is not logged in$"# =>
    async fn visitor_not_logged_in(w: &mut W) -> Result<()> {
        ensure!(!logged_in(w, VISITOR), "the visitor holds a session cookie");
        w.browse(VISITOR, "GET", "/account", None, &[]).await?;
        ensure!(w.page.status == 303, "the account page answered {} to a visitor, expected a redirect to log in", w.page.status);
        Ok(())
    });

any_step!(r#"^the portal has no account for "([^"]+)"$"# =>
    async fn no_account(w: &mut W, alias: String) -> Result<()> {
        let email = W::email_for(&alias);
        let user = w.stack()?.portal.state.store().user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(user.is_none(), "the portal has an account for {email}");
        Ok(())
    });

any_step!(r#"^the portal has an account for "([^"]+)"$"# =>
    async fn has_account(w: &mut W, alias: String) -> Result<()> {
        let email = W::email_for(&alias);
        let user = w.stack()?.portal.state.store().user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(user.is_some(), "the portal has no account for {email}");
        Ok(())
    });

any_step!(r#"^the invite code "([^"]+)" is used up$"# =>
    /// R63: one invite, one account.
    async fn invite_used(w: &mut W, code: String) -> Result<()> {
        let available = w.stack()?.portal.state.store().invite_available(&code).map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!available, "invite code {code} is still available");
        Ok(())
    });

any_step!(r#"^a customer "([^"]+)" signed up with invite code "([^"]+)"$"# =>
    async fn customer_signed_up(w: &mut W, alias: String, code: String) -> Result<()> {
        sign_up(w, &alias, Some(&code)).await?;
        ensure!(w.page.status == 303 && logged_in(w, &alias), "sign-up of {alias} was answered {}: {}", w.page.status, w.page.text.chars().take(400).collect::<String>());
        Ok(())
    });

// ----- pages ---------------------------------------------------------------------

any_step!(r#"^a visitor opens "([^"]+)" on the portal$"# =>
    async fn visitor_opens(w: &mut W, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.browse(VISITOR, &method, &path, None, &[]).await
    });

any_step!(r#"^"([^"]+)" opens "([^"]+)" on the portal$"# =>
    async fn customer_opens(w: &mut W, alias: String, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.browse(&alias, &method, &path, None, &[]).await
    });

any_step!(r#"^"([^"]+)" is redirected to "([^"]+)"$"# =>
    async fn redirected_to(w: &mut W, alias: String, target: String) -> Result<()> {
        ensure!(w.page.status == 303, "{alias}'s request was answered {}, expected 303: {}", w.page.status, w.page.text.chars().take(400).collect::<String>());
        let got = w.page.location_path().unwrap_or_default();
        ensure!(got == target, "{alias} was redirected to {got:?}, expected {target:?}");
        Ok(())
    });

any_step!(r#"^the page lists plan 0 "([^"]+)", plan 1 "([^"]+)" and plan 2 "([^"]+)"$"# =>
    /// R116: the three plans of the landing page.
    async fn page_lists_plans(w: &mut W, p0: String, p1: String, p2: String) -> Result<()> {
        let html = &w.page.text;
        for (code, name) in [(0, &p0), (1, &p1), (2, &p2)] {
            ensure!(html.contains(&format!("<h3>{name}<")), "the page does not list plan {code} {name:?}");
            let choose = format!("plan={code}\"");
            let checkout = format!("/checkout/{code}\"");
            ensure!(html.contains(&choose) || html.contains(&checkout), "the page offers no Choose button for plan {code}");
        }
        Ok(())
    });

any_step!(r#"^the page marks every price as a placeholder$"# =>
    /// A-12 / Q118: every price is a placeholder, and says so.
    async fn page_placeholder_prices(w: &mut W) -> Result<()> {
        let n = w.page.text.matches("placeholder price (Q118)").count();
        ensure!(n == 3, "the page marks {n} prices as placeholders, expected 3");
        Ok(())
    });

any_step!(r#"^the page says sign-up is invite-only$"# =>
    /// A-13 / R63: the gate is stated on the page.
    async fn page_invite_only(w: &mut W) -> Result<()> {
        ensure!(w.page.text.contains("invite-only"), "the page does not say sign-up is invite-only");
        Ok(())
    });

// ----- checkout and the payment simulator (A-11) ------------------------------------

/// `GET /checkout/{plan}` as `alias` (the confirmation page; nothing is created on GET,
/// QA2 F2), then its CSRF'd `POST /checkout/{plan}`: 303 to the simulator's page; the
/// session id is remembered.
async fn start_checkout(w: &mut W, alias: &str, plan: u32) -> Result<()> {
    w.browse(alias, "GET", &format!("/checkout/{plan}"), None, &[]).await?;
    ensure_status(&w.page, 200, &format!("the checkout confirmation page of plan {plan}"))?;
    ensure!(w.page.text.contains("Continue to payment"), "the checkout page of plan {plan} offers no \"Continue to payment\" button");
    let csrf = hosted::csrf_token(&w.page.text).ok_or_else(|| anyhow!("no CSRF token on the checkout page of {alias}"))?;
    w.browse(alias, "POST", &format!("/checkout/{plan}"), Some(&[("csrf", csrf.as_str())]), &[]).await?;
    ensure_status(&w.page, 303, &format!("checkout of plan {plan}"))?;
    let location = w.page.location.clone().unwrap_or_default();
    let session_id = location.rsplit('/').next().unwrap_or("").to_string();
    ensure!(session_id.starts_with(md_payments_sim::SESSION_ID_PREFIX), "checkout did not redirect to a simulator session: {location}");
    w.checkout_sessions.insert(alias.to_string(), session_id);
    Ok(())
}

pub(super) fn session_of(w: &W, alias: &str) -> Result<String> {
    w.checkout_sessions.get(alias).cloned().ok_or_else(|| anyhow!("{alias} started no checkout in this scenario"))
}

/// `POST {sim}/checkout/{id}/pay`: the simulator marks the session paid,
/// delivers the webhook, and answers 303 to the portal's return URL.
async fn pay(w: &mut W, alias: &str) -> Result<()> {
    let id = session_of(w, alias)?;
    let sim = w.stack()?.payments.base.clone();
    w.browse(alias, "POST", &format!("{sim}/checkout/{id}/pay"), Some(&[]), &[]).await?;
    ensure_status(&w.page, 303, "the simulator's pay form")?;
    Ok(())
}

/// Follow the simulator's redirect (`/checkout/return?session_id=…`) on the portal.
pub(super) async fn follow_return(w: &mut W, alias: &str) -> Result<()> {
    let path = w.page.location_path().ok_or_else(|| anyhow!("the simulator did not redirect back to the portal"))?;
    ensure!(path.starts_with("/checkout/return?session_id="), "the simulator redirected to {path:?}, expected the portal's return URL");
    w.browse(alias, "GET", &path, None, &[]).await
}

/// `GET {sim}/v1/checkout/sessions/{id}` with the API key.
async fn sim_session(w: &mut W, alias: &str) -> Result<Value> {
    let id = session_of(w, alias)?;
    let sim = w.stack()?.payments.base.clone();
    w.call(&sim, "GET", &format!("/v1/checkout/sessions/{id}"), Some(PAYMENTS_API_KEY), None).await?;
    assert_status(w, 200)?;
    Ok(w.last.json.clone())
}

any_step!(r#"^"([^"]+)" starts checkout for plan (\d+)$"# =>
    async fn customer_starts_checkout(w: &mut W, alias: String, plan: u32) -> Result<()> {
        start_checkout(w, &alias, plan).await
    });

any_step!(r#"^"([^"]+)" is redirected to the payment simulator's checkout page$"# =>
    /// A-11: a Stripe-Checkout-shaped hosted page; the portal never sees a card.
    async fn redirected_to_simulator(w: &mut W, alias: String) -> Result<()> {
        let id = session_of(w, &alias)?;
        let sim = w.stack()?.payments.base.clone();
        let expected = format!("{sim}/checkout/{id}");
        ensure!(w.page.location.as_deref() == Some(expected.as_str()), "redirected to {:?}, expected {expected}", w.page.location);
        w.browse(&alias, "GET", &expected, None, &[]).await?;
        ensure_status(&w.page, 200, "the simulator's checkout page")?;
        ensure!(w.page.text.contains("SIMULATOR"), "the simulator's page does not say it is a simulator");
        Ok(())
    });

any_step!(r#"^"([^"]+)" pays on the payment simulator$"# =>
    async fn customer_pays(w: &mut W, alias: String) -> Result<()> {
        pay(w, &alias).await
    });

any_step!(r#"^the payment simulator reports the session as paid with its webhook delivered$"# =>
    async fn simulator_reports_paid(w: &mut W) -> Result<()> {
        let alias = w.checkout_sessions.keys().last().cloned().ok_or_else(|| anyhow!("nobody started a checkout"))?;
        let s = sim_session(w, &alias).await?;
        ensure!(s["status"] == "paid", "the session is {}, expected paid", s["status"]);
        ensure!(s["webhook_delivered"] == true, "the webhook was not delivered: {s}");
        Ok(())
    });

any_step!(r#"^"([^"]+)" follows the payment simulator's return to the portal$"# =>
    async fn customer_follows_return(w: &mut W, alias: String) -> Result<()> {
        follow_return(w, &alias).await
    });

any_step!(r#"^the payment simulator's webhook for "([^"]+)"'s last payment is delivered again$"# =>
    /// The same `checkout.session.completed`, signed with the shared secret,
    /// posted once more: activation must be idempotent.
    async fn webhook_redelivered(w: &mut W, alias: String) -> Result<()> {
        let s = sim_session(w, &alias).await?;
        let event = json!({
            "type": md_payments_sim::EVENT_CHECKOUT_COMPLETED,
            "session_id": s["id"],
            "payment_ref": s["payment_ref"],
            "amount_cents": s["amount_cents"],
            "currency": s["currency"],
            "customer_ref": s["customer_ref"],
            "plan_code": s["plan_code"],
        });
        let body = serde_json::to_vec(&event)?;
        let signature = md_payments_sim::hmac::hmac_sha3_256_hex(WEBHOOK_SECRET.as_bytes(), &body);
        let url = format!("{}/webhooks/payments", w.portal_base()?);
        let resp = w.http.post(&url).header("content-type", "application/json").header(md_payments_sim::SIGNATURE_HEADER, signature).body(body).send().await?;
        w.record(resp).await
    });

pub(super) fn subscription_status(w: &W, alias: &str, plan: i64) -> Result<String> {
    let email = w.customer(alias)?.email.clone();
    let store = w.stack()?.portal.state.store();
    let user = store.user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("no account for {alias}"))?;
    let subs = store.subscriptions_for_user(&user.id).map_err(|e| anyhow!("portal store: {e}"))?;
    let sub = subs.iter().rfind(|s| s.plan_code == plan).ok_or_else(|| anyhow!("{alias} has no plan {plan} subscription"))?;
    Ok(sub.status.clone())
}

any_step!(r#"^"([^"]+)"'s plan (\d+) subscription is "([^"]+)"$"# =>
    async fn subscription_is(w: &mut W, alias: String, plan: i64, status: String) -> Result<()> {
        let got = subscription_status(w, &alias, plan)?;
        ensure!(got == status, "{alias}'s plan {plan} subscription is {got:?}, expected {status:?}");
        Ok(())
    });

any_step!(r#"^the portal holds exactly (\d+) payment records?$"# =>
    async fn payment_records(w: &mut W, n: i64) -> Result<()> {
        let got = w.stack()?.portal.state.store().payment_count().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(got == n, "the portal holds {got} payment records, expected {n}");
        Ok(())
    });

// ----- activation (R116, A-14) -----------------------------------------------------

/// Sign up (with a free invite when invite-only), check out plan `plan`, pay, return.
async fn subscribe(w: &mut W, alias: &str, plan: u32) -> Result<()> {
    if !logged_in(w, alias) {
        let invite = free_invite(w)?;
        sign_up(w, alias, invite.as_deref()).await?;
        ensure!(w.page.status == 303 && logged_in(w, alias), "sign-up of {alias} was answered {}: {}", w.page.status, w.page.text.chars().take(400).collect::<String>());
    }
    start_checkout(w, alias, plan).await?;
    pay(w, alias).await?;
    follow_return(w, alias).await?;
    ensure_status(&w.page, 303, "the portal's return page")?;
    let status = subscription_status(w, alias, i64::from(plan))?;
    ensure!(status == "active", "{alias}'s plan {plan} subscription is {status:?} after paying");
    Ok(())
}

/// `GET /activate` (the confirmation page; nothing is created on GET, QA2 F2), then its
/// CSRF'd `POST /activate`; the password shown on the page is remembered for the proxy steps.
async fn activate(w: &mut W, alias: &str) -> Result<()> {
    w.browse(alias, "GET", "/activate", None, &[]).await?;
    ensure_status(&w.page, 200, "the activation confirmation page")?;
    ensure!(w.page.text.contains("Create my hosted LocalDefender"), "the activation page offers no \"Create my hosted LocalDefender\" button");
    let csrf = hosted::csrf_token(&w.page.text).ok_or_else(|| anyhow!("no CSRF token on the activation page of {alias}"))?;
    w.browse(alias, "POST", "/activate", Some(&[("csrf", csrf.as_str())]), &[]).await?;
    ensure_status(&w.page, 200, "the activation page")?;
    if let Some(p) = hosted::dl_secret(&w.page.text, "Password") {
        w.customer_mut(alias).proxy_password = Some(p);
    }
    Ok(())
}

any_step!(r#"^a customer "([^"]+)" with an active plan (\d+) subscription$"# =>
    async fn customer_with_subscription(w: &mut W, alias: String, plan: u32) -> Result<()> {
        subscribe(w, &alias, plan).await
    });

any_step!(r#"^a customer "([^"]+)" with an activated hosted container$"# =>
    /// R116: sign-up, payment, activation — only then a container.
    async fn customer_with_container(w: &mut W, alias: String) -> Result<()> {
        subscribe(w, &alias, 0).await?;
        activate(w, &alias).await?;
        ensure!(w.customer(&alias)?.proxy_password.is_some(), "the activation page of {alias} showed no proxy password");
        Ok(())
    });

any_step!(r#"^"([^"]+)" activates the hosted container on the portal$"# =>
    /// QA2 F2: `GET /activate` only confirms; the CSRF'd `POST /activate` creates the container.
    async fn customer_activates(w: &mut W, alias: String) -> Result<()> {
        activate(w, &alias).await
    });

any_step!(r#"^the page shows the proxy host, port, username and a password$"# =>
    /// A-14: the password, once, to its owner.
    async fn page_shows_proxy_with_password(w: &mut W) -> Result<()> {
        let html = w.page.text.clone();
        for term in ["Proxy host", "Proxy port", "Username"] {
            ensure!(hosted::dl_code(&html, term).is_some_and(|v| !v.is_empty()), "the page shows no {term}");
        }
        let password = hosted::dl_secret(&html, "Password").ok_or_else(|| anyhow!("the page shows no proxy password"))?;
        ensure!(password.len() >= 16, "the proxy password is suspiciously short");
        if let Some(alias) = w.browsers.iter().find(|(_, b)| b.cookie.is_some()).map(|(a, _)| a.clone()).filter(|a| a != VISITOR) {
            w.customer_mut(&alias).proxy_password = Some(password);
        }
        Ok(())
    });

any_step!(r#"^the page shows the proxy host, port and username but no password$"# =>
    /// A-14: a second visit never shows the password again.
    async fn page_shows_proxy_without_password(w: &mut W) -> Result<()> {
        let html = &w.page.text;
        for term in ["Proxy host", "Proxy port", "Username"] {
            ensure!(hosted::dl_code(html, term).is_some_and(|v| !v.is_empty()), "the page shows no {term}");
        }
        ensure!(hosted::dl_secret(html, "Password").is_none(), "the page shows the proxy password again");
        Ok(())
    });

any_step!(r#"^the portal database does not contain the proxy password of "([^"]+)"$"# =>
    /// Hard rule 4: the portal stores no proxy password.
    async fn portal_db_lacks_password(w: &mut W, alias: String) -> Result<()> {
        let password = w.customer(&alias)?.proxy_password.clone().ok_or_else(|| anyhow!("no proxy password was shown to {alias}"))?;
        let dump = w.stack()?.portal.state.store().dump_text().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!dump.contains(&password), "the portal database contains {alias}'s proxy password");
        Ok(())
    });

// ----- dashboard (R7, R40) ----------------------------------------------------------

any_step!(r#"^"([^"]+)" opens the dashboard$"# =>
    async fn opens_dashboard(w: &mut W, alias: String) -> Result<()> {
        w.browse(&alias, "GET", "/app", None, &[]).await?;
        ensure_status(&w.page, 200, "the dashboard")
    });

any_step!(r#"^the dashboard lists class "([^"]+)" with egress (on|off) and capture (on|off)$"# =>
    async fn dashboard_lists_class(w: &mut W, class: String, egress: String, capture: String) -> Result<()> {
        let gates = hosted::dashboard_gates(&w.page.text, &class).ok_or_else(|| anyhow!("the dashboard does not list class {class}"))?;
        ensure!(gates.len() >= 2, "the row of {class} shows {} gates", gates.len());
        ensure!(gates[0] == super::on(&egress), "the dashboard shows {class} egress {}, expected {egress}", if gates[0] { "on" } else { "off" });
        ensure!(gates[1] == super::on(&capture), "the dashboard shows {class} capture {}, expected {capture}", if gates[1] { "on" } else { "off" });
        Ok(())
    });

any_step!(r#"^"([^"]+)" turns (egress|capture) (on|off) for class "([^"]+)" from the dashboard$"# =>
    /// `POST /app/switch/{class}` → hosting mgmt `PUT /v1/switchboard/{class}` → 303 `/app`.
    async fn turns_switch(w: &mut W, alias: String, gate: String, value: String, class: String) -> Result<()> {
        w.post_form(&alias, &format!("/app/switch/{class}"), &[("switch", gate.as_str()), ("value", value.as_str())]).await?;
        ensure_status(&w.page, 303, "the switch toggle")?;
        Ok(())
    });

// ----- the R24 sweep ---------------------------------------------------------------

any_step!(r#"^"([^"]+)" opens every portal page$"# =>
    /// Every page a customer can see, recorded for the identifier sweep.
    async fn opens_every_page(w: &mut W, alias: String) -> Result<()> {
        w.swept_pages.clear();
        for path in ["/", "/plans", "/account", "/activate", "/onboarding", "/app", "/api/me/container"] {
            w.browse(&alias, "GET", path, None, &[]).await?;
            ensure!(w.page.status == 200, "{path} answered {} for {alias}", w.page.status);
            let body = w.page.text.clone();
            w.swept_pages.push((path.to_string(), body));
        }
        Ok(())
    });

// ----- account, upgrade, migration (R81, R5, A-15) ----------------------------------

any_step!(r#"^"([^"]+)" upgrades to plan (\d+) and pays$"# =>
    async fn upgrades(w: &mut W, alias: String, plan: u32) -> Result<()> {
        start_checkout(w, &alias, plan).await?;
        pay(w, &alias).await?;
        follow_return(w, &alias).await?;
        ensure_status(&w.page, 303, "the portal's return page")
    });

any_step!(r#"^"([^"]+)" exports their data for migration$"# =>
    /// `POST /account/migrate/export` → hosting export → the box's bundle;
    /// the key and the bundle are taken from the page, the exporting box's
    /// state is snapshotted for the import assertions.
    async fn exports(w: &mut W, alias: String) -> Result<()> {
        let container = w.container_of(&alias)?;
        w.post_form(&alias, "/account/migrate/export", &[]).await?;
        ensure_status(&w.page, 200, "the export page")?;
        let (key, bundle) = hosted::export_from_page(&w.page.text)?;
        let bundle_id = hosted::dl_code(&w.page.text, "Bundle id").ok_or_else(|| anyhow!("the export page shows no bundle id"))?;
        let export = json!({ "bundle_id": bundle_id, "migration_key": key, "bundle": bundle });
        w.export = Some(W::capture_export(&container.state, &export)?);
        Ok(())
    });

any_step!(r#"^the export page shows the migration key once and offers the encrypted bundle$"# =>
    /// A-15: the key is on this page and nowhere else.
    async fn export_page_shows_key(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        ensure!(w.page.text.contains(&export.migration_key), "the export page does not show the migration key");
        ensure!(w.page.text.matches(&export.migration_key).count() == 1, "the migration key appears more than once on the page");
        ensure!(export.bundle.get("alg").and_then(Value::as_str) == Some("AES-256-GCM"), "the bundle is not AES-256-GCM sealed: {}", export.bundle);
        ensure!(export.bundle.get("ct").and_then(Value::as_str).is_some_and(|ct| !ct.is_empty()), "the bundle carries no ciphertext");
        Ok(())
    });

any_step!(r#"^the migration key does not appear on "([^"]+)"'s account page$"# =>
    async fn key_not_on_account_page(w: &mut W, alias: String) -> Result<()> {
        let key = w.export()?.migration_key.clone();
        w.browse(&alias, "GET", "/account", None, &[]).await?;
        ensure_status(&w.page, 200, "the account page")?;
        ensure!(!w.page.text.contains(&key), "the account page shows the migration key again");
        Ok(())
    });

any_step!(r#"^the portal database does not contain the migration key$"# =>
    /// A-15: the portal keeps neither the key nor the bundle.
    async fn portal_db_lacks_key(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let dump = w.stack()?.portal.state.store().dump_text().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!dump.contains(&export.migration_key), "the portal database contains the migration key");
        if let Some(ct) = export.bundle.get("ct").and_then(Value::as_str) {
            ensure!(!dump.contains(ct), "the portal database contains the bundle");
        }
        Ok(())
    });

any_step!(r#"^"([^"]+)" confirms the migration$"# =>
    /// `POST /account/migrate/confirm` → hosting purge (box `hosting.purge`, R5).
    async fn confirms_migration(w: &mut W, alias: String) -> Result<()> {
        w.post_form(&alias, "/account/migrate/confirm", &[]).await?;
        ensure_status(&w.page, 303, "the migration confirmation")
    });

any_step!(r#"^"([^"]+)"'s account page shows the plan (\d+) subscription as "([^"]+)"$"# =>
    async fn account_page_shows_subscription(w: &mut W, alias: String, plan: i64, status: String) -> Result<()> {
        w.browse(&alias, "GET", "/account", None, &[]).await?;
        ensure_status(&w.page, 200, "the account page")?;
        let needle = format!("(plan {plan})</td><td><code>{status}</code>");
        ensure!(w.page.text.contains(&needle), "the account page does not show the plan {plan} subscription as {status}");
        Ok(())
    });
