//! The LocalDefender shop: the product page, the order, the order status and the guided
//! transfer (information architecture section 11.2, pages P18 to P21), plus the administrators'
//! part of fulfilment.
//!
//! * `GET /localdefender` (P18) — what the box is and the two models, for anyone;
//! * `GET/POST /order/{plan}` (P19) — the delivery address, then on to the existing
//!   `/checkout/{plan}`;
//! * `GET /account/order`, `POST /account/order/address` (P20) — the four-stage status and the
//!   address, editable while the order is `placed`;
//! * `GET /account/transfer` (P21) — one guided page around the existing export and purge
//!   actions, which are not changed;
//! * `GET /admin/orders/{id}`, `POST /admin/orders/{id}/ship`, `POST /admin/orders/{id}/deliver`.
//!
//! **A delivery address is personal data of the identified side.** It lives in the portal
//! database (table `orders`) and nowhere else: it is never sent to hosting, never reaches the
//! customer's container, never goes to the payment processor (the checkout request holds only
//! amount, currency, plan, the account id and two URLs), and it is never written to a log or to
//! an audit row (audit details name the order number only). The customer can read it back in
//! "My data"; administrators see the street only on the order page of `/admin/orders/{id}`.
//!
//! Order creation is tied to payment: when a box-plan subscription becomes `active`
//! ([`on_subscription_active`], called from both activation paths), the customer's `draft`
//! order for that plan becomes `placed`, or a `placed` order with empty delivery fields is made
//! for a customer who went straight through `/checkout/{plan}`. The store allows one order per
//! subscription, so the return page and the webhook cannot create two.

use crate::content::Content;
use crate::error::AppError;
use crate::handlers::{page_content, CurrentUser, MaybeUser};
use crate::store::{Address, Order, Plan, Subscription, User};
use crate::views::layout;
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use maud::{html, Markup};
use serde::Deserialize;

