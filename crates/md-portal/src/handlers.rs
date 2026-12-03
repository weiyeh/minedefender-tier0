//! Route handlers of the portal (BRIEF2 §5 "Pages (GET) and actions (POST)") and the
//! [`router`]. Every action is a plain form POST answered with a 303 (htmx is only an
//! enhancement, A-10); every state-changing POST checks the session's CSRF token; every
//! call to hosting carries `MD_HOSTING_TOKEN` and the browser never talks to hosting.

use crate::adapters::{CheckoutRequest, HostingError};
use crate::auth;
use crate::error::AppError;
use crate::store::{Container, Plan, SessionRow, Subscription, User};
use crate::content::{self, Content};
use crate::start::{self, NextStep, Persona};
use crate::views::{self, AccountView, DashboardData, VerifyState};
use crate::{AppState, SignupMode, SERVICE_NAME};
use axum::body::Bytes;
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use axum_extra::extract::CookieJar;
use maud::Markup;
use serde::Deserialize;
use serde_json::{json, Value};

/// Largest request body accepted (forms and the webhook).
pub const MAX_BODY_BYTES: usize = 256 * 1024;
/// Placeholder currency of every plan (Q118).
pub const CURRENCY: &str = "USD";

// ---------------------------------------------------------------------------
// Session extractors
// ---------------------------------------------------------------------------

/// The logged-in user and the session row (CSRF token) behind the `md_session` cookie.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub user: User,
    pub session: SessionRow,
}

impl CurrentUser {
    /// Refuse a POST whose `csrf` field is missing or differs from the session's token.
    pub fn check_csrf(&self, given: Option<&str>) -> Result<(), AppError> {
        match given {
            Some(t) if auth::constant_time_eq(t.as_bytes(), self.session.csrf_token.as_bytes()) => Ok(()),
            _ => Err(AppError::Forbidden("the form token does not match this session (CSRF); reload the page and try again")),
        }
    }

    /// The session's CSRF token, for the forms of a page.
    pub fn csrf(&self) -> &str {
        &self.session.csrf_token
    }
}

fn lookup(state: &AppState, parts: &Parts) -> Result<Option<CurrentUser>, AppError> {
    let jar = CookieJar::from_headers(&parts.headers);
    let Some(cookie) = jar.get(auth::SESSION_COOKIE) else { return Ok(None) };
    let value = cookie.value();
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(None);
    }
    Ok(state.store().session_by_cookie(value)?.map(|(session, user)| CurrentUser { user, session }))
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let path = parts.uri.path().to_owned();
        lookup(state, parts)?.ok_or(AppError::LoginRequired { next: path.clone(), json: path.starts_with("/api/") })
    }
}

/// The logged-in user, if any (public pages).
#[derive(Debug, Clone)]
pub struct MaybeUser(pub Option<CurrentUser>);

impl FromRequestParts<AppState> for MaybeUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Ok(MaybeUser(lookup(state, parts)?))
    }
}

fn see_other(to: &str) -> Response {
    Redirect::to(to).into_response()
}

fn page(markup: Markup) -> Response {
    markup.into_response()
}

fn page_with(status: StatusCode, markup: Markup) -> Response {
    (status, markup).into_response()
}

fn nav(u: &MaybeUser) -> (Option<&User>, Option<&str>) {
    match &u.0 {
        Some(cu) => (Some(&cu.user), Some(cu.csrf())),
        None => (None, None),
    }
}

/// Where a logged-in user lands: the dashboard with a container, activation with an
/// active hosted plan, otherwise the plans.
pub(crate) async fn home_for(state: &AppState, user: &User) -> Result<String, AppError> {
    // A customer with a container lands on their private site (`/md/<handle>/` when hosting
    // reports a site, else the device guide `/c/<handle>`).
    // A customer whose LocalDefender is verified and who has not yet answered lands on the
    // removal prompt (it is asked once; "not now" ends it).
    if crate::verify::prompt_due(state, user)?.is_some() {
        return Ok("/account/transfer".to_owned());
    }
    if let Some(c) = state.store().live_container_for_user(&user.id)? {
        if crate::site::site_link(state, &c).await == crate::site::SiteLink::Available {
            return Ok(crate::private::site_address(&c));
        }
        return Ok(crate::private::address(&c));
    }
    let subs = state.store().subscriptions_for_user(&user.id)?;
    if subs.iter().any(|s| s.status == "active" && s.plan_code == 0) {
        return Ok("/activate".to_owned());
    }
    if subs.iter().any(|s| s.status == "active") {
        return Ok("/account?notice=ships".to_owned());
    }
    Ok("/plans".to_owned())
}

// ---------------------------------------------------------------------------
// Public pages
// ---------------------------------------------------------------------------

/// The one next step that applies to this visitor or user (the start and plans pages).
fn next_step(state: &AppState, user: Option<&User>) -> Result<NextStep, AppError> {
    let Some(user) = user else { return Ok(NextStep::Visitor) };
    if state.store().live_container_for_user(&user.id)?.is_some() {
        return Ok(if state.store().onboarding_step(&user.id)? > 3 { NextStep::Dashboard } else { NextStep::Onboarding });
    }
    let subs = state.store().subscriptions_for_user(&user.id)?;
    if subs.iter().any(|s| s.status == "active" && s.plan_code == 0) {
        return Ok(NextStep::Activate);
    }
    if subs.iter().any(|s| s.status == "active") {
        return Ok(NextStep::AwaitingBox);
    }
    Ok(NextStep::ChoosePlan)
}

