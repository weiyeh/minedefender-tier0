//! Server-rendered pages (maud): one [`layout`] with a compact inline stylesheet (no
//! external CSS), htmx from the CDN as progressive enhancement only (A-10) — every action
//! on these pages is a plain form POST that works without any script.
//!
//! Hard rule 4 / R24: no page renders a management token, a mailbox id, a pseudonym or the
//! hosting token; the proxy password appears only on [`activate_page`] and on the audited
//! "show again" of onboarding step 1; the migration key only on [`export_page`]. Box
//! payloads are rendered field by field (class, gates, category), never dumped.

use crate::content::Content;
use crate::store::{AuditRow, Container, Plan, Subscription, User};
use crate::SignupMode;
use axum::http::StatusCode;
use maud::{html, Markup, PreEscaped, DOCTYPE};
use serde_json::Value;

/// The inline stylesheet.
pub const CSS: &str = r#"
:root{--ink:#17202a;--muted:#5d6b7a;--line:#d9dee3;--brand:#0b5d4b;--brand2:#0e7c64;--bg:#f6f7f8;--warn:#9a3412;--warnbg:#fff4e5;--ok:#1b5e20}
*{box-sizing:border-box}body{margin:0;font:16px/1.5 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;color:var(--ink);background:var(--bg)}
header.top{background:#fff;border-bottom:1px solid var(--line)}header.top .in{max-width:64rem;margin:0 auto;padding:.7rem 1rem;display:flex;align-items:center;gap:1.2rem}
.wordmark{font-weight:800;letter-spacing:.02em;color:var(--brand);text-decoration:none;font-size:1.25rem}
nav{margin-left:auto}nav a,nav button{color:var(--ink);text-decoration:none;margin-left:1rem;background:none;border:0;font:inherit;cursor:pointer;padding:0}nav a:hover,nav button:hover{text-decoration:underline}
main{max-width:64rem;margin:0 auto;padding:1.5rem 1rem}h1{font-size:1.7rem;margin:.2rem 0 1rem}h2{font-size:1.25rem;margin:1.4rem 0 .6rem}
.hero{background:linear-gradient(135deg,var(--brand),var(--brand2));color:#fff;border-radius:10px;padding:2.2rem;margin-bottom:1.5rem}
.hero h1{margin:0 0 .6rem;font-size:2.2rem;color:#fff}.hero p{max-width:44rem;margin:.3rem 0}.hero .btn{background:#fff;color:var(--brand);margin-top:1rem}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(16rem,1fr));gap:1rem}
.card{background:#fff;border:1px solid var(--line);border-radius:10px;padding:1.2rem;display:flex;flex-direction:column}
.card h3{margin:0 0 .3rem}.card p{flex:1}.price{font-size:1.5rem;font-weight:700;margin:.4rem 0}.tag{display:inline-block;font-size:.75rem;background:var(--warnbg);color:var(--warn);border-radius:4px;padding:.1rem .4rem;margin-left:.3rem}
.btn{display:inline-block;background:var(--brand);color:#fff;border:0;border-radius:6px;padding:.55rem 1rem;font:inherit;cursor:pointer;text-decoration:none}
.btn.secondary{background:#fff;color:var(--brand);border:1px solid var(--brand)}.btn.small{padding:.25rem .6rem;font-size:.85rem}.btn.danger{background:var(--warn)}
form.inline{display:inline}table{width:100%;border-collapse:collapse;background:#fff;margin:.5rem 0 1.2rem}th,td{text-align:left;padding:.45rem .6rem;border-bottom:1px solid var(--line);vertical-align:top}th{background:#eef1f3;font-weight:600}
.panel{background:#fff;border:1px solid var(--line);border-radius:10px;padding:1.2rem;margin-bottom:1.2rem}
.notice{background:var(--warnbg);border:1px solid #f0c48a;border-radius:8px;padding:.8rem 1rem;margin-bottom:1rem}
.overlay{position:fixed;inset:0;background:rgba(15,23,42,.6);display:flex;align-items:center;justify-content:center;padding:1rem;z-index:20}.modal{background:#fff;border-radius:12px;padding:1.5rem;max-width:36rem;width:100%;max-height:90vh;overflow:auto;box-shadow:0 10px 40px rgba(0,0,0,.3)}.modal h2{margin-top:0}.modal form{margin:.6rem 0}
.ok{background:#e8f5e9;border:1px solid #a5d6a7;border-radius:8px;padding:.8rem 1rem;margin-bottom:1rem}
.err{color:#b00020;font-weight:600}.muted{color:var(--muted)}.secret{font-family:ui-monospace,Menlo,Consolas,monospace;background:#fffbe6;border:1px dashed #d4a017;padding:.5rem .7rem;border-radius:6px;word-break:break-all}
label{display:block;margin:.6rem 0 .2rem;font-weight:600}input[type=text],input[type=email],input[type=password],textarea{width:100%;max-width:28rem;padding:.5rem;border:1px solid var(--line);border-radius:6px;font:inherit}
.on{color:var(--ok);font-weight:700}.off{color:var(--muted)}dl.kv{display:grid;grid-template-columns:max-content 1fr;gap:.3rem 1rem;margin:.5rem 0}dl.kv dt{font-weight:600}dl.kv dd{margin:0}
footer{max-width:64rem;margin:2rem auto;padding:0 1rem;color:var(--muted);font-size:.85rem}
.steps{display:flex;gap:.6rem;margin-bottom:1rem}.steps span{padding:.2rem .6rem;border-radius:999px;background:#e5e8eb}.steps span.cur{background:var(--brand);color:#fff}
.bar{display:inline-block;background:var(--brand2);height:.6rem;vertical-align:middle}details{margin:.4rem 0}summary{cursor:pointer;font-weight:600}code{background:#eef1f3;padding:.05rem .3rem;border-radius:3px}
"#;

/// htmx is told to swap 422 answers too, so inline form errors render when it is loaded.
const HTMX_CONFIG: &str = r#"{"responseHandling":[{"code":"[23]..","swap":true},{"code":"422","swap":true},{"code":"[45]..","swap":false,"error":true},{"code":"...","swap":true}]}"#;

/// The shared layout: header with the wordmark, navigation by login state, the body, footer.
pub fn layout(title: &str, user: Option<&User>, csrf: Option<&str>, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="htmx-config" content=(HTMX_CONFIG);
                title { (title) " — MineDefender" }
                style { (PreEscaped(CSS)) }
                style { (PreEscaped(crate::start::CSS)) (PreEscaped(crate::private::CSS)) (PreEscaped(crate::shop::CSS)) }
                script src=(crate::HTMX_SRC) defer {}
            }
            body hx-boost="true" {
                header.top { div.in {
                    a.wordmark href="/" { "MineDefender" }
                    nav {
                        a href="/learn" { "Learn" }
                        a href="/localdefender" { "LocalDefender" }
                        a href="/plans" { "Plans" }
                        @if let Some(u) = user {
                            a href="/app" { "Dashboard" }
                            a href="/my" { "My private site" }
                            a href="/account" { "Account" }
                            @if u.can_edit_content() { a href="/admin/content" { "Content" } }
                            @if u.is_admin() { a href="/admin" { "Admin" } }
                            @if let Some(c) = csrf {
                                form.inline method="post" action="/logout" {
                                    input type="hidden" name="csrf" value=(c);
                                    button type="submit" { "Log out (" (u.email) ")" }
                                }
                            }
                        } @else {
                            a href="/login" { "Log in" }
                            a href="/signup" { "Sign up" }
                        }
                    }
                } }
                main { (body) }
                footer {
                    p {
                        a href="/about" { "About" } " · " a href="/help" { "Help" } " · " a href="/contact" { "Contact" } " · "
                        a href="/privacy" { "Privacy" } " · " a href="/terms" { "Terms" }
                    }
                    p { "MineDefender Phase 1 reference build (R116). Placeholder prices (Q118). Tier 0 collects connection metadata only and never sells it (R1, R4)." }
                }
            }
        }
    }
}

/// An error page.
pub fn error_page(status: StatusCode, code: &str, message: &str) -> Markup {
    layout(
        &format!("{}", status.as_u16()),
        None,
        None,
        html! {
            h1 { (status.as_u16()) " " (status.canonical_reason().unwrap_or("")) }
            p.err { (message) }
            p.muted { "code: " code { (code) } }
            p { a href="/" { "Back to the start" } }
        },
    )
}

pub(crate) fn plan_card(p: &Plan, logged_in: bool) -> Markup {
    html! {
        div.card {
            h3 { (p.name) span.tag { "Tier " (p.tier) } }
            div.price { (p.price_label()) @if p.placeholder { span.tag { "placeholder price (Q118)" } } }
            @if p.code == 1 { p.muted { "+ 0.00 USD / month after purchase" } }
            p { (p.summary) }
            @if logged_in {
                a.btn href=(format!("/checkout/{}", p.code)) { "Choose" }
            } @else {
                a.btn href=(format!("/signup?plan={}", p.code)) { "Choose" }
            }
        }
    }
}

pub(crate) fn gate_footer(mode: SignupMode) -> Markup {
    html! {
        p.muted {
            "Placeholder prices (Q118). "
            @if mode == SignupMode::Invited { "Sign-up is invite-only until counsel's review (R63)." }
        }
    }
}

/// `/plans`.
pub fn plans_page(
    plans: &[Plan],
    user: Option<&User>,
    csrf: Option<&str>,
    mode: SignupMode,
    notice: Option<&str>,
    next: crate::start::NextStep,
    c: &Content,
) -> Markup {
    layout(
        "Plans",
        user,
        csrf,
        html! {
            h1 { (c.slot_line("PLANS-TITLE")) }
            @if let Some(n) = notice { div.notice { (notice_line(c, n)) } }
            (crate::start::next_step_panel(next, c))
            @if c.is_overridden("PLANS-INTRO") { div.panel { (c.slot_rich("PLANS-INTRO")) } }
            div.cards { @for p in plans { (plan_card(p, user.is_some())) } }
            (gate_footer(mode))
        },
    )
}

/// The `?notice=` words that have a system message; each is the slot `NOTICE-<WORD>`.
pub const NOTICE_WORDS: [&str; 9] = ["cancelled", "ships", "already", "migrated", "no_subscription", "pending", "logged_out", "onboarded", "password_changed"];

/// Whether `word` names a system message.
pub fn notice_known(word: &str) -> bool {
    NOTICE_WORDS.contains(&word)
}

/// The slot id of a notice word.
pub fn notice_slot(word: &str) -> String {
    format!("NOTICE-{}", word.to_ascii_uppercase())
}

/// Translate a `?notice=` word into its sentence (only known words render; others give nothing).
pub fn notice_line(c: &Content, word: &str) -> Markup {
    if notice_known(word) {
        c.slot_line(&notice_slot(word))
    } else {
        html! {}
    }
}

/// `/signup`.
pub fn signup_page(c: &Content, mode: SignupMode, error: Option<&str>, email: &str, plan: Option<i64>, invite: &str) -> Markup {
    layout(
        "Sign up",
        None,
        None,
        html! {
            h1 { (c.slot_line("SIGNUP-TITLE")) }
            @if mode == SignupMode::Invited { div.notice { "Sign-up is invite-only until counsel's review (R63, R114). Enter your invite code below." } }
            @if let Some(e) = error { p.err { (e) } }
            form method="post" action="/signup" {
                @if let Some(p) = plan { input type="hidden" name="plan" value=(p); }
                label for="email" { "Email" }
                input type="email" id="email" name="email" value=(email) required;
                label for="password" { "Password (at least 12 characters)" }
                input type="password" id="password" name="password" minlength="12" required;
                @if mode == SignupMode::Invited {
                    label for="invite_code" { "Invite code" }
                    input type="text" id="invite_code" name="invite_code" value=(invite) required;
                }
                p { button.btn type="submit" { "Sign up" } }
            }
            p.muted { "Already have an account? " a href="/login" { "Log in" } }
        },
    )
}

/// `/login`.
pub fn login_page(c: &Content, error: Option<&str>, email: &str, next: Option<&str>, notice: Option<&str>) -> Markup {
    layout(
        "Log in",
        None,
        None,
        html! {
            h1 { (c.slot_line("LOGIN-TITLE")) }
            @if let Some(n) = notice { div.notice { (notice_line(c, n)) } }
            @if let Some(e) = error { p.err { (e) } }
            form method="post" action="/login" {
                @if let Some(n) = next { input type="hidden" name="next" value=(n); }
                label for="email" { "Email" }
                input type="email" id="email" name="email" value=(email) required;
                label for="password" { "Password" }
                input type="password" id="password" name="password" required;
                p { button.btn type="submit" { "Log in" } }
            }
            p.muted { "No account yet? " a href="/signup" { "Sign up" } " · " a href="/forgot-password" { "Forgot your password?" } }
        },
    )
}

/// `GET /checkout/{plan}` — confirm before anything is created (QA2 F2): the plan, its
/// placeholder price and the CSRF'd "Continue to payment" form.
pub fn checkout_confirm_page(c: &Content, user: &User, csrf: &str, p: &Plan) -> Markup {
    layout(
        "Checkout",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("CHECKOUT-TITLE")) }
            div.card {
                h3 { (p.name) span.tag { "Tier " (p.tier) } }
                div.price { (p.price_label()) @if p.placeholder { span.tag { "placeholder price (Q118)" } } }
                @if p.code == 1 { p.muted { "+ 0.00 USD / month after purchase" } }
                p { (p.summary) }
            }
            p.muted { (c.slot_line("CHECKOUT-EXPLAIN")) }
            form method="post" action=(format!("/checkout/{}", p.code)) {
                input type="hidden" name="csrf" value=(csrf);
                button.btn type="submit" { "Continue to payment" }
            }
            p { a href="/plans" { "Back to the plans" } }
        },
    )
}

/// `GET /activate` — confirm before the container is created (QA2 F2; R116: a container
/// exists only after activation, and only when the customer asks for it).
pub fn activate_confirm_page(c: &Content, user: &User, csrf: &str) -> Markup {
    layout(
        "Activate",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("ACTIVATE-TITLE")) }
            div.panel {
                p { "Your Hosted subscription is paid. Pressing the button creates your own container at MineDefender's host: one container, its own volume, nothing in it yet (R116). Nothing is collected until you switch a class on (R41)." }
                p { "The next page shows your proxy settings with the password " strong { "once" } " (A-14). Have somewhere safe to write it down." }
                form method="post" action="/activate" {
                    input type="hidden" name="csrf" value=(csrf);
                    button.btn type="submit" { "Create my hosted LocalDefender" }
                }
            }
            p { a href="/account" { "Not now — back to the account" } }
        },
    )
}

/// `/checkout/return` when the session is not paid yet.
pub fn checkout_pending(c: &Content, user: &User, csrf: &str, status: &str) -> Markup {
    layout(
        "Payment pending",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("PAYRESULT-PENDING-TITLE")) }
            p { "The processor reports this checkout as " code { (status) } ". " (c.slot_line("PAYRESULT-PENDING-BODY")) }
            p { a.btn href="/plans" { "Back to the plans" } }
        },
    )
}

/// Proxy settings as a definition list; the password only when given.
pub(crate) fn proxy_block(c: &Container, password: Option<&str>) -> Markup {
    html! {
        dl.kv {
            dt { "Proxy host" } dd { code { (c.proxy_host) } }
            dt { "Proxy port" } dd { code { (c.proxy_port) } }
            dt { "Username" } dd { code { (c.proxy_username) } }
            @if let Some(p) = password { dt { "Password" } dd { span.secret { (p) } } }
        }
    }
}

/// `/activate` — the proxy settings with the password shown **once**.
pub fn activate_page(content: &Content, user: &User, csrf: &str, c: &Container, password: Option<&str>, already: bool) -> Markup {
    layout(
        "Activated",
        Some(user),
        Some(csrf),
        html! {
            h1 { (content.slot_line("ACTIVATE-READY-TITLE")) }
            @if already {
                div.notice { "This subscription was already activated. The proxy password was shown once at activation; if you no longer have it, use " strong { "Show the password again" } " on the first onboarding step (every reveal is recorded in your account's audit trail)." }
            } @else {
                div.ok { "Your container was created just now: one container, its own volume, nothing in it yet (R41). Nothing is collected until you switch a class on." }
                div.notice { strong { "Write the password down now." } " It is shown only on this page. The portal does not store it; you can reveal it again from onboarding step 1, and each reveal is audited." }
            }
            (proxy_block(c, password))
            p { a.btn href="/onboarding" { "Continue to onboarding" } }
        },
    )
}

/// What step 2 ("Verify") found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyState {
    /// The box answered.
    pub reachable: bool,
    /// Classes seen in notices or the OreCart summary.
    pub classes: usize,
}

/// The step-2 fragment (also served alone for htmx polling).
pub fn verify_fragment(c: &Content, v: VerifyState) -> Markup {
    let poll = if c.is_preview() { "/onboarding/verify?preview=1" } else { "/onboarding/verify" };
    html! {
        div #verify hx-get=(poll) hx-trigger="every 3s" hx-swap="outerHTML" {
            @if !v.reachable {
                p.muted { (c.slot_line("ONB-2-DOWN")) }
            } @else if v.classes > 0 {
                div.ok { "We saw your first connection: " (v.classes) " class" @if v.classes > 1 { "es" } " of connection noticed, all switched off (R41). The next step explains the switches." }
            } @else {
                p { (c.slot_line("ONB-2-WAITING")) }
            }
            p { a.btn.secondary.small href="/onboarding" { "Refresh" } }
        }
    }
}

/// `/onboarding` — steps 1–3 (A-14 instructions in plain words; password only on request).
pub fn onboarding_page(content: &Content, user: &User, csrf: &str, step: i64, c: &Container, revealed_password: Option<&str>, verify: Option<VerifyState>) -> Markup {
    let step = step.clamp(1, 3);
    layout(
        "Onboarding",
        Some(user),
        Some(csrf),
        html! {
            h1 { (content.slot_line("ONB-TITLE")) }
            div.steps {
                span class=(if step == 1 { "cur" } else { "" }) { "1 · " (content.slot_line("ONB-1-TITLE")) }
                span class=(if step == 2 { "cur" } else { "" }) { "2 · " (content.slot_line("ONB-2-TITLE")) }
                span class=(if step == 3 { "cur" } else { "" }) { "3 · " (content.slot_line("ONB-3-TITLE")) }
            }
            @match step {
                1 => {
                    div.panel {
                        h2 { "Step 1 — " (content.slot_line("ONB-1-TITLE")) }
                        p { "Point the device you want to protect at your own hosted container. These are the settings (the password was shown once at activation):" }
                        (proxy_block(c, revealed_password))
                        @if revealed_password.is_some() {
                            div.notice { "The password is shown again just this once; this reveal was recorded in your account's audit trail." }
                        } @else {
                            form.inline method="post" action="/onboarding/reveal" {
                                input type="hidden" name="csrf" value=(csrf);
                                button.btn.secondary.small type="submit" { "Show the password again (audited)" }
                            }
                        }
                        (crate::start::device_instructions())
                    }
                }
                2 => {
                    div.panel {
                        h2 { "Step 2 — " (content.slot_line("ONB-2-TITLE")) }
                        (verify_fragment(content, verify.unwrap_or(VerifyState { reachable: false, classes: 0 })))
                    }
                }
                _ => {
                    div.panel {
                        h2 { "Step 3 — " (content.slot_line("ONB-3-TITLE")) }
                        p { "Every class of connection your devices reach gets its own switches on the dashboard, and every switch starts " strong { "off" } " (R41, R48):" }
                        ul {
                            li { strong { "Egress" } " — " (content.slot_line("ONB-3-EGRESS")) }
                            li { strong { "Capture" } " — " (content.slot_line("ONB-3-CAPTURE")) }
                            li { strong { "Refine and sell" } " — pinned off at Tier 0: the hosted tier collects and educates, it never sells (R1). It becomes a choice on your LocalDefender." }
                        }
                        p { "Turning a switch off later is a recorded, reversible event with an Undo (R10, R40)." }
                    }
                }
            }
            form method="post" action="/onboarding/next" {
                input type="hidden" name="csrf" value=(csrf);
                button.btn type="submit" { @if step == 3 { "Go to the dashboard" } @else { "Next" } }
            }
        },
    )
}

/// What `/app` fetched from the box (each `None` = that call failed).
#[derive(Debug, Default)]
pub struct DashboardData {
    pub switchboard: Option<Value>,
    pub notices: Option<Value>,
    pub activity: Option<Value>,
    pub tracker: Option<Value>,
    pub lessons: Option<Value>,
    /// Whether the private site can be linked to, is not answering, or does not exist.
    pub site: crate::site::SiteLink,
}

fn gate(v: Option<bool>) -> Markup {
    match v {
        Some(true) => html! { span.on { "on" } },
        _ => html! { span.off { "off" } },
    }
}

fn toggle_form(csrf: &str, class: &str, switch: &str, currently_on: bool) -> Markup {
    let value = if currently_on { "off" } else { "on" };
    let label = if currently_on { "Turn off" } else { "Turn on" };
    html! {
        form.inline method="post" action=(format!("/app/switch/{class}")) {
            input type="hidden" name="csrf" value=(csrf);
            input type="hidden" name="switch" value=(switch);
            input type="hidden" name="value" value=(value);
            button.btn.secondary.small type="submit" { (label) }
        }
    }
}

/// Human bytes.
pub fn format_bytes(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1} MB", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1} kB", n as f64 / 1_000.0)
    } else {
        format!("{n} B")
    }
}

fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn activity_summary(ev: &Value) -> String {
    let payload = ev.get("payload").cloned().unwrap_or(Value::Null);
    let class = s(&payload, "class");
    let after = payload.get("after").cloned().unwrap_or(Value::Null);
    let gates = |v: &Value| {
        format!(
            "egress {}, capture {}",
            if v.get("egress").and_then(Value::as_bool).unwrap_or(false) { "on" } else { "off" },
            if v.get("capture").and_then(Value::as_bool).unwrap_or(false) { "on" } else { "off" }
        )
    };
    match s(ev, "event_type") {
        "switch.changed" => format!("{class}: {}", gates(&after)),
        "undo" => format!("{class}: back to {} (undid #{})", gates(&after), payload.get("undone_seq").and_then(Value::as_u64).unwrap_or(0)),
        "notice.raised" => format!("new class {class} ({})", s(&payload, "category")),
        "egress.refused" => format!("refused {class} (switch off)"),
        "hosting.purge" => "hosted data purged".to_owned(),
        "bundle.exported" => "migration bundle exported".to_owned(),
        "restore" => "restored from a migration bundle".to_owned(),
        _ => String::new(),
    }
}

/// `/app` — switchboard, notices, activity with undo, tracker view, lessons, ask.
pub fn dashboard_page(content: &Content, user: &User, csrf: &str, c: &Container, d: &DashboardData) -> Markup {
    layout(
        "Dashboard",
        Some(user),
        Some(csrf),
        html! {
            h1 { (content.slot_line("DASH-TITLE")) }
            p.muted { "Container " code { (c.status) } " · proxy " code { (c.proxy_host) ":" (c.proxy_port) } " · user " code { (c.proxy_username) } }
            p {
                a.btn.secondary.small href="/setup" { "Set up another device" } " " a.btn.secondary.small href="/learn" { "Lessons" } " " a.btn.secondary.small href="/account/data" { "My data" }
                " " (crate::site::site_notice(d.site, c))
            }

            h2 { (content.slot_line("DASH-NOTICES-TITLE")) }
            @match &d.notices {
                Some(Value::Array(items)) if !items.is_empty() => {
                    table {
                        tr { th { "Class" } th { "Category" } th { "Raised" } th { "Actions" } }
                        @for n in items {
                            tr {
                                td { code { (s(n, "class")) } }
                                td { (s(n, "category")) }
                                td { (s(n, "raised_at")) }
                                td {
                                    @for a in n.get("actions").and_then(Value::as_array).cloned().unwrap_or_default() {
                                        @let action = a.as_str().unwrap_or("");
                                        form.inline method="post" action=(format!("/app/notices/{}/{}", s(n, "id"), action)) {
                                            input type="hidden" name="csrf" value=(csrf);
                                            button.btn.small type="submit" {
                                                @match action { "enable_egress" => "Enable egress", "enable_capture" => "Enable capture", other => (other) }
                                            }
                                        } " "
                                    }
                                }
                            }
                        }
                    }
                }
                Some(_) => { p.muted { (content.slot_line("DASH-NOTICES-EMPTY")) } }
                None => { p.err { "Notices unavailable right now." } }
            }

            h2 { (content.slot_line("DASH-SWITCH-TITLE")) }
            @match &d.switchboard {
                Some(Value::Object(classes)) if !classes.is_empty() => {
                    table {
                        tr { th { "Class" } th { "Category" } th { "Egress" } th { "Capture" } th { "Refine & sell" } th { "First seen" } th { "Last seen" } }
                        @for (class, st) in classes {
                            @let egress = st.get("egress").and_then(Value::as_bool).unwrap_or(false);
                            @let capture = st.get("capture").and_then(Value::as_bool).unwrap_or(false);
                            tr {
                                td { code { (class) } }
                                td { (s(st, "category")) }
                                td { (gate(Some(egress))) " " (toggle_form(csrf, class, "egress", egress)) }
                                td { (gate(Some(capture))) " " (toggle_form(csrf, class, "capture", capture)) }
                                td { span.off { "off" } " " span.muted { "(Tier 0 never sells, R1)" } }
                                td { (s(st, "first_seen")) }
                                td { (s(st, "last_seen")) }
                            }
                        }
                    }
                }
                Some(_) => { p.muted { "No classes yet. Set the proxy on a device and open a page; the first connection class appears here, switched off." } }
                None => { p.err { "Switchboard unavailable right now." } }
            }

            h2 { (content.slot_line("DASH-ACTIVITY-TITLE")) }
            @match &d.activity {
                Some(Value::Array(events)) if !events.is_empty() => {
                    table {
                        tr { th { "#" } th { "When" } th { "Event" } th { "What" } th { "" } }
                        @for ev in events.iter().take(20) {
                            @let seq = ev.get("seq").and_then(Value::as_u64).unwrap_or(0);
                            tr {
                                td { (seq) }
                                td { (s(ev, "ts")) }
                                td { code { (s(ev, "event_type")) } }
                                td { (activity_summary(ev)) }
                                td {
                                    @if s(ev, "event_type") == "switch.changed" {
                                        form.inline method="post" action=(format!("/app/activity/{seq}/undo")) {
                                            input type="hidden" name="csrf" value=(csrf);
                                            button.btn.secondary.small type="submit" { "Undo" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Some(_) => { p.muted { (content.slot_line("DASH-ACTIVITY-EMPTY")) } }
                None => { p.err { "Activity unavailable right now." } }
            }

            h2 { (content.slot_line("DASH-TRACKER-TITLE")) }
            @match &d.tracker {
                Some(Value::Object(classes)) if !classes.is_empty() => {
                    table {
                        tr { th { "Class" } th { "Destinations" } th { "Connections" } th { "Bytes up / down" } th { "First / last seen" } th { "By hour (UTC)" } }
                        @for (class, v) in classes {
                            @let hours = v.get("hours_of_day").and_then(Value::as_array).cloned().unwrap_or_default();
                            @let max = hours.iter().filter_map(Value::as_u64).max().unwrap_or(1).max(1);
                            tr {
                                td { code { (class) } br; span.muted { (s(v, "category")) } }
                                td { @for dst in v.get("destinations").and_then(Value::as_array).cloned().unwrap_or_default() { code { (dst.as_str().unwrap_or("")) } " " } }
                                td { (v.get("connection_count").and_then(Value::as_u64).unwrap_or(0)) }
                                td { (format_bytes(v.get("bytes").and_then(|b| b.get("up")).and_then(Value::as_u64).unwrap_or(0))) " / " (format_bytes(v.get("bytes").and_then(|b| b.get("down")).and_then(Value::as_u64).unwrap_or(0))) }
                                td { (s(v, "first_seen")) br; (s(v, "last_seen")) }
                                td { @for h in hours.iter().filter_map(Value::as_u64) { span.bar style=(format!("width:{}px;margin-right:1px", 2 + 18 * h / max)) {} } }
                            }
                        }
                    }
                    p.muted { "Built from connection metadata only — the same material a network observer has (R21). Your rows are yours (R2)." }
                }
                Some(_) => { p.muted { "Nothing captured yet. Capture is off for every class until you turn it on." } }
                None => { p.err { "Tracker view unavailable right now." } }
            }

            h2 { (content.slot_line("DASH-LESSONS-TITLE")) }
            @match &d.lessons {
                Some(v) => {
                    @for l in v.get("lessons").and_then(Value::as_array).cloned().unwrap_or_default() {
                        details {
                            summary {
                                (l.get("id").and_then(Value::as_u64).unwrap_or(0)) ". " (s(&l, "title"))
                                @if s(&l, "counsel_review") == "pending" { span.tag { "counsel review pending" } }
                            }
                            p { (s(&l, "body")) }
                        }
                    }
                }
                None => { p.err { "Lessons unavailable right now." } }
            }

            h2 { (content.slot_line("DASH-ASK-TITLE")) }
            form method="post" action="/app/ask" {
                input type="hidden" name="csrf" value=(csrf);
                label for="question" { "A question about what your connections reveal" }
                textarea id="question" name="question" rows="3" required {}
                p { button.btn type="submit" { "Ask" } }
            }
            p.muted { (content.slot_line("DASH-ASK-HELP")) }
        },
    )
}

/// `/app` while the container is not healthy yet.
pub fn dashboard_waiting(c: &Content, user: &User, csrf: &str, status: &str) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta http-equiv="refresh" content="3";
                title { "Starting — MineDefender" }
                style { (PreEscaped(CSS)) }
            }
            body {
                header.top { div.in { a.wordmark href="/" { "MineDefender" } nav { a href="/account" { "Account" } } } }
                main {
                    h1 { (c.slot_line("DASH-WAIT-TITLE")) }
                    p { "Hosting reports " code { (status) } ". " (c.slot_line("DASH-WAIT-BODY")) }
                    p.muted { (user.email) }
                    form.inline method="post" action="/logout" { input type="hidden" name="csrf" value=(csrf); button.btn.secondary.small type="submit" { "Log out" } }
                }
            }
        }
    }
}

/// `POST /activate` when hosting is full: nothing was created, the subscription is kept.
pub fn activate_full_page(c: &Content, user: &User, csrf: &str) -> Markup {
    layout(
        "Activation",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("ACTIVATE-FULL-TITLE")) }
            p { (c.slot_inline("ACTIVATE-FULL-BODY")) }
            p { a.btn href="/activate" { "Try again" } " " a.btn.secondary href="/account" { "My account" } }
        },
    )
}

/// `/app/ask` answer.
pub fn ask_page(c: &Content, user: &User, csrf: &str, question: &str, answer: &Value) -> Markup {
    layout(
        "Answer",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("ANSWER-TITLE")) }
            div.panel {
                p.muted { "You asked: " (question) }
                p { (s(answer, "answer")) }
                p.muted { "Model " code { (s(answer, "model")) } " · classes given to it: "
                    @for class in answer.get("classes_seen").and_then(Value::as_array).cloned().unwrap_or_default() { code { (class.as_str().unwrap_or("")) } " " }
                }
            }
            p { a.btn href="/app" { "Back to the dashboard" } }
        },
    )
}