/// Styles of the shop pages, appended to the layout's stylesheet.
pub const CSS: &str = r#"
ol.strip{display:flex;gap:.5rem;list-style:none;padding:0;margin:1rem 0;flex-wrap:wrap}
ol.strip li{flex:1;min-width:8rem;padding:.6rem .8rem;border:1px solid var(--line);border-radius:8px;background:#fff;color:var(--muted)}
ol.strip li.done{background:#e8f5e9;border-color:#a5d6a7;color:var(--ok);font-weight:600}
ol.strip li.cur{border-color:var(--brand);color:var(--ink);font-weight:600;box-shadow:0 0 0 2px var(--brand) inset}
ol.xfer{list-style:none;padding:0;margin:0}ol.xfer li{margin-bottom:1rem}
ol.xfer h2{margin-top:0}ol.xfer .n{display:inline-flex;align-items:center;justify-content:center;width:2rem;height:2rem;border-radius:50%;background:var(--brand);color:#fff;margin-right:.5rem}
.need{border:2px solid var(--warn);background:var(--warnbg);border-radius:10px;padding:1rem 1.2rem;margin-bottom:1.2rem}.need h2{margin:0 0 .3rem;color:var(--warn)}
"#;

/// Longest value of a delivery field (postal code and country have their own limits).
const MAX_FIELD: usize = 120;
/// Longest tracking reference.
const MAX_TRACKING: usize = 64;

// ---------------------------------------------------------------------------
// Delivery address validation
// ---------------------------------------------------------------------------

/// The delivery form as posted. Every field is optional on the wire so that a missing one is a
/// validation message, not a 422 from the form extractor.
#[derive(Debug, Default, Deserialize)]
pub struct AddressForm {
    #[serde(default)]
    csrf: Option<String>,
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    line1: String,
    #[serde(default)]
    line2: String,
    #[serde(default)]
    city: String,
    #[serde(default)]
    region: String,
    #[serde(default)]
    postal_code: String,
    #[serde(default)]
    country: String,
    #[serde(default)]
    phone: String,
}

/// Messages by field name.
#[derive(Debug, Default)]
pub struct FieldErrors(Vec<(&'static str, String)>);

impl FieldErrors {
    fn get(&self, field: &str) -> Option<&str> {
        self.0.iter().find(|(f, _)| *f == field).map(|(_, m)| m.as_str())
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

fn check_text(errs: &mut FieldErrors, field: &'static str, value: &str, min: usize, max: usize) {
    let n = value.chars().count();
    if n == 0 && min > 0 {
        errs.0.push((field, "This is required.".to_owned()));
    } else if n > 0 && n < min {
        errs.0.push((field, format!("This is too short (at least {min} characters).")));
    } else if n > max {
        errs.0.push((field, format!("This is too long (at most {max} characters).")));
    } else if value.chars().any(char::is_control) {
        errs.0.push((field, "This must not contain control characters.".to_owned()));
    }
}

/// Trim and check a posted delivery form. The address is returned either way (trimmed) so the
/// page can keep what the customer typed.
pub fn validate(f: &AddressForm) -> (Address, FieldErrors) {
    let a = Address {
        full_name: f.full_name.trim().to_owned(),
        line1: f.line1.trim().to_owned(),
        line2: f.line2.trim().to_owned(),
        city: f.city.trim().to_owned(),
        region: f.region.trim().to_owned(),
        postal_code: f.postal_code.trim().to_owned(),
        country: f.country.trim().to_owned(),
        phone: f.phone.trim().to_owned(),
    };
    let mut e = FieldErrors::default();
    check_text(&mut e, "full_name", &a.full_name, 1, MAX_FIELD);
    check_text(&mut e, "line1", &a.line1, 1, MAX_FIELD);
    check_text(&mut e, "line2", &a.line2, 0, MAX_FIELD);
    check_text(&mut e, "city", &a.city, 1, MAX_FIELD);
    check_text(&mut e, "region", &a.region, 0, MAX_FIELD);
    check_text(&mut e, "postal_code", &a.postal_code, 2, 16);
    check_text(&mut e, "country", &a.country, 2, 60);
    if a.phone.chars().count() > 32 {
        e.0.push(("phone", "This is too long (at most 32 characters).".to_owned()));
    } else if !a.phone.chars().all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')')) {
        e.0.push(("phone", "Use only digits, spaces and + - ( ).".to_owned()));
    }
    (a, e)
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn see_other(to: &str) -> Response {
    Redirect::to(to).into_response()
}

#[derive(Debug, Deserialize)]
struct PreviewQuery {
    preview: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TransferQuery {
    preview: Option<String>,
    check: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CsrfForm {
    #[serde(default)]
    csrf: Option<String>,
}

fn plan_name(plans: &[Plan], code: i64) -> String {
    plans.iter().find(|p| p.code == code).map_or_else(|| format!("plan {code}"), |p| p.name.clone())
}

/// A plan summary without ruling tags such as `(R39)`: those are for the people who wrote the
/// rulings, not for customers.
pub(crate) fn plain_summary(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("(R") {
        let tail = &rest[i + 2..];
        let digits = tail.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 && tail[digits..].starts_with(')') {
            out.push_str(rest[..i].trim_end_matches(' '));
            rest = &tail[digits + 1..];
        } else {
            out.push_str(&rest[..i + 2]);
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

fn price_block(p: &Plan) -> Markup {
    html! {
        div.price { (p.price_label()) @if p.placeholder { span.tag { "placeholder price (Q118)" } } }
        @if p.code == 1 { p.muted { "+ 0.00 USD / month after purchase" } }
    }
}

/// The words of an order's status for the customer.
fn status_word(status: &str) -> &'static str {
    match status {
        "draft" => "Not paid yet",
        "placed" => "Ordered",
        "shipped" => "Shipped",
        "delivered" => "Delivered",
        "cancelled" => "Cancelled",
        _ => "Unknown",
    }
}

fn box_plan(code: i64) -> bool {
    matches!(code, 1 | 2)
}

/// Whether the user's hosted subscription has been migrated (the data moved onto the box).
fn data_moved(subs: &[Subscription]) -> bool {
    subs.iter().any(|s| s.plan_code == 0 && s.status == "migrated")
}

// ---------------------------------------------------------------------------
// Order creation on payment
// ---------------------------------------------------------------------------

/// Called from both activation paths (the return page and the webhook) after the payment was
/// recorded: a paid subscription of plan 1 or 2 stands for exactly one `placed` order. Safe to
/// call any number of times for the same subscription; the order is created once.
pub fn on_subscription_active(state: &AppState, sub: &Subscription) -> Result<(), AppError> {
    if !box_plan(sub.plan_code) {
        return Ok(());
    }
    // The row as it is now: only an `active` subscription is paid.
    let Some(fresh) = state.store().subscription(&sub.id)? else { return Ok(()) };
    if fresh.status != "active" {
        return Ok(());
    }
    if let Some(order) = state.store().place_order_for_subscription(&fresh)? {
        state.store().audit(Some(&order.user_id), "order.placed", Some(&format!("order {}, plan {}", order.id, order.plan_code)))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The form
// ---------------------------------------------------------------------------

fn field(label: &str, name: &'static str, value: &str, required: bool, autocomplete: &str, errs: &FieldErrors) -> Markup {
    html! {
        label for=(name) { (label) @if !required { span.muted { " (optional)" } } }
        input type="text" id=(name) name=(name) value=(value) autocomplete=(autocomplete) maxlength=(MAX_FIELD) required[required];
        @if let Some(m) = errs.get(name) { p.err { (m) } }
    }
}

fn address_form(action: &str, csrf: &str, a: &Address, errs: &FieldErrors, button: &str) -> Markup {
    html! {
        form method="post" action=(action) {
            input type="hidden" name="csrf" value=(csrf);
            @if !errs.is_empty() { p.err { "Please correct the " (errs.len()) " field(s) marked below." } }
            (field("Full name", "full_name", &a.full_name, true, "name", errs))
            (field("Address line 1", "line1", &a.line1, true, "address-line1", errs))
            (field("Address line 2", "line2", &a.line2, false, "address-line2", errs))
            (field("City", "city", &a.city, true, "address-level2", errs))
            (field("Region or state", "region", &a.region, false, "address-level1", errs))
            (field("Postal code", "postal_code", &a.postal_code, true, "postal-code", errs))
            (field("Country", "country", &a.country, true, "country-name", errs))
            (field("Phone, for the carrier", "phone", &a.phone, false, "tel", errs))
            p { button.btn type="submit" { (button) } }
        }
    }
}

fn address_list(a: &Address) -> Markup {
    html! {
        dl.kv {
            dt { "Name" } dd { (a.full_name) }
            dt { "Address" } dd { (a.line1) @if !a.line2.is_empty() { br; (a.line2) } }
            dt { "City" } dd { (a.city) }
            @if !a.region.is_empty() { dt { "Region" } dd { (a.region) } }
            dt { "Postal code" } dd { (a.postal_code) }
            dt { "Country" } dd { (a.country) }
            @if !a.phone.is_empty() { dt { "Phone" } dd { (a.phone) } }
        }
    }
}

// ---------------------------------------------------------------------------
// P18 The product page
// ---------------------------------------------------------------------------

fn product_page(c: &Content, user: Option<&User>, csrf: Option<&str>, models: &[Plan]) -> Markup {
    layout(
        "LocalDefender",
        user,
        csrf,
        html! {
            h1 { (c.slot_line("BOX-TITLE")) }
            p { (c.slot_inline("BOX-LEAD")) }
            div.cards {
                @for n in 1..=4 {
                    div.card {
                        h3 { (c.slot_line(&format!("BOX-BENEFIT-{n}-TITLE"))) }
                        p { (c.slot_inline(&format!("BOX-BENEFIT-{n}-BODY"))) }
                    }
                }
            }
            h2 { (c.slot_line("BOX-MODELS-TITLE")) }
            p { (c.slot_inline("BOX-MODELS-INTRO")) }
            div.cards {
                @for p in models {
                    div.card {
                        h3 { (p.name) span.tag { "Tier " (p.tier) } }
                        (price_block(p))
                        p { (plain_summary(&p.summary)) }
                        a.btn href=(format!("/order/{}", p.code)) { "Order" }
                    }
                }
            }
            h2 { (c.slot_line("BOX-TRANSFER-TITLE")) }
            p { (c.slot_inline("BOX-TRANSFER-BODY")) }
            h2 { (c.slot_line("BOX-PACKAGE-TITLE")) }
            (c.slot_rich("BOX-PACKAGE-BODY"))
        },
    )
}

/// `GET /localdefender` — anyone.
async fn product(State(state): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let (user, csrf) = match &u.0 {
        Some(cu) => (Some(&cu.user), Some(cu.csrf())),
        None => (None, None),
    };
    let models: Vec<Plan> = state.store().list_plans()?.into_iter().filter(|p| box_plan(p.code)).collect();
    let c = page_content(&state, user, q.preview.as_deref())?;
    Ok(product_page(&c, user, csrf, &models).into_response())
}

// ---------------------------------------------------------------------------
// P19 The order page
// ---------------------------------------------------------------------------

fn order_page(c: &Content, user: &User, csrf: &str, plan: &Plan, a: &Address, errs: &FieldErrors) -> Markup {
    layout(
        "Order",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("ORDER-TITLE")) }
            p { (c.slot_inline("ORDER-INTRO")) }
            div.panel {
                h3 { (plan.name) span.tag { "Tier " (plan.tier) } }
                (price_block(plan))
            }
            h2 { (c.slot_line("ORDER-ADDRESS-TITLE")) }
            div.panel { (address_form(&format!("/order/{}", plan.code), csrf, a, errs, "Continue to payment")) }
            p { (c.slot_inline("ORDER-NEXT-EXPLAIN")) }
        },
    )
}

/// The plan of an order URL: only 1 and 2 are boxes.
fn box_plan_or_404(state: &AppState, code: i64) -> Result<Plan, AppError> {
    if !box_plan(code) {
        return Err(AppError::NotFound);
    }
    state.store().plan(code)?.ok_or(AppError::NotFound)
}

fn has_active_plan(state: &AppState, user: &User, code: i64) -> Result<bool, AppError> {
    Ok(state.store().subscriptions_for_user(&user.id)?.iter().any(|s| s.status == "active" && s.plan_code == code))
}

/// `GET /order/{plan}` (logged in; a visitor is sent to log in and comes back).
async fn order_get(State(state): State<AppState>, u: MaybeUser, Path(code): Path<i64>, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let plan = box_plan_or_404(&state, code)?;
    let Some(cu) = u.0 else { return Err(AppError::LoginRequired { next: format!("/order/{code}"), json: false }) };
    if has_active_plan(&state, &cu.user, code)? {
        return Ok(see_other("/account/order"));
    }
    let draft = state.store().draft_order(&cu.user.id, code)?.map(|o| o.address).unwrap_or_default();
    let c = page_content(&state, Some(&cu.user), q.preview.as_deref())?;
    Ok(order_page(&c, &cu.user, cu.csrf(), &plan, &draft, &FieldErrors::default()).into_response())
}

/// `POST /order/{plan}` (CSRF) — validate, keep the draft order, on to the existing checkout.
async fn order_post(State(state): State<AppState>, user: CurrentUser, Path(code): Path<i64>, Form(f): Form<AddressForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let plan = box_plan_or_404(&state, code)?;
    if has_active_plan(&state, &user.user, code)? {
        return Ok(see_other("/account/order"));
    }
    let (address, errs) = validate(&f);
    if !errs.is_empty() {
        let c = page_content(&state, Some(&user.user), None)?;
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, order_page(&c, &user.user, user.csrf(), &plan, &address, &errs)).into_response());
    }
    state.store().upsert_draft_order(&user.user.id, code, &address)?;
    Ok(see_other(&format!("/checkout/{code}")))
}

// ---------------------------------------------------------------------------
// P20 The order status
// ---------------------------------------------------------------------------

fn strip(order: &Order, moved: bool) -> Markup {
    let ordered = matches!(order.status.as_str(), "placed" | "shipped" | "delivered");
    let shipped = matches!(order.status.as_str(), "shipped" | "delivered");
    let delivered = order.status == "delivered";
    let done = [ordered, shipped, delivered, moved];
    let current = done.iter().position(|d| !d);
    let names = ["Ordered", "Shipped", "Delivered", "Data moved"];
    html! {
        ol.strip {
            @for (i, name) in names.iter().enumerate() {
                li class=(if done[i] { "done" } else if order.status != "cancelled" && current == Some(i) { "cur" } else { "" }) {
                    (i + 1) ". " (name) @if done[i] { " (done)" }
                }
            }
        }
    }
}

struct StatusView<'a> {
    order: &'a Order,
    moved: bool,
    /// The address form as the customer last filled it, with its messages.
    form: Option<(&'a Address, &'a FieldErrors)>,
}

fn status_page(c: &Content, user: &User, csrf: &str, v: &StatusView<'_>) -> Markup {
    let o = v.order;
    let sentence = match (o.status.as_str(), v.moved) {
        ("placed", _) => Some(c.slot_inline("ORDERSTATUS-PLACED")),
        ("shipped", _) => Some(c.slot_inline("ORDERSTATUS-SHIPPED")),
        ("delivered", true) => Some(c.slot_inline("ORDERSTATUS-MOVED")),
        ("delivered", false) => Some(c.slot_inline("ORDERSTATUS-DELIVERED")),
        _ => None,
    };
    let (shown, errs) = v.form.unwrap_or((&o.address, &NO_ERRORS));
    layout(
        "Your LocalDefender order",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("ORDERSTATUS-TITLE")) }
            @if o.status == "placed" && !o.address.is_complete() {
                div.need {
                    h2 { "We need your delivery address" }
                    p { "We cannot ship your LocalDefender until the form below is filled in." }
                }
            }
            (strip(o, v.moved))
            @if let Some(s) = sentence { p { (s) } } @else { p { "This order was cancelled." } }
            p.muted { "Order " (o.id) " · " (status_word(&o.status)) @if let Some(t) = &o.placed_at { " · ordered " (t) } }
            @if matches!(o.status.as_str(), "shipped" | "delivered") {
                div.panel {
                    h2 { (c.slot_line("ORDERSTATUS-ARRIVES-TITLE")) }
                    p { (c.slot_inline("ORDERSTATUS-ARRIVES-BODY")) }
                    p { a.btn href="/account/transfer" { "Move my data to my LocalDefender" } }
                }
            }
            div.panel {
                h2 { "Delivery address" }
                @if !o.tracking_ref.is_empty() { p { "Tracking reference: " code { (o.tracking_ref) } } }
                @if o.status == "placed" {
                    (address_form("/account/order/address", csrf, shown, errs, if o.address.is_complete() { "Save the corrected address" } else { "Save my delivery address" }))
                } @else if o.address.is_complete() {
                    (address_list(&o.address))
                    p.muted { "The address can no longer be changed here." }
                } @else {
                    p.muted { "No delivery address was recorded." }
                }
            }
        },
    )
}

static NO_ERRORS: FieldErrors = FieldErrors(Vec::new());

async fn render_status(state: &AppState, user: &CurrentUser, status: StatusCode, form: Option<(&Address, &FieldErrors)>) -> Result<Response, AppError> {
    let u = &user.user;
    let c = page_content(state, Some(u), None)?;
    let Some(order) = state.store().latest_order_for_user(&u.id)? else {
        return Ok(layout(
            "Your LocalDefender order",
            Some(u),
            Some(user.csrf()),
            html! {
                h1 { (c.slot_line("ORDERSTATUS-TITLE")) }
                p { (c.slot_inline("ORDERSTATUS-NONE")) " " a href="/localdefender" { "See the LocalDefender" } }
            },
        )
        .into_response());
    };
    let moved = data_moved(&state.store().subscriptions_for_user(&u.id)?);
    Ok((status, status_page(&c, u, user.csrf(), &StatusView { order: &order, moved, form })).into_response())
}

/// `GET /account/order`.
async fn status_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    render_status(&state, &user, StatusCode::OK, None).await
}

/// `POST /account/order/address` (CSRF) — add or correct the address while the order is `placed`.
async fn address_post(State(state): State<AppState>, user: CurrentUser, Form(f): Form<AddressForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let order = state.store().latest_order_for_user(&user.user.id)?.ok_or(AppError::NotFound)?;
    if order.status != "placed" {
        return Err(AppError::Conflict("the delivery address can only be changed while the order is waiting to be shipped".to_owned()));
    }
    let (address, errs) = validate(&f);
    if !errs.is_empty() {
        return render_status(&state, &user, StatusCode::UNPROCESSABLE_ENTITY, Some((&address, &errs))).await;
    }
    if !state.store().update_order_address(order.id, &address)? {
        return Err(AppError::Conflict("the delivery address can only be changed while the order is waiting to be shipped".to_owned()));
    }
    state.store().audit(Some(&user.user.id), "order.address_updated", Some(&format!("order {}", order.id)))?;
    Ok(see_other("/account/order"))
}

/// The panel on `/account`: the order's status and a link to the status page.
pub fn account_panel(order: &Order) -> Markup {
    html! {
        div.panel {
            h2 { "Your LocalDefender order" }
            p { "Status: " strong { (status_word(&order.status)) } " (order " (order.id) ")" }
            p { a.btn.secondary href="/account/order" { "See my order" } }
        }
    }
}

// ---------------------------------------------------------------------------
// P21 The guided transfer
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum TransferState {
    /// No active LocalDefender subscription.
    NoPlan,
    /// A box plan but no live hosted container (none was made, or it was purged).
    NothingToMove,
    /// An active box plan and a live hosted container.
    Ready,
}

/// What the migration check adds to the transfer page.
#[derive(Default)]
struct CheckView {
    /// An export of the live container has a check on record.
    available: bool,
    /// The box's code matched: the verified export.
    verified: Option<crate::verify::Check>,
    /// The removal prompt, when it is due.
    prompt: Option<crate::verify::Prompt>,
    /// `?check=` of the redirect after an answer.
    outcome: Option<String>,
}

fn transfer_page(c: &Content, user: &User, csrf: &str, state: &TransferState, exported_at: Option<&str>, moved: bool, check: &CheckView) -> Markup {
    let status = |done: bool, text: Option<&str>| {
        html! { p.muted { @if done { span.on { "Done" } @if let Some(t) = text { " · " (t) } } @else { "Not done yet" } } }
    };
    layout(
        "Move my data",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("TRANSFER-TITLE")) }
            @if let Some(p) = &check.prompt { (crate::verify::prompt_dialog(p, csrf)) }
            @match check.outcome.as_deref() {
                Some("nomatch") => div.notice { strong { "That code does not match any export of your hosted data." } " Check it against the code your LocalDefender shows and try again. Nothing has been changed or removed." },
                Some("kept") => div.ok { "Your hosted copy is kept. Nothing was removed. You can remove it whenever you like in step 4." },
                _ => {}
            }
            @match state {
                TransferState::NoPlan => {
                    div.notice { (c.slot_inline("TRANSFER-UNAVAILABLE-NO-PLAN")) " " a href="/localdefender" { "See the LocalDefender" } }
                }
                TransferState::NothingToMove => {
                    div.notice { (c.slot_inline("TRANSFER-UNAVAILABLE-NOTHING")) }
                }
                TransferState::Ready => {}
            }
            @if *state == TransferState::Ready || (*state == TransferState::NothingToMove && moved) {
                p { (c.slot_inline("TRANSFER-INTRO")) }
                ol.xfer {
                    li.panel {
                        h2 { span.n { "1" } (c.slot_line("TRANSFER-STEP-1-TITLE")) }
                        p { (c.slot_inline("TRANSFER-STEP-1-BODY")) }
                        div.notice { strong { "The migration key is shown only once." } " MineDefender does not keep it: without it the bundle cannot be opened by anyone, including us." }
                        p.muted { "Point your devices at your LocalDefender before you export. Anything the hosted service records after the export is not in the bundle." }
                        (status(exported_at.is_some(), exported_at))
                        @if *state == TransferState::Ready {
                            form method="post" action="/account/migrate/export" {
                                input type="hidden" name="csrf" value=(csrf);
                                button.btn type="submit" { "Export my data for migration" }
                            }
                        }
                    }
                    li.panel {
                        h2 { span.n { "2" } (c.slot_line("TRANSFER-STEP-2-TITLE")) }
                        p { (c.slot_inline("TRANSFER-STEP-2-BODY")) }
                        p.muted { "This portal cannot see your LocalDefender, so it cannot tell you whether this step is done." }
                    }
                    li.panel {
                        h2 { span.n { "3" } (c.slot_line("TRANSFER-STEP-3-TITLE")) }
                        p { (c.slot_inline("TRANSFER-STEP-3-BODY")) }
                        (status(check.verified.is_some(), check.verified.as_ref().and_then(|v| v.verified_at.as_deref())))
                        @if *state == TransferState::Ready {
                            @if check.available {
                                form method="post" action="/account/transfer/verify" {
                                    input type="hidden" name="csrf" value=(csrf);
                                    label for="check-code" { "Check code from your LocalDefender" }
                                    " " input #check-code type="text" name="code" required maxlength="20" autocomplete="off" autocapitalize="characters" spellcheck="false" placeholder="XXXX-XXXX-XXXX";
                                    " " button.btn type="submit" { "Check the code" }
                                }
                            } @else {
                                p.muted { "Export your data first (step 1). The check code belongs to an export." }
                            }
                        }
                    }
                    li.panel {
                        h2 { span.n { "4" } (c.slot_line("TRANSFER-STEP-4-TITLE")) }
                        p { (c.slot_inline("TRANSFER-STEP-4-BODY")) }
                        div.notice { strong { "Removing the hosted copy is permanent." } " It is recorded in your audit trail and cannot be undone." }
                        p { strong { "This is your choice." } " MineDefender never removes your data unless you ask. If you do nothing, the hosted copy stays exactly as it is." }
                        @if *state == TransferState::Ready && exported_at.is_some() && check.verified.is_none() {
                            p.muted { "You have not yet confirmed with the check code (step 3) that your data is on your LocalDefender. You can still remove the hosted copy; that is your decision." }
                        }
                        (status(moved, None))
                        @if *state == TransferState::Ready {
                            @if exported_at.is_some() {
                                form method="post" action="/account/migrate/confirm" {
                                    input type="hidden" name="csrf" value=(csrf);
                                    label {
                                        input type="checkbox" name="consent" value="yes" required;
                                        " I have checked that my data is on my LocalDefender, and I want the hosted copy removed."
                                    }
                                    " " button.btn.danger type="submit" { "Remove the hosted copy" }
                                }
                            } @else {
                                p.muted { "Export your data first (step 1). The choice to remove the hosted copy appears here afterwards." }
                            }
                        }
                    }
                }
            }
            p { a.btn.secondary href="/account" { "Back to my account" } " " a.btn.secondary href="/account/order" { "My order" } }
        },
    )
}