#[derive(Debug, Deserialize)]
struct StartQuery {
    /// Who the page is worded for: `family`, `privacy`, `curious`.
    #[serde(rename = "for")]
    audience: Option<String>,
    /// `1` shows drafts in place of published content, to an admin only.
    preview: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PreviewQuery {
    preview: Option<String>,
}

/// The marketing-controlled content as this viewer sees it.
fn content_for(state: &AppState, user: Option<&User>, persona: Persona, next: NextStep, preview: Option<&str>) -> Result<Content, AppError> {
    Ok(Content::load(state.store(), user, persona, next, content::wants_preview(user, preview))?)
}

/// The content of a page that is not the start page: the viewer's own variants (their
/// journey stage, `Persona::General`), and drafts only when an administrator or editor asks.
pub(crate) fn page_content(state: &AppState, user: Option<&User>, preview: Option<&str>) -> Result<Content, AppError> {
    content_for(state, user, Persona::General, next_step(state, user)?, preview)
}

/// `GET /[?for=]` — the start page (R116): what MineDefender is, what the visitor gets,
/// the logged-in user's next step, the plans.
async fn landing(State(state): State<AppState>, u: MaybeUser, Query(q): Query<StartQuery>) -> Result<Response, AppError> {
    let plans = state.store().list_plans()?;
    let (user, csrf) = nav(&u);
    let next = next_step(&state, user)?;
    let persona = Persona::parse(q.audience.as_deref());
    let c = content_for(&state, user, persona, next, q.preview.as_deref())?;
    Ok(page(start::start_page(&plans, user, csrf, state.config().signup_mode, persona, next, &c)))
}

/// `GET /learn` — the lessons, for anyone; no container needed.
async fn learn(State(state): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let (user, csrf) = nav(&u);
    let lessons: Value = serde_json::from_str(start::LESSONS_JSON).unwrap_or(Value::Null);
    let c = page_content(&state, user, q.preview.as_deref())?;
    Ok(page(start::learn_page(user, csrf, &lessons, &c)))
}

/// `GET /setup` — the proxy settings and per-device instructions, once a container exists.
async fn setup(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else { return no_container_redirect(&state, &user.user).await };
    let content = content_for(&state, Some(&user.user), Persona::General, next_step(&state, Some(&user.user))?, None)?;
    Ok(page(start::setup_page(&user.user, user.csrf(), &c, None, &content)))
}

/// `POST /setup/reveal` (CSRF) — show the proxy password once more; audited.
async fn setup_reveal(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else { return no_container_redirect(&state, &user.user).await };
    let rec = state.hosting().status(&c.hosting_customer_id, true).await?;
    state.store().audit(Some(&user.user.id), "proxy_password.revealed", Some("set up a device"))?;
    let content = content_for(&state, Some(&user.user), Persona::General, next_step(&state, Some(&user.user))?, None)?;
    Ok(page(start::setup_page(&user.user, user.csrf(), &c, rec.proxy.password.as_deref(), &content)))
}

#[derive(Debug, Deserialize)]
struct NoticeQuery {
    notice: Option<String>,
    preview: Option<String>,
}

/// `GET /plans`.
async fn plans(State(state): State<AppState>, u: MaybeUser, Query(q): Query<NoticeQuery>) -> Result<Response, AppError> {
    let plans = state.store().list_plans()?;
    let (user, csrf) = nav(&u);
    let next = next_step(&state, user)?;
    let c = content_for(&state, user, Persona::General, next, q.preview.as_deref())?;
    Ok(page(crate::paystub::with_banner(&state, views::plans_page(&plans, user, csrf, state.config().signup_mode, q.notice.as_deref(), next, &c), false)))
}

#[derive(Debug, Deserialize)]
struct SignupQuery {
    plan: Option<i64>,
}

/// `GET /signup`.
async fn signup_form(State(state): State<AppState>, Query(q): Query<SignupQuery>) -> Result<Response, AppError> {
    let c = page_content(&state, None, None)?;
    Ok(page(views::signup_page(&c, state.config().signup_mode, None, "", q.plan, "")))
}

#[derive(Debug, Deserialize)]
struct SignupForm {
    email: String,
    password: String,
    #[serde(default)]
    invite_code: Option<String>,
    #[serde(default)]
    plan: Option<i64>,
}

/// `POST /signup` — email, password ≥ 12 chars, invite code in `invited` mode (A-13);
/// errors inline (422); on success the account is created, logged in, and sent to the
/// chosen plan's checkout or the plans.
async fn signup(State(state): State<AppState>, jar: CookieJar, Form(f): Form<SignupForm>) -> Result<Response, AppError> {
    let mode = state.config().signup_mode;
    let invite = f.invite_code.as_deref().map(str::trim).unwrap_or("");
    let content = page_content(&state, None, None)?;
    let fail = |msg: &str| page_with(StatusCode::UNPROCESSABLE_ENTITY, views::signup_page(&content, mode, Some(msg), f.email.trim(), f.plan, invite));
    let Some(email) = auth::normalise_email(&f.email) else { return Ok(fail("Enter a valid email address.")) };
    if !auth::password_ok(&f.password) {
        return Ok(fail("The password must be at least 12 characters."));
    }
    if mode == SignupMode::Invited {
        if invite.is_empty() {
            return Ok(fail("Sign-up is invite-only until counsel's review (R63): an invite code is required."));
        }
        if !state.store().invite_available(invite)? {
            return Ok(fail("That invite code is unknown or already used."));
        }
    }
    let hash = auth::hash_password(state.hasher(), &f.password)?;
    let user = match state.store().create_user(&email, &hash, "customer") {
        Ok(u) => u,
        Err(crate::store::StoreError::DuplicateEmail) => return Ok(fail("That email is already registered; log in instead.")),
        Err(e) => return Err(e.into()),
    };
    if mode == SignupMode::Invited && !state.store().consume_invite(invite, &user.id)? {
        // Lost a race for the same code: the account exists but may not proceed.
        state.store().audit(Some(&user.id), "signup.invite_race", None)?;
        return Ok(fail("That invite code was just used; ask for another."));
    }
    state.store().audit(Some(&user.id), "signup", Some(mode.as_str()))?;
    let (cookie_value, _csrf) = state.store().create_session(&user.id, state.config().session_ttl_secs)?;
    state.store().audit(Some(&user.id), "login", Some("after signup"))?;
    let next = match f.plan {
        Some(p) => format!("/checkout/{p}"),
        None => "/plans".to_owned(),
    };
    let jar = jar.add(auth::session_cookie(&cookie_value, state.config().cookie_secure));
    Ok((jar, see_other(&next)).into_response())
}

#[derive(Debug, Deserialize)]
struct LoginQuery {
    next: Option<String>,
    notice: Option<String>,
}

/// `GET /login`.
async fn login_form(State(state): State<AppState>, Query(q): Query<LoginQuery>) -> Result<Response, AppError> {
    let c = page_content(&state, None, None)?;
    Ok(page(views::login_page(&c, None, "", auth::safe_next(q.next.as_deref()).as_deref(), q.notice.as_deref())))
}

#[derive(Debug, Deserialize)]
struct LoginForm {
    email: String,
    password: String,
    #[serde(default)]
    next: Option<String>,
}

/// `POST /login` — argon2id verify, new session cookie, 303 to `next` or home.
async fn login(State(state): State<AppState>, jar: CookieJar, Form(f): Form<LoginForm>) -> Result<Response, AppError> {
    let next = auth::safe_next(f.next.as_deref());
    let email = auth::normalise_email(&f.email).unwrap_or_default();
    let user = state.store().user_by_email(&email)?;
    let ok = match &user {
        Some(u) => auth::verify_password(state.hasher(), &f.password, &u.password_hash),
        // Burn the same time on an unknown email so timing does not reveal registration.
        None => {
            let _ = auth::verify_password(state.hasher(), &f.password, "$argon2id$v=19$m=1024,t=1,p=1$c2FsdHNhbHRzYWx0$Qy7Z7Uu4a5QmDqJm0bLJ6uE8nQ8iO3+1h0bRk4m5P2M");
            false
        }
    };
    let Some(user) = user.filter(|_| ok) else {
        let c = page_content(&state, None, None)?;
        return Ok(page_with(StatusCode::UNAUTHORIZED, views::login_page(&c, Some("Wrong email or password."), f.email.trim(), next.as_deref(), None)));
    };
    let (cookie_value, _csrf) = state.store().create_session(&user.id, state.config().session_ttl_secs)?;
    state.store().audit(Some(&user.id), "login", None)?;
    let target = match next {
        Some(n) => n,
        None => home_for(&state, &user).await?,
    };
    let jar = jar.add(auth::session_cookie(&cookie_value, state.config().cookie_secure));
    Ok((jar, see_other(&target)).into_response())
}

#[derive(Debug, Deserialize)]
struct CsrfForm {
    #[serde(default)]
    csrf: Option<String>,
}

/// `POST /logout` (CSRF) — deletes the session, clears the cookie, 303 `/`.
async fn logout(State(state): State<AppState>, user: CurrentUser, jar: CookieJar, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    state.store().delete_session(&user.session.id)?;
    state.store().audit(Some(&user.user.id), "logout", None)?;
    let jar = jar.add(auth::clear_session_cookie(state.config().cookie_secure));
    Ok((jar, see_other("/login?notice=logged_out")).into_response())
}

// ---------------------------------------------------------------------------
// Checkout, webhook, activation
// ---------------------------------------------------------------------------

fn plan_or_404(state: &AppState, code: i64) -> Result<Plan, AppError> {
    state.store().plan(code)?.ok_or(AppError::NotFound)
}

/// Create the pending subscription and the processor session; the 303 target.
async fn start_checkout(state: &AppState, user: &User, plan: &Plan) -> Result<String, AppError> {
    let subs = state.store().subscriptions_for_user(&user.id)?;
    if subs.iter().any(|s| s.status == "active" && s.plan_code == plan.code) {
        return Ok("/account?notice=already".to_owned());
    }
    let req = CheckoutRequest {
        amount_cents: u64::try_from(plan.price_cents).unwrap_or(0),
        currency: CURRENCY.to_owned(),
        plan_code: u32::try_from(plan.code).unwrap_or(0),
        customer_ref: user.id.clone(),
        success_url: format!("{}/checkout/return", state.config().public_url),
        cancel_url: format!("{}/plans?notice=cancelled", state.config().public_url),
    };
    let session = state.processor().create_checkout_session(req).await?;
    let sub = state.store().create_subscription(&user.id, plan.code, &session.id)?;
    state.store().audit(Some(&user.id), "checkout.started", Some(&format!("plan {} subscription {}", plan.code, sub.id)))?;
    Ok(session.url)
}

/// `GET /checkout/{plan}` (logged in) — a confirmation page: plan name, placeholder price
/// and a "Continue to payment" button whose form is the CSRF'd POST below; nothing is created
/// on GET (QA2 F2). Anonymous visitors are sent to log in and come back here.
async fn checkout_get(State(state): State<AppState>, u: MaybeUser, Path(code): Path<i64>, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let plan = plan_or_404(&state, code)?;
    let Some(cu) = u.0 else { return Err(AppError::LoginRequired { next: format!("/checkout/{code}"), json: false }) };
    let subs = state.store().subscriptions_for_user(&cu.user.id)?;
    if subs.iter().any(|s| s.status == "active" && s.plan_code == plan.code) {
        return Ok(see_other("/account?notice=already"));
    }
    let c = page_content(&state, Some(&cu.user), q.preview.as_deref())?;
    Ok(page(crate::paystub::with_banner(&state, views::checkout_confirm_page(&c, &cu.user, cu.csrf(), &plan), false)))
}

/// `POST /checkout/{plan}` (CSRF) — pending subscription, processor session, 303 to the
/// processor's page.
async fn checkout_post(State(state): State<AppState>, user: CurrentUser, Path(code): Path<i64>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let plan = plan_or_404(&state, code)?;
    Ok(see_other(&start_checkout(&state, &user.user, &plan).await?))
}

/// Mark a subscription active and record the payment once; idempotent between the webhook
/// and the return path. Returns whether this call changed anything.
fn activate_subscription(state: &AppState, sub: &Subscription, session_id: &str, payment_ref: &str, amount_cents: i64, currency: &str, source: &str) -> Result<bool, AppError> {
    let changed = state.store().activate_subscription(&sub.id, payment_ref)?;
    let recorded = state.store().record_payment(&sub.id, session_id, payment_ref, amount_cents, currency, source)?;
    if changed {
        state.store().audit(Some(&sub.user_id), "subscription.activated", Some(&format!("plan {} via {source}", sub.plan_code)))?;
    }
    // A paid box plan stands for one order; both activation paths come through here.
    crate::shop::on_subscription_active(state, sub)?;
    Ok(changed || recorded)
}

#[derive(Debug, Deserialize)]
struct ReturnQuery {
    session_id: Option<String>,
}

/// `GET /checkout/return?session_id=` — retrieve the session; paid → active (idempotent
/// with the webhook) and 303 `/activate`; cancelled → 303 plans; open → a pending page.
async fn checkout_return(State(state): State<AppState>, user: CurrentUser, Query(q): Query<ReturnQuery>) -> Result<Response, AppError> {
    let session_id = q.session_id.unwrap_or_default();
    let sub = state.store().subscription_by_checkout(&session_id)?.filter(|s| s.user_id == user.user.id).ok_or(AppError::NotFound)?;
    let s = state.processor().retrieve(&session_id).await?;
    match s.status.as_str() {
        "paid" => {
            let payment_ref = s.payment_ref.clone().unwrap_or_else(|| "unknown".to_owned());
            activate_subscription(&state, &sub, &session_id, &payment_ref, i64::try_from(s.amount_cents).unwrap_or(0), &s.currency, "return")?;
            Ok(see_other("/activate"))
        }
        "cancelled" => {
            if sub.status == "pending_payment" {
                state.store().set_subscription_status(&sub.id, "cancelled")?;
            }
            Ok(see_other("/plans?notice=cancelled"))
        }
        other => {
            let c = page_content(&state, Some(&user.user), None)?;
            Ok(page_with(StatusCode::ACCEPTED, views::checkout_pending(&c, &user.user, user.csrf(), other)))
        }
    }
}

#[derive(Debug, Deserialize)]
struct WebhookBody {
    session_id: String,
    payment_ref: String,
    amount_cents: u64,
    currency: String,
    customer_ref: String,
    plan_code: u32,
}

/// `POST /webhooks/payments` — `X-MD-Signature` = hex HMAC-SHA3-256(secret, raw body),
/// constant-time; 401 otherwise. `checkout.session.completed` marks the subscription active
/// and records the payment; other types and unknown sessions are acknowledged and ignored.
async fn payments_webhook(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let secret = &state.config().payments_webhook_secret;
    let sig = headers.get("x-md-signature").and_then(|v| v.to_str().ok()).unwrap_or("");
    if secret.is_empty() || !crate::hmac::verify_hex(secret.as_bytes(), &body, sig) {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "error": "bad_signature", "message": "X-MD-Signature does not verify" }))).into_response();
    }
    let event_type = serde_json::from_slice::<Value>(&body).ok().and_then(|v| v.get("type").and_then(Value::as_str).map(str::to_owned));
    match event_type.as_deref() {
        Some("checkout.session.completed") => {}
        Some(_) => return (StatusCode::ACCEPTED, Json(json!({ "status": "ignored", "reason": "event type" }))).into_response(),
        None => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad_request", "message": "malformed event" }))).into_response(),
    }
    let Ok(ev) = serde_json::from_slice::<WebhookBody>(&body) else {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad_request", "message": "malformed event" }))).into_response();
    };
    let sub = match state.store().subscription_by_checkout(&ev.session_id) {
        Ok(Some(s)) => s,
        Ok(None) => return (StatusCode::ACCEPTED, Json(json!({ "status": "ignored", "reason": "unknown session" }))).into_response(),
        Err(e) => return AppError::from(e).into_response(),
    };
    if sub.user_id != ev.customer_ref || u32::try_from(sub.plan_code).ok() != Some(ev.plan_code) {
        return (StatusCode::CONFLICT, Json(json!({ "error": "mismatch", "message": "event does not match the subscription" }))).into_response();
    }
    match activate_subscription(&state, &sub, &ev.session_id, &ev.payment_ref, i64::try_from(ev.amount_cents).unwrap_or(0), &ev.currency, "webhook") {
        Ok(true) => Json(json!({ "status": "activated" })).into_response(),
        Ok(false) => Json(json!({ "status": "already_active" })).into_response(),
        Err(e) => e.into_response(),
    }
}

