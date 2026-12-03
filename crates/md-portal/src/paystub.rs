//! Test payments: a payment mode that needs no external payment service
//! (`MD_PAYMENTS_MODE=stub`), so the product can be run and tried before a real processor
//! exists.
//!
//! * [`StubProcessor`] implements [`Processor`] over the portal's own database (table
//!   `stub_payments`, migration 5). `create_checkout_session` stores an `open` session and
//!   points the browser at `{MD_PUBLIC_URL}/pay/test/{id}`; `retrieve` reports its state in the
//!   shape of the simulator's answer, so `checkout_return` and `activate_subscription` run
//!   unchanged (subscriptions, payment rows, LocalDefender orders and audit rows are exactly
//!   those of a simulator payment).
//! * [`routes`] adds the three pages: `GET /pay/test/{id}`, `POST /pay/test/{id}/pay` and
//!   `POST /pay/test/{id}/cancel`. They answer 404 unless the mode is `stub`; they need a login
//!   and only the account the session was created for may see or finish it.
//! * [`with_banner`] puts "Test payments are on: no money moves." on the pages that lead to
//!   payment. In `sim` mode it returns the page untouched.
//!
//! The stub never sees card data (there are no card fields). The plan and the amount come from
//! the stored session, never from the form. Session ids are 32 random bytes in hex.
//!
//! The `payments.source` column only allows `webhook` and `return` (migration 1 is not
//! altered), so a stub payment is recorded with source `return` and a payment reference that
//! starts with `stub_` (see [`payment_ref`]).

use crate::adapters::{BoxFuture, CheckoutRequest, CheckoutSession, CheckoutSessionState, Processor, ProcessorError};
use crate::error::AppError;
use crate::handlers::{page_content, CurrentUser, MaybeUser};
use crate::store::{Store, StoreError};
use crate::views::layout;
use crate::{AppState, PaymentsMode};
use axum::extract::{FromRequest, Path, Request, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use maud::{html, Markup};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::sync::OnceLock;

/// The banner sentence of every page that leads to a test payment.
pub const BANNER: &str = "Test payments are on: no money moves.";
/// The notice on the test-payment page.
pub const NOTICE: &str = "This is a test payment. No money moves and no card is needed.";

/// The payment reference of a stub session: `stub_` and the first 12 characters of its id.
pub fn payment_ref(id: &str) -> String {
    format!("stub_{}", id.chars().take(12).collect::<String>())
}

/// The processor of `MD_PAYMENTS_MODE=stub`: sessions live in the portal database.
#[derive(Debug)]
pub struct StubProcessor {
    public_url: String,
    store: OnceLock<Store>,
}

impl StubProcessor {
    /// New stub; it gets its database from [`Processor::bind`] when the state is built.
    pub fn new(public_url: &str) -> Self {
        Self { public_url: public_url.trim_end_matches('/').to_owned(), store: OnceLock::new() }
    }
}

/// One stored session.
#[derive(Debug, Clone)]
struct Session {
    id: String,
    user_ref: String,
    plan_code: i64,
    amount_cents: i64,
    currency: String,
    status: String,
    success_url: String,
    cancel_url: String,
}

const COLS: &str = "id, user_ref, plan_code, amount_cents, currency, status, success_url, cancel_url";

fn session_from_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Session> {
    Ok(Session { id: r.get(0)?, user_ref: r.get(1)?, plan_code: r.get(2)?, amount_cents: r.get(3)?, currency: r.get(4)?, status: r.get(5)?, success_url: r.get(6)?, cancel_url: r.get(7)? })
}

fn find(store: &Store, id: &str) -> Result<Option<Session>, StoreError> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(None);
    }
    let conn = store.conn()?;
    Ok(conn.query_row(&format!("SELECT {COLS} FROM stub_payments WHERE id = ?1"), params![id], session_from_row).optional()?)
}

/// `open` → `to` (with `completed_at`); `Ok(false)` when the session was not open.
fn complete(store: &Store, id: &str, to: &str) -> Result<bool, StoreError> {
    let conn = store.conn()?;
    let n = conn.execute("UPDATE stub_payments SET status = ?1, completed_at = ?2 WHERE id = ?3 AND status = 'open'", params![to, md_core::time::now_rfc3339(), id])?;
    Ok(n == 1)
}