/// Everything `/account` shows.
#[derive(Debug)]
pub struct AccountView<'a> {
    pub plans: &'a [Plan],
    pub subscriptions: &'a [Subscription],
    pub live_container: Option<&'a Container>,
    pub containers: &'a [Container],
    pub audit: &'a [AuditRow],
    pub notice: Option<&'a str>,
    pub can_upgrade: bool,
    pub can_migrate: bool,
    pub has_active_plan0: bool,
    pub has_live_container: bool,
    /// An inline error of the change-password form.
    pub password_error: Option<&'a str>,
    /// The user's most recent order that is not a draft.
    pub order: Option<&'a crate::store::Order>,
}

fn plan_name(plans: &[Plan], code: i64) -> String {
    plans.iter().find(|p| p.code == code).map(|p| p.name.clone()).unwrap_or_else(|| format!("plan {code}"))
}

/// `/account`.
pub fn account_page(content: &Content, user: &User, csrf: &str, v: &AccountView<'_>) -> Markup {
    layout(
        "Account",
        Some(user),
        Some(csrf),
        html! {
            h1 { (content.slot_line("ACCT-TITLE")) }
            @if let Some(n) = v.notice { @if notice_known(n) { div.notice { (notice_line(content, n)) } } }
            div.panel {
                dl.kv {
                    dt { "Email" } dd { (user.email) }
                    dt { "Role" } dd { (user.role) }
                    dt { "Member since" } dd { (user.created_at) }
                }
            }
            div.panel {
                h2 { "Download my data" }
                p { a.btn href="/account/data" { "See and download my data" } }
            }
            @if let Some(o) = v.order { (crate::shop::account_panel(o)) }
            div.panel #change-password {
                h2 { "Change my password" }
                @if let Some(e) = v.password_error { p.err { (e) } }
                form method="post" action="/account/password" {
                    input type="hidden" name="csrf" value=(csrf);
                    label for="current_password" { "Current password" }
                    input type="password" id="current_password" name="current_password" autocomplete="current-password" required;
                    label for="new_password" { "New password (at least 12 characters)" }
                    input type="password" id="new_password" name="new_password" minlength="12" autocomplete="new-password" required;
                    label for="repeat_password" { "Repeat the new password" }
                    input type="password" id="repeat_password" name="repeat_password" minlength="12" autocomplete="new-password" required;
                    p { button.btn type="submit" { "Change my password" } }
                }
            }
            h2 { (content.slot_line("ACCT-SUBSCRIPTIONS-TITLE")) }
            @if v.subscriptions.is_empty() {
                p.muted { "No subscription yet. " a href="/plans" { "Choose a plan." } }
            } @else {
                table {
                    tr { th { "Plan" } th { "Status" } th { "Started" } th { "Activated" } }
                    @for sub in v.subscriptions {
                        tr { td { (plan_name(v.plans, sub.plan_code)) " (plan " (sub.plan_code) ")" } td { code { (sub.status) } } td { (sub.created_at) } td { (sub.activated_at.clone().unwrap_or_default()) } }
                    }
                }
            }
            @if v.has_active_plan0 && !v.has_live_container { p { a.btn href="/activate" { "Activate your hosted container" } } }
            @if v.can_upgrade { p { a.btn.secondary href="/checkout/1" { "Upgrade to LocalDefender" } " " a.btn.secondary href="/checkout/2" { "Upgrade to LocalDefender Plus" } } }

            h2 { (content.slot_line("ACCT-CONTAINER-TITLE")) }
            @if let Some(c) = v.live_container {
                div.panel {
                    p { "Status " code { (c.status) } " · created " (c.created_at) }
                    (proxy_block(c, None))
                    p.muted { "The password is not stored by the portal; reveal it from " a href="/onboarding" { "onboarding step 1" } " (audited)." }
                }
                @if v.can_migrate {
                    div.panel {
                        h2 { (content.slot_line("ACCT-MIGRATE-TITLE")) }
                        p { (content.slot_inline("ACCT-MIGRATE-EXPLAIN")) }
                        form method="post" action="/account/migrate/export" {
                            input type="hidden" name="csrf" value=(csrf);
                            button.btn type="submit" { "Export my data for migration" }
                        }
                        p { a href="/account/transfer" { "Guided transfer: see every step" } }
                    }
                }
            } @else {
                p.muted { "No hosted container." }
            }
            @let purged: Vec<&Container> = v.containers.iter().filter(|c| c.purged_at.is_some()).collect();
            @if !purged.is_empty() {
                h2 { (content.slot_line("ACCT-PURGED-TITLE")) }
                table {
                    tr { th { "Status" } th { "Created" } th { "Purged (audited hosting.purge)" } th { "Proxy" } }
                    @for pc in purged { tr { td { code { (pc.status) } } td { (pc.created_at) } td { (pc.purged_at.clone().unwrap_or_default()) } td { code { (pc.proxy_host) ":" (pc.proxy_port) } } } }
                }
            }

            h2 { (content.slot_line("ACCT-AUDIT-TITLE")) }
            @if v.audit.is_empty() { p.muted { "Nothing yet." } } @else {
                table {
                    tr { th { "When" } th { "Event" } th { "Detail" } }
                    @for a in v.audit { tr { td { (a.at) } td { code { (a.event) } } td { (a.detail.clone().unwrap_or_default()) } } }
                }
            }
        },
    )
}