/// What stands between the user and a hosted container: no active subscription → the
/// plans; plan 1/2 only → the account ("your LocalDefender ships"); a live container → the
/// "already activated" page (no password). `Ok(Ok(plan0))` when provisioning may go ahead.
async fn activation_gate(state: &AppState, cu: &CurrentUser) -> Result<Result<Subscription, Response>, AppError> {
    let user = &cu.user;
    let subs = state.store().subscriptions_for_user(&user.id)?;
    if !subs.iter().any(|s| s.status == "active") {
        return Ok(Err(see_other("/plans?notice=no_subscription")));
    }
    let Some(plan0) = subs.into_iter().find(|s| s.status == "active" && s.plan_code == 0) else {
        // Plan 1/2 only: the box ships; nothing is hosted.
        return Ok(Err(see_other("/account?notice=ships")));
    };
    if let Some(existing) = state.store().live_container_for_user(&user.id)? {
        let c = page_content(state, Some(user), None)?;
        return Ok(Err(page(views::activate_page(&c, user, cu.csrf(), &existing, None, true))));
    }
    Ok(Ok(plan0))
}

/// `GET /activate` — a confirmation page with the "Create my hosted LocalDefender" button
/// (the CSRF'd POST below); nothing is created on GET (QA2 F2). Already activated → the
/// proxy settings without the password.
async fn activate_get(State(state): State<AppState>, user: CurrentUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    match activation_gate(&state, &user).await? {
        Err(resp) => Ok(resp),
        Ok(_) => {
            let c = page_content(&state, Some(&user.user), q.preview.as_deref())?;
            Ok(page(views::activate_confirm_page(&c, &user.user, user.csrf())))
        }
    }
}