impl Processor for StubProcessor {
    fn bind(&self, store: &Store) {
        // A second bind keeps the first store.
        let _ = self.store.set(store.clone());
    }

    fn create_checkout_session<'a>(&'a self, req: CheckoutRequest) -> BoxFuture<'a, Result<CheckoutSession, ProcessorError>> {
        Box::pin(async move {
            let store = self.store.get().ok_or(ProcessorError::Transport)?;
            let id = crate::auth::random_hex_32().map_err(|_| ProcessorError::Transport)?;
            let amount = i64::try_from(req.amount_cents).map_err(|_| ProcessorError::Shape)?;
            let conn = store.conn().map_err(|_| ProcessorError::Transport)?;
            conn.execute(
                "INSERT INTO stub_payments (id, user_ref, plan_code, amount_cents, currency, status, success_url, cancel_url, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'open', ?6, ?7, ?8)",
                params![id, req.customer_ref, i64::from(req.plan_code), amount, req.currency, req.success_url, req.cancel_url, md_core::time::now_rfc3339()],
            )
            .map_err(|_| ProcessorError::Transport)?;
            Ok(CheckoutSession { url: format!("{}/pay/test/{id}", self.public_url), id, status: "open".to_owned() })
        })
    }

    fn retrieve<'a>(&'a self, session_id: &'a str) -> BoxFuture<'a, Result<CheckoutSessionState, ProcessorError>> {
        Box::pin(async move {
            let store = self.store.get().ok_or(ProcessorError::Transport)?;
            let s = find(store, session_id).map_err(|_| ProcessorError::Transport)?.ok_or(ProcessorError::Status { status: 404, code: "not_found".to_owned() })?;
            Ok(CheckoutSessionState {
                payment_ref: (s.status == "paid").then(|| payment_ref(&s.id)),
                id: s.id,
                status: s.status,
                amount_cents: u64::try_from(s.amount_cents).unwrap_or(0),
                currency: s.currency,
                plan_code: u32::try_from(s.plan_code).unwrap_or(0),
                customer_ref: s.user_ref,
            })
        })
    }
}

// ---------------------------------------------------------------------------
// The banner
// ---------------------------------------------------------------------------

/// `page` with the test-payments banner right after `<main>` when the mode is `stub`; the page
/// itself, byte for byte, otherwise. `admin` adds the mode by name.
pub fn with_banner(state: &AppState, page: Markup, admin: bool) -> Markup {
    if state.config().payments_mode != PaymentsMode::Stub {
        return page;
    }
    let banner = html! {
        div.notice.testbanner {
            strong { (BANNER) }
            @if admin { " Payments mode: " code { (state.config().payments_mode.as_str()) } "." }
        }
    };
    let s = page.into_string();
    match s.find("<main>") {
        Some(i) => {
            let at = i + "<main>".len();
            maud::PreEscaped(format!("{}{}{}", &s[..at], banner.into_string(), &s[at..]))
        }
        None => maud::PreEscaped(s),
    }
}

// ---------------------------------------------------------------------------
// The pages
// ---------------------------------------------------------------------------

/// The routes of the test-payment pages; merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new().route("/pay/test/{id}", get(pay_get)).route("/pay/test/{id}/pay", post(pay_post)).route("/pay/test/{id}/cancel", post(cancel_post))
}

#[derive(Debug, Deserialize)]
struct StubForm {
    csrf: Option<String>,
}