/// `/account/migrate/export` — the migration key shown **once** and the bundle to download.
pub fn export_page(c: &Content, user: &User, csrf: &str, export: &Value) -> Markup {
    let bundle = export.get("bundle").cloned().unwrap_or(Value::Null);
    let bundle_json = serde_json::to_vec(&bundle).unwrap_or_default();
    let data_uri = format!("data:application/json;base64,{}", base64_std(&bundle_json));
    let bundle_id = s(export, "bundle_id");
    layout(
        "Migration export",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("MIGRATE-TITLE")) }
            div.notice { strong { "The migration key is shown only once." } " MineDefender does not keep it (A-15, R26): without it the bundle cannot be opened by anyone, including us. Copy it now." }
            dl.kv {
                dt { "Bundle id" } dd { code { (bundle_id) } }
                dt { "Size" } dd { (format_bytes(export.get("size_bytes").and_then(Value::as_u64).unwrap_or(0))) }
                dt { "Migration key" } dd { span.secret #migration-key { (s(export, "migration_key")) } }
            }
            p { a.btn href=(data_uri) download=(format!("minedefender-migration-{bundle_id}.json")) { "Download the encrypted bundle" } }
            ol {
                li { (c.slot_inline("MIGRATE-STEP-1")) }
                li { (c.slot_inline("MIGRATE-STEP-2")) }
                li { (c.slot_inline("MIGRATE-STEP-3")) }
            }
            form method="post" action="/account/migrate/confirm" {
                input type="hidden" name="csrf" value=(csrf);
                button.btn.danger type="submit" { "I have imported my data — purge the hosted copy" }
            }
            p.muted { "Not ready? You can export again later; every export is a new bundle with a new key." }
        },
    )
}