/// `POST /activate` (CSRF) — R116: a container exists only after the subscription is
/// activated, plan 0 only. Calls hosting `POST /v1/customers {customer_ref: user id}`,
/// stores the container row (no password) and shows the proxy settings **once**.
async fn activate_post(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let plan0 = match activation_gate(&state, &user).await? {
        Err(resp) => return Ok(resp),
        Ok(p) => p,
    };
    let u = &user.user;
    let rec = match state.hosting().provision(&u.id).await {
        Ok(rec) => rec,
        // A full host is not an outage: the subscription stays active and un-activated.
        Err(HostingError::Status { status: 409 | 503, code }) if code == "at_capacity" || code == "no_ports" => {
            tracing::warn!(code = %code, "hosting is full; activation refused");
            state.store().audit(Some(&u.id), "activation.refused_capacity", None)?;
            let content = page_content(&state, Some(u), None)?;
            return Ok(page_with(StatusCode::SERVICE_UNAVAILABLE, views::activate_full_page(&content, u, user.csrf())));
        }
        Err(e) => return Err(e.into()),
    };
    let container = state.store().create_container(&u.id, &plan0.id, &rec.customer_id, &rec.status, &rec.proxy.host, rec.proxy.port, &rec.proxy.username)?;
    state.store().set_onboarding_step(&u.id, 1)?;
    state.store().audit(Some(&u.id), "container.provisioned", Some(&format!("hosting customer {}", rec.customer_id)))?;
    state.store().audit(Some(&u.id), "proxy_password.shown", Some("activation page"))?;
    let content = page_content(&state, Some(u), None)?;
    Ok(page(views::activate_page(&content, u, user.csrf(), &container, rec.proxy.password.as_deref(), false)))
}