/// 404 unless the mode is `stub`.
fn stub_only(state: &AppState) -> Result<(), AppError> {
    if state.config().payments_mode == PaymentsMode::Stub {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}

/// The logged-in user and the session they own; anything else is a login redirect or a 404.
fn owned(state: &AppState, u: MaybeUser, path: &str, id: &str) -> Result<(CurrentUser, Session), AppError> {
    let Some(cu) = u.0 else { return Err(AppError::LoginRequired { next: path.to_owned(), json: false }) };
    let s = find(state.store(), id)?.filter(|s| s.user_ref == cu.user.id).ok_or(AppError::NotFound)?;
    Ok((cu, s))
}

/// The success URL with the session id the return page needs.
fn success_target(s: &Session) -> String {
    let sep = if s.success_url.contains('?') { '&' } else { '?' };
    format!("{}{sep}session_id={}", s.success_url, s.id)
}

fn amount_label(s: &Session) -> String {
    format!("{}.{:02} {}", s.amount_cents / 100, s.amount_cents % 100, s.currency)
}

async fn pay_get(State(state): State<AppState>, u: MaybeUser, Path(id): Path<String>) -> Result<Response, AppError> {
    stub_only(&state)?;
    let (cu, s) = owned(&state, u, &format!("/pay/test/{id}"), &id)?;
    let plan = state.store().plan(s.plan_code)?.ok_or(AppError::NotFound)?;
    let c = page_content(&state, Some(&cu.user), None)?;
    let csrf = cu.csrf();
    let body = layout(
        "Test payment",
        Some(&cu.user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("PAYSTUB-TITLE")) }
            div.notice { strong { (NOTICE) } }
            p { (c.slot_line("PAYSTUB-INTRO")) }
            div.card {
                h3 { (plan.name) span.tag { "Tier " (plan.tier) } }
                div.price { (amount_label(&s)) @if plan.placeholder { span.tag { "placeholder price (Q118)" } } }
            }
            @match s.status.as_str() {
                "open" => {
                    p.muted { (c.slot_line("PAYSTUB-NEXT")) }
                    form.inline method="post" action=(format!("/pay/test/{}/pay", s.id)) {
                        input type="hidden" name="csrf" value=(csrf);
                        button.btn type="submit" { "Pay (test)" }
                    }
                    " "
                    form.inline method="post" action=(format!("/pay/test/{}/cancel", s.id)) {
                        input type="hidden" name="csrf" value=(csrf);
                        button.btn.secondary type="submit" { "Cancel" }
                    }
                }
                "paid" => {
                    p { "State: " strong { "paid" } " (test)." }
                    p { a.btn href=(format!("/checkout/return?session_id={}", s.id)) { "Continue" } }
                }
                _ => {
                    p { "State: " strong { "cancelled" } "." }
                    p { a href="/plans" { "Back to the plans" } }
                }
            }
        },
    );
    Ok(with_banner(&state, body, false).into_response())
}

async fn pay_post(State(state): State<AppState>, u: MaybeUser, Path(id): Path<String>, req: Request) -> Result<Response, AppError> {
    stub_only(&state)?;
    let (cu, s) = owned(&state, u, &format!("/pay/test/{id}/pay"), &id)?;
    let Form(f) = Form::<StubForm>::from_request(req, &state).await.map_err(|_| AppError::BadRequest("the form could not be read".to_owned()))?;
    cu.check_csrf(f.csrf.as_deref())?;
    if s.status == "cancelled" || (s.status == "open" && !complete(state.store(), &s.id, "paid")? && find(state.store(), &s.id)?.is_some_and(|n| n.status == "cancelled")) {
        return Err(AppError::Conflict("this test payment was cancelled".to_owned()));
    }
    Ok(Redirect::to(&success_target(&s)).into_response())
}

async fn cancel_post(State(state): State<AppState>, u: MaybeUser, Path(id): Path<String>, req: Request) -> Result<Response, AppError> {
    stub_only(&state)?;
    let (cu, s) = owned(&state, u, &format!("/pay/test/{id}/cancel"), &id)?;
    let Form(f) = Form::<StubForm>::from_request(req, &state).await.map_err(|_| AppError::BadRequest("the form could not be read".to_owned()))?;
    cu.check_csrf(f.csrf.as_deref())?;
    if s.status == "paid" || (s.status == "open" && !complete(state.store(), &s.id, "cancelled")? && find(state.store(), &s.id)?.is_some_and(|n| n.status == "paid")) {
        return Err(AppError::Conflict("this test payment was already paid".to_owned()));
    }
    Ok(Redirect::to(&s.cancel_url).into_response())
}