fn base64_std(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// `/admin` — users, subscriptions, containers (no secrets exist in these rows).
pub fn admin_page(user: &User, csrf: &str, users: &[User], subs: &[Subscription], containers: &[Container], orders_panel: Markup, mode: SignupMode) -> Markup {
    layout(
        "Admin",
        Some(user),
        Some(csrf),
        html! {
            h1 { "Admin" }
            p { a.btn.secondary.small href="/admin/content" { "Edit page content" } }
            p.muted { "Sign-up mode: " code { (mode.as_str()) } ". This page lists accounts, subscriptions and the account→container mapping; it holds no password, token, mailbox id or pseudonym (R24)." }
            h2 { "Users (" (users.len()) ")" }
            table { tr { th { "Id" } th { "Email" } th { "Role" } th { "Content editor" } th { "Created" } }
                @for u in users {
                    tr {
                        td { code { (u.id) } } td { (u.email) } td { (u.role) }
                        td {
                            @if u.is_admin() {
                                span.muted { "admin (can edit content)" }
                            } @else {
                                @let (verb, button) = if u.content_editor { ("revoke", "Remove content editor") } else { ("grant", "Make content editor") };
                                @if u.content_editor { span.on { "yes" } " " } @else { span.off { "no" } " " }
                                form.inline method="post" action=(format!("/admin/users/{}/content-editor/{verb}", u.id)) {
                                    input type="hidden" name="csrf" value=(csrf);
                                    button.btn.secondary.small type="submit" { (button) }
                                }
                            }
                        }
                        td { (u.created_at) }
                    }
                } }
            h2 { "Subscriptions (" (subs.len()) ")" }
            table { tr { th { "Id" } th { "User" } th { "Plan" } th { "Status" } th { "Checkout session" } th { "Created" } th { "Activated" } }
                @for s_ in subs { tr { td { code { (s_.id) } } td { code { (s_.user_id) } } td { (s_.plan_code) } td { code { (s_.status) } } td { code { (s_.checkout_session_id.clone().unwrap_or_default()) } } td { (s_.created_at) } td { (s_.activated_at.clone().unwrap_or_default()) } } } }
            h2 { "Containers (" (containers.len()) ")" }
            table { tr { th { "Id" } th { "User" } th { "Hosting customer" } th { "Status" } th { "Proxy" } th { "Created" } th { "Purged" } }
                @for c in containers { tr { td { code { (c.id) } } td { code { (c.user_id) } } td { code { (c.hosting_customer_id) } } td { code { (c.status) } } td { code { (c.proxy_host) ":" (c.proxy_port) } " " code { (c.proxy_username) } } td { (c.created_at) } td { (c.purged_at.clone().unwrap_or_default()) } } } }
            (orders_panel)
        },
    )
}