// ---------------------------------------------------------------------------
// Container helpers
// ---------------------------------------------------------------------------

/// The user's live container, refreshed from hosting (status persisted); `Ok(None)` when
/// there is none. A hosting failure keeps the stored status.
async fn refreshed_container(state: &AppState, user: &User) -> Result<Option<Container>, AppError> {
    let Some(mut c) = state.store().live_container_for_user(&user.id)? else { return Ok(None) };
    match state.hosting().status(&c.hosting_customer_id, false).await {
        Ok(rec) => {
            if rec.status != c.status {
                state.store().update_container_status(&c.id, &rec.status)?;
                c.status = rec.status;
            }
        }
        Err(e) => tracing::warn!(error = %e, "container status refresh failed; keeping the stored status"),
    }
    Ok(Some(c))
}

/// Where to send a user who has no live container.
async fn no_container_redirect(state: &AppState, user: &User) -> Result<Response, AppError> {
    Ok(see_other(&home_for(state, user).await?))
}

/// A management GET through hosting; `None` when the box did not answer 200.
async fn mgmt_get(state: &AppState, customer_id: &str, path: &str) -> Option<Value> {
    match state.hosting().mgmt(customer_id, Method::GET, path, None).await {
        Ok(r) if r.ok() => Some(r.body),
        Ok(r) => {
            tracing::warn!(status = r.status, path, "box refused");
            None
        }
        Err(e) => {
            tracing::warn!(error = %e, path, "box unreachable");
            None
        }
    }
}

/// A management call that must succeed; the box's refusal becomes a 409/502 page without
/// its wording.
async fn mgmt_must(state: &AppState, customer_id: &str, method: Method, path: &str, body: Option<Value>) -> Result<Value, AppError> {
    let r = state.hosting().mgmt(customer_id, method, path, body).await?;
    if r.ok() {
        Ok(r.body)
    } else if (400..500).contains(&r.status) {
        Err(AppError::Conflict(format!("the container refused that action (status {})", r.status)))
    } else {
        Err(AppError::Hosting(HostingError::Status { status: r.status, code: "mgmt".to_owned() }))
    }
}

// ---------------------------------------------------------------------------
// Onboarding
// ---------------------------------------------------------------------------

pub(crate) async fn verify_state(state: &AppState, customer_id: &str) -> VerifyState {
    let notices = mgmt_get(state, customer_id, "v1/notices").await;
    let summary = mgmt_get(state, customer_id, "v1/orecart/summary").await;
    let reachable = notices.is_some() || summary.is_some();
    let mut classes = std::collections::BTreeSet::new();
    if let Some(Value::Array(items)) = &notices {
        for n in items {
            if let Some(c) = n.get("class").and_then(Value::as_str) {
                classes.insert(c.to_owned());
            }
        }
    }
    if let Some(Value::Object(map)) = &summary {
        for k in map.keys() {
            classes.insert(k.clone());
        }
    }
    VerifyState { reachable, classes: classes.len() }
}

/// `GET /onboarding` — the current step.
async fn onboarding(State(state): State<AppState>, user: CurrentUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let Some(c) = refreshed_container(&state, &user.user).await? else { return no_container_redirect(&state, &user.user).await };
    let step = state.store().onboarding_step(&user.user.id)?;
    if step > 3 {
        return Ok(see_other("/app"));
    }
    let verify = if step == 2 { Some(verify_state(&state, &c.hosting_customer_id).await) } else { None };
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    Ok(page(views::onboarding_page(&content, &user.user, user.csrf(), step, &c, None, verify)))
}

/// `GET /onboarding/verify` — the step-2 fragment (htmx polling).
async fn onboarding_verify(State(state): State<AppState>, user: CurrentUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else { return Err(AppError::NotFound) };
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    Ok(page(views::verify_fragment(&content, verify_state(&state, &c.hosting_customer_id).await)))
}

/// `POST /onboarding/next` (CSRF) — advance; after step 3 the dashboard.
async fn onboarding_next(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    if state.store().live_container_for_user(&user.user.id)?.is_none() {
        return no_container_redirect(&state, &user.user).await;
    }
    let step = state.store().onboarding_step(&user.user.id)?;
    let next = (step + 1).min(4);
    state.store().set_onboarding_step(&user.user.id, next)?;
    if next >= 4 {
        state.store().audit(Some(&user.user.id), "onboarding.completed", None)?;
        Ok(see_other("/app"))
    } else {
        Ok(see_other("/onboarding"))
    }
}