/// `GET /account/transfer`.
async fn transfer_get(State(state): State<AppState>, user: CurrentUser, Query(q): Query<TransferQuery>) -> Result<Response, AppError> {
    let u = &user.user;
    let subs = state.store().subscriptions_for_user(&u.id)?;
    let has_box_plan = subs.iter().any(|s| s.status == "active" && s.plan_code != 0);
    let container = state.store().live_container_for_user(&u.id)?;
    let live = container.is_some();
    let st = match (has_box_plan, live) {
        (false, _) => TransferState::NoPlan,
        (true, false) => TransferState::NothingToMove,
        (true, true) => TransferState::Ready,
    };
    let exported = state.store().last_audit_event(&u.id, "migration.exported")?;
    let c = page_content(&state, Some(u), q.preview.as_deref())?;
    let mut check = CheckView { outcome: q.check, ..CheckView::default() };
    if let (TransferState::Ready, Some(container)) = (&st, &container) {
        check.available = crate::verify::has_check(state.store(), &container.id)?;
        check.verified = crate::verify::verified_check(state.store(), &container.id)?;
        check.prompt = crate::verify::prompt_for(&state, u).await?;
    } else {
        check.verified = crate::verify::last_verified_for_user(state.store(), &u.id)?;
    }
    Ok(transfer_page(&c, u, user.csrf(), &st, exported.as_ref().map(|a| a.at.as_str()), data_moved(&subs), &check).into_response())
}