/// `POST /onboarding/reveal` (CSRF) — hosting `GET …?reveal=true`; the password shown once
/// more on step 1, audited `proxy_password.revealed`.
async fn onboarding_reveal(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else { return no_container_redirect(&state, &user.user).await };
    let rec = state.hosting().status(&c.hosting_customer_id, true).await?;
    state.store().audit(Some(&user.user.id), "proxy_password.revealed", Some("onboarding step 1"))?;
    state.store().set_onboarding_step(&user.user.id, 1)?;
    let content = page_content(&state, Some(&user.user), None)?;
    Ok(page(views::onboarding_page(&content, &user.user, user.csrf(), 1, &c, rec.proxy.password.as_deref(), None)))
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

/// `GET /app` — the dashboard once the container is healthy; a waiting page before.
async fn dashboard(State(state): State<AppState>, user: CurrentUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let Some(c) = refreshed_container(&state, &user.user).await? else { return no_container_redirect(&state, &user.user).await };
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    if c.status != "healthy" {
        return Ok(page(views::dashboard_waiting(&content, &user.user, user.csrf(), &c.status)));
    }
    let id = c.hosting_customer_id.as_str();
    let data = DashboardData {
        switchboard: mgmt_get(&state, id, "v1/switchboard").await,
        notices: mgmt_get(&state, id, "v1/notices").await,
        activity: mgmt_get(&state, id, "v1/activity?limit=20").await,
        tracker: mgmt_get(&state, id, "v1/education/tracker-view").await,
        lessons: mgmt_get(&state, id, "v1/education/lessons").await,
        site: crate::site::site_link(&state, &c).await,
    };
    Ok(page(views::dashboard_page(&content, &user.user, user.csrf(), &c, &data)))
}

async fn container_or_redirect(state: &AppState, user: &User) -> Result<Result<Container, Response>, AppError> {
    match state.store().live_container_for_user(&user.id)? {
        Some(c) => Ok(Ok(c)),
        None => Ok(Err(no_container_redirect(state, user).await?)),
    }
}

#[derive(Debug, Deserialize)]
struct SwitchForm {
    #[serde(default)]
    csrf: Option<String>,
    switch: String,
    value: String,
}

/// `POST /app/switch/{class}` (CSRF) `switch=egress|capture&value=on|off` → hosting mgmt
/// `PUT /v1/switchboard/{class}` `{ "<switch>": bool }` → 303 `/app`.
async fn switch_toggle(State(state): State<AppState>, user: CurrentUser, Path(class): Path<String>, Form(f): Form<SwitchForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = match container_or_redirect(&state, &user.user).await? {
        Ok(c) => c,
        Err(r) => return Ok(r),
    };
    let gate = match f.switch.as_str() {
        "egress" => "egress",
        "capture" => "capture",
        _ => return Err(AppError::BadRequest("the switch must be egress or capture (refine_and_sell is pinned off at Tier 0, R1)".to_owned())),
    };
    let on = match f.value.as_str() {
        "on" | "true" => true,
        "off" | "false" => false,
        _ => return Err(AppError::BadRequest("the value must be on or off".to_owned())),
    };
    if class.is_empty() || class.len() > 253 || class.contains('/') {
        return Err(AppError::BadRequest("bad class name".to_owned()));
    }
    mgmt_must(&state, &c.hosting_customer_id, Method::PUT, &format!("v1/switchboard/{class}"), Some(json!({ gate: on }))).await?;
    state.store().audit(Some(&user.user.id), "switch.changed", Some(&format!("{class} {gate} {}", if on { "on" } else { "off" })))?;
    Ok(see_other("/app"))
}

/// `POST /app/notices/{id}/{action}` (CSRF) → mgmt `POST /v1/notices/{id}/{action}` → 303 `/app`.
async fn notice_action(State(state): State<AppState>, user: CurrentUser, Path((id, action)): Path<(String, String)>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = match container_or_redirect(&state, &user.user).await? {
        Ok(c) => c,
        Err(r) => return Ok(r),
    };
    if !matches!(action.as_str(), "enable_egress" | "enable_capture") || id.contains('/') {
        return Err(AppError::BadRequest("unknown notice action".to_owned()));
    }
    mgmt_must(&state, &c.hosting_customer_id, Method::POST, &format!("v1/notices/{id}/{action}"), None).await?;
    state.store().audit(Some(&user.user.id), "notice.actioned", Some(&action))?;
    Ok(see_other("/app"))
}

/// `POST /app/activity/{seq}/undo` (CSRF) → mgmt `POST /v1/activity/{seq}/undo` → 303 `/app`.
async fn undo(State(state): State<AppState>, user: CurrentUser, Path(seq): Path<u64>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = match container_or_redirect(&state, &user.user).await? {
        Ok(c) => c,
        Err(r) => return Ok(r),
    };
    mgmt_must(&state, &c.hosting_customer_id, Method::POST, &format!("v1/activity/{seq}/undo"), None).await?;
    state.store().audit(Some(&user.user.id), "undo", Some(&seq.to_string()))?;
    Ok(see_other("/app"))
}

#[derive(Debug, Deserialize)]
struct AskForm {
    #[serde(default)]
    csrf: Option<String>,
    question: String,
}

/// `POST /app/ask` (CSRF) → mgmt `POST /v1/education/ask` → the answer page.
async fn ask(State(state): State<AppState>, user: CurrentUser, Form(f): Form<AskForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = match container_or_redirect(&state, &user.user).await? {
        Ok(c) => c,
        Err(r) => return Ok(r),
    };
    let question = f.question.trim();
    if question.is_empty() || question.len() > 4000 {
        return Err(AppError::BadRequest("ask a question of at most 4000 characters".to_owned()));
    }
    let answer = mgmt_must(&state, &c.hosting_customer_id, Method::POST, "v1/education/ask", Some(json!({ "question": question }))).await?;
    let content = page_content(&state, Some(&user.user), None)?;
    Ok(page(views::ask_page(&content, &user.user, user.csrf(), question, &answer)))
}

// ---------------------------------------------------------------------------
// Account, upgrade, migration
// ---------------------------------------------------------------------------

/// Render `/account` with the given status, notice and change-password error.
async fn render_account(state: &AppState, user: &CurrentUser, status: StatusCode, notice: Option<&str>, preview: Option<&str>, password_error: Option<&str>) -> Result<Response, AppError> {
    let u = &user.user;
    let plans = state.store().list_plans()?;
    let subscriptions = state.store().subscriptions_for_user(&u.id)?;
    let live = refreshed_container(state, u).await?;
    let containers = state.store().containers_for_user(&u.id)?;
    let audit = state.store().audit_for_user(&u.id, 50)?;
    let has_active_box_plan = subscriptions.iter().any(|s| s.status == "active" && s.plan_code != 0);
    let has_active_plan0 = subscriptions.iter().any(|s| s.status == "active" && s.plan_code == 0);
    let order = state.store().latest_order_for_user(&u.id)?;
    let view = AccountView {
        plans: &plans,
        subscriptions: &subscriptions,
        live_container: live.as_ref(),
        containers: &containers,
        audit: &audit,
        notice,
        can_upgrade: !has_active_box_plan,
        can_migrate: has_active_box_plan && live.as_ref().is_some_and(|c| c.status != "purged"),
        has_active_plan0,
        has_live_container: live.is_some(),
        password_error,
        order: order.as_ref(),
    };
    let content = page_content(state, Some(u), preview)?;
    Ok(page_with(status, views::account_page(&content, u, user.csrf(), &view)))
}

/// `GET /account`.
async fn account(State(state): State<AppState>, user: CurrentUser, Query(q): Query<NoticeQuery>) -> Result<Response, AppError> {
    render_account(&state, &user, StatusCode::OK, q.notice.as_deref(), q.preview.as_deref(), None).await
}

/// The change-password form. Never `Debug`: it holds passwords.
#[derive(Deserialize)]
struct PasswordForm {
    #[serde(default)]
    csrf: Option<String>,
    #[serde(default)]
    current_password: String,
    #[serde(default)]
    new_password: String,
    #[serde(default)]
    repeat_password: String,
}

/// `POST /account/password` (CSRF) — verify the current password, store the new hash, sign
/// every other session out, audit `password.changed`; mistakes are inline (422).
async fn change_password(State(state): State<AppState>, user: CurrentUser, Form(f): Form<PasswordForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let fail = |msg: &'static str| render_account(&state, &user, StatusCode::UNPROCESSABLE_ENTITY, None, None, Some(msg));
    if !auth::verify_password(state.hasher(), &f.current_password, &user.user.password_hash) {
        return fail("The current password is not right.").await;
    }
    if !auth::password_ok(&f.new_password) {
        return fail("The new password must be at least 12 characters.").await;
    }
    if f.new_password != f.repeat_password {
        return fail("The two new passwords do not match.").await;
    }
    if f.new_password == f.current_password {
        return fail("The new password must be different from the current one.").await;
    }
    let hash = auth::hash_password(state.hasher(), &f.new_password)?;
    state.store().set_password_hash(&user.user.id, &hash)?;
    let others = state.store().delete_other_sessions(&user.user.id, &user.session.id)?;
    state.store().audit(Some(&user.user.id), "password.changed", Some(&format!("{others} other session(s) signed out")))?;
    Ok(see_other("/account?notice=password_changed"))
}

fn migration_allowed(state: &AppState, user: &User) -> Result<Container, AppError> {
    let subs = state.store().subscriptions_for_user(&user.id)?;
    if !subs.iter().any(|s| s.status == "active" && s.plan_code != 0) {
        return Err(AppError::Conflict("migration needs an active LocalDefender subscription (plan 1 or 2)".to_owned()));
    }
    state.store().live_container_for_user(&user.id)?.ok_or_else(|| AppError::Conflict("there is no hosted container to migrate".to_owned()))
}

/// `POST /account/migrate/export` (CSRF) → hosting export → the migration key shown
/// **once** with the bundle download (A-15); with `Accept: application/json` the export
/// JSON is returned without its `verification` member (the check code must come from the box;
/// the portal keeps its hash). The portal stores neither the key nor the bundle; the audit
/// row carries only the bundle id and size.
async fn migrate_export(State(state): State<AppState>, user: CurrentUser, headers: HeaderMap, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = migration_allowed(&state, &user.user)?;
    let mut export = state.hosting().export(&c.hosting_customer_id).await?;
    // The check code is kept as a hash and never shown here: it must come from the LocalDefender.
    let verification = crate::verify::strip(&mut export);
    let bundle_id = export.get("bundle_id").and_then(Value::as_str).unwrap_or("?");
    let size = export.get("size_bytes").and_then(Value::as_u64).unwrap_or(0);
    crate::verify::record_export(state.store(), &user.user, &c, bundle_id, verification.as_ref())?;
    state.store().audit(Some(&user.user.id), "migration.exported", Some(&format!("bundle {bundle_id}, {size} bytes; key shown once")))?;
    let wants_json = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|a| a.contains("application/json"));
    if wants_json {
        return Ok(Json(export).into_response());
    }
    let content = page_content(&state, Some(&user.user), None)?;
    Ok(page(views::export_page(&content, &user.user, user.csrf(), &export)))
}

/// `POST /account/migrate/confirm` (CSRF) → hosting purge (audited `hosting.purge` on the
/// box, R5) → container `purged`, plan-0 subscription `migrated` → 303 `/account`.
async fn migrate_confirm(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let c = migration_allowed(&state, &user.user)?;
    let outcome = state.hosting().purge(&c.hosting_customer_id).await?;
    state.store().mark_container_purged(&c.id, &outcome.purged_at)?;
    for s in state.store().subscriptions_for_user(&user.user.id)? {
        if s.status == "active" && s.plan_code == 0 {
            state.store().set_subscription_status(&s.id, "migrated")?;
        }
    }
    state.store().audit(Some(&user.user.id), "hosting.purge", Some(&format!("hosted copy purged at {} (audited on the box)", outcome.purged_at)))?;
    state.store().audit(Some(&user.user.id), "migration.confirmed", None)?;
    Ok(see_other("/account?notice=migrated"))
}

// ---------------------------------------------------------------------------
// Admin, API, health
// ---------------------------------------------------------------------------

/// `GET /admin` (role admin; 403 otherwise).
async fn admin(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    if !user.user.is_admin() {
        return Err(AppError::Forbidden("admin only"));
    }
    let users = state.store().list_users()?;
    let subs = state.store().list_subscriptions()?;
    let containers = state.store().list_containers()?;
    let orders = state.store().list_orders()?;
    let plans = state.store().list_plans()?;
    let markup = views::admin_page(&user.user, user.csrf(), &users, &subs, &containers, crate::shop::admin_orders_panel(user.csrf(), &orders, &plans), state.config().signup_mode);
    Ok(page(crate::paystub::with_banner(&state, markup, true)))
}