// ---------------------------------------------------------------------------
// Administrators: the orders
// ---------------------------------------------------------------------------

fn admin_only(user: &CurrentUser, csrf: Option<&str>) -> Result<(), AppError> {
    if !user.user.is_admin() {
        return Err(AppError::Forbidden("admin only"));
    }
    user.check_csrf(csrf)
}

fn time(t: &Option<String>) -> &str {
    t.as_deref().unwrap_or("")
}

fn action_forms(o: &Order, csrf: &str) -> Markup {
    html! {
        @if o.status == "placed" {
            @if o.address.is_complete() {
                form.inline method="post" action=(format!("/admin/orders/{}/ship", o.id)) {
                    input type="hidden" name="csrf" value=(csrf);
                    input type="text" name="tracking_ref" maxlength=(MAX_TRACKING) placeholder="tracking reference (optional)";
                    " " button.btn.small type="submit" { "Mark shipped" }
                }
            } @else {
                span.muted { "waiting for the delivery address" }
            }
        } @else if o.status == "shipped" {
            form.inline method="post" action=(format!("/admin/orders/{}/deliver", o.id)) {
                input type="hidden" name="csrf" value=(csrf);
                button.btn.small type="submit" { "Mark delivered" }
            }
        }
    }
}

/// The "Orders" table of `/admin`. The street is not in it: "Address" opens the order page.
pub fn admin_orders_panel(csrf: &str, orders: &[(Order, String)], plans: &[Plan]) -> Markup {
    html! {
        h2 { "Orders (" (orders.len()) ")" }
        table {
            tr { th { "Order" } th { "Customer" } th { "Model" } th { "Status" } th { "City, country" } th { "Placed" } th { "Shipped" } th { "Delivered" } th { "Address" } th { "Action" } }
            @for (o, email) in orders {
                tr {
                    td { (o.id) } td { (email) } td { (plan_name(plans, o.plan_code)) } td { code { (o.status) } }
                    td { (o.address.city) @if !o.address.city.is_empty() && !o.address.country.is_empty() { ", " } (o.address.country) }
                    td { (time(&o.placed_at)) } td { (time(&o.shipped_at)) } td { (time(&o.delivered_at)) }
                    td { a href=(format!("/admin/orders/{}", o.id)) { "Address" } }
                    td { (action_forms(o, csrf)) }
                }
            }
        }
    }
}

/// `GET /admin/orders/{id}` — the one place an administrator sees the street.
async fn admin_order_get(State(state): State<AppState>, user: CurrentUser, Path(id): Path<i64>) -> Result<Response, AppError> {
    if !user.user.is_admin() {
        return Err(AppError::Forbidden("admin only"));
    }
    let o = state.store().order(id)?.ok_or(AppError::NotFound)?;
    let email = state.store().user_by_id(&o.user_id)?.map(|u| u.email).unwrap_or_default();
    let plans = state.store().list_plans()?;
    Ok(layout(
        "Order",
        Some(&user.user),
        Some(user.csrf()),
        html! {
            h1 { "Order " (o.id) }
            dl.kv {
                dt { "Customer" } dd { (email) }
                dt { "Model" } dd { (plan_name(&plans, o.plan_code)) }
                dt { "Status" } dd { code { (o.status) } }
                dt { "Created" } dd { (o.created_at) }
                dt { "Placed" } dd { (time(&o.placed_at)) }
                dt { "Shipped" } dd { (time(&o.shipped_at)) }
                dt { "Delivered" } dd { (time(&o.delivered_at)) }
                dt { "Tracking reference" } dd { (o.tracking_ref) }
            }
            div.panel {
                h2 { "Delivery address" }
                @if o.address.is_complete() { (address_list(&o.address)) } @else { p.muted { "No complete delivery address yet." } }
            }
            p { (action_forms(&o, user.csrf())) }
            p { a.btn.secondary href="/admin" { "Back to admin" } }
        },
    )
    .into_response())
}