/// Grant or revoke the content-editor capability (CSRF, administrators only, audited).
fn set_content_editor(state: &AppState, admin: &CurrentUser, csrf: Option<&str>, target_id: &str, on: bool) -> Result<Response, AppError> {
    admin.check_csrf(csrf)?;
    if !admin.user.is_admin() {
        return Err(AppError::Forbidden("admin only"));
    }
    let target = state.store().user_by_id(target_id)?.ok_or(AppError::NotFound)?;
    if target.is_admin() {
        return Err(AppError::Conflict("administrators can already edit content".to_owned()));
    }
    state.store().set_content_editor(&target.id, on, &admin.user.id)?;
    state.store().audit(Some(&admin.user.id), if on { "content_editor.granted" } else { "content_editor.revoked" }, Some(&target.email))?;
    Ok(see_other("/admin"))
}

/// `POST /admin/users/{id}/content-editor/grant` (CSRF, admin only).
async fn content_editor_grant(State(state): State<AppState>, user: CurrentUser, Path(id): Path<String>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    set_content_editor(&state, &user, f.csrf.as_deref(), &id, true)
}

/// `POST /admin/users/{id}/content-editor/revoke` (CSRF, admin only).
async fn content_editor_revoke(State(state): State<AppState>, user: CurrentUser, Path(id): Path<String>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    set_content_editor(&state, &user, f.csrf.as_deref(), &id, false)
}

#[derive(Debug, Deserialize)]
struct RevealQuery {
    reveal: Option<bool>,
}

/// `GET /api/me/container[?reveal=true]` (session cookie) → `{ status, proxy: { host, port,
/// username[, password] } }`; the password only with `reveal=true`, audited.
async fn api_me_container(State(state): State<AppState>, user: CurrentUser, Query(q): Query<RevealQuery>) -> Result<Response, AppError> {
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else {
        return Ok((StatusCode::NOT_FOUND, Json(json!({ "error": "no_container", "message": "no hosted container" }))).into_response());
    };
    let reveal = q.reveal.unwrap_or(false);
    let rec = state.hosting().status(&c.hosting_customer_id, reveal).await?;
    if rec.status != c.status {
        state.store().update_container_status(&c.id, &rec.status)?;
    }
    let mut proxy = json!({ "host": c.proxy_host, "port": c.proxy_port, "username": c.proxy_username });
    if reveal {
        state.store().audit(Some(&user.user.id), "proxy_password.revealed", Some("api/me/container"))?;
        proxy["password"] = json!(rec.proxy.password);
    }
    Ok(Json(json!({ "status": rec.status, "proxy": proxy, "hosting_customer_id": c.hosting_customer_id })).into_response())
}

/// `GET /healthz` → `{"status":"ok","service":"md-portal","version":"<crate version>"}`.
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": SERVICE_NAME, "version": env!("CARGO_PKG_VERSION") }))
}

/// The portal router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(landing))
        .route("/plans", get(plans))
        .route("/learn", get(learn))
        .route("/setup", get(setup))
        .route("/setup/reveal", post(setup_reveal))
        .route("/signup", get(signup_form).post(signup))
        .route("/login", get(login_form).post(login))
        .route("/logout", post(logout))
        .route("/checkout/return", get(checkout_return))
        .route("/checkout/{plan}", get(checkout_get).post(checkout_post))
        .route("/webhooks/payments", post(payments_webhook))
        .route("/activate", get(activate_get).post(activate_post))
        .route("/onboarding", get(onboarding))
        .route("/onboarding/verify", get(onboarding_verify))
        .route("/onboarding/next", post(onboarding_next))
        .route("/onboarding/reveal", post(onboarding_reveal))
        .route("/app", get(dashboard))
        .route("/app/switch/{class}", post(switch_toggle))
        .route("/app/notices/{id}/{action}", post(notice_action))
        .route("/app/activity/{seq}/undo", post(undo))
        .route("/app/ask", post(ask))
        .route("/account", get(account))
        .route("/account/password", post(change_password))
        .route("/account/migrate/export", post(migrate_export))
        .route("/account/migrate/confirm", post(migrate_confirm))
        .route("/admin", get(admin))
        .route("/admin/users/{id}/content-editor/grant", post(content_editor_grant))
        .route("/admin/users/{id}/content-editor/revoke", post(content_editor_revoke))
        .route("/api/me/container", get(api_me_container))
        .route("/healthz", get(healthz))
        .merge(content::routes())
        .merge(crate::private::routes())
        .merge(crate::site::routes())
        .merge(crate::data::routes())
        .merge(crate::shop::routes())
        .merge(crate::paystub::routes())
        .merge(crate::verify::routes())
        .layer(axum::extract::DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}