#[derive(Debug, Deserialize)]
struct ShipForm {
    #[serde(default)]
    csrf: Option<String>,
    #[serde(default)]
    tracking_ref: String,
}

/// `POST /admin/orders/{id}/ship` (CSRF, admins only) — `placed` to `shipped`, only with a
/// complete address; audited `order.shipped` against the customer's account.
async fn admin_ship(State(state): State<AppState>, user: CurrentUser, Path(id): Path<i64>, Form(f): Form<ShipForm>) -> Result<Response, AppError> {
    admin_only(&user, f.csrf.as_deref())?;
    let o = state.store().order(id)?.ok_or(AppError::NotFound)?;
    if o.status != "placed" {
        return Err(AppError::Conflict(format!("order {id} is {}, only a placed order can be shipped", o.status)));
    }
    if !o.address.is_complete() {
        return Err(AppError::Conflict(format!("order {id} has no complete delivery address yet")));
    }
    let tracking = f.tracking_ref.trim();
    if tracking.chars().count() > MAX_TRACKING || tracking.chars().any(char::is_control) {
        return Err(AppError::BadRequest(format!("the tracking reference must be at most {MAX_TRACKING} characters without control characters")));
    }
    if !state.store().ship_order(id, tracking)? {
        return Err(AppError::Conflict(format!("order {id} could not be shipped (its state changed)")));
    }
    state.store().audit(Some(&o.user_id), "order.shipped", Some(&format!("order {id}, marked by an administrator")))?;
    Ok(see_other("/admin"))
}

/// `POST /admin/orders/{id}/deliver` (CSRF, admins only) — `shipped` to `delivered`; audited
/// `order.delivered`.
async fn admin_deliver(State(state): State<AppState>, user: CurrentUser, Path(id): Path<i64>, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    admin_only(&user, f.csrf.as_deref())?;
    let o = state.store().order(id)?.ok_or(AppError::NotFound)?;
    if o.status != "shipped" || !state.store().deliver_order(id)? {
        return Err(AppError::Conflict(format!("order {id} is {}, only a shipped order can be delivered", o.status)));
    }
    state.store().audit(Some(&o.user_id), "order.delivered", Some(&format!("order {id}, marked by an administrator")))?;
    Ok(see_other("/admin"))
}

/// The routes of this module, merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/localdefender", get(product))
        .route("/order/{plan}", get(order_get).post(order_post))
        .route("/account/order", get(status_get))
        .route("/account/order/address", post(address_post))
        .route("/account/transfer", get(transfer_get))
        .route("/admin/orders/{id}", get(admin_order_get))
        .route("/admin/orders/{id}/ship", post(admin_ship))
        .route("/admin/orders/{id}/deliver", post(admin_deliver))
}
