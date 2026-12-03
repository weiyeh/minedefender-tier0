//! The customer's private site: `/c/<handle>`.
//!
//! Every activated customer has one address of their own, `/c/<their proxy username>`, and
//! logging in forwards them to it. It is a plain, one-device-at-a-time guide to pointing a
//! phone, tablet or computer at the customer's own private proxy, written to be followed by
//! someone who has never opened a settings screen: pick the device, see the four details,
//! follow numbered steps that already contain those details, then watch the page confirm
//! that the private service is receiving connections.
//!
//! The address is private in the sense that matters to the customer: only the logged-in
//! owner can open it (anyone else gets 404, so the handle confirms nothing), and everything
//! on it comes from, or points at, that customer's own container. The page itself is served
//! by the portal; the browser still never talks to the container or sees its management
//! token (R24). The proxy password appears only after the audited "Show my password".

use crate::content::Content;
use crate::error::AppError;
use crate::handlers::{home_for, page_content, verify_state, CurrentUser};
use crate::store::{Container, User};
use crate::views::{layout, VerifyState};
use crate::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use maud::{html, Markup};
use serde::Deserialize;

/// Styles of the private site, appended to the layout's stylesheet.
pub const CSS: &str = r#"
.mine h1{font-size:2rem}.mine .big{font-size:1.2rem;max-width:44rem}
.mine .band h2{font-size:1.4rem}.mine .band h2 .n{display:inline-flex;align-items:center;justify-content:center;width:2.2rem;height:2.2rem;border-radius:50%;background:var(--brand);color:#fff;font-size:1.1rem;margin-right:.6rem}
.devices{display:grid;grid-template-columns:repeat(auto-fit,minmax(11rem,1fr));gap:.8rem;margin:.8rem 0}
.device{display:block;text-align:center;padding:1.2rem .8rem;border:2px solid var(--line);border-radius:14px;background:#fff;color:var(--ink);text-decoration:none;font-size:1.15rem;font-weight:600}
.device small{display:block;font-weight:400;color:var(--muted);margin-top:.2rem}.device:hover{border-color:var(--brand)}.device.sel{border-color:var(--brand);background:#e9f5f1}
.details{display:grid;grid-template-columns:repeat(auto-fit,minmax(13rem,1fr));gap:.8rem;margin:.8rem 0}
.detail{border:1px solid var(--line);border-radius:12px;padding:.8rem 1rem;background:#fbfcfc}.detail .k{font-size:.85rem;text-transform:uppercase;letter-spacing:.08em;color:var(--muted)}
.detail .v{font-family:ui-monospace,Menlo,Consolas,monospace;font-size:1.25rem;font-weight:700;word-break:break-all;user-select:all}
ol.steps-big{font-size:1.15rem;line-height:1.6;padding-left:1.6rem}ol.steps-big li{margin:.55rem 0;padding-left:.3rem}
ol.steps-big code{font-size:1.1rem;font-weight:700;background:#fffbe6;border:1px dashed #d4a017;padding:.1rem .4rem;user-select:all}
.mine .links a{margin-right:1rem}
"#;

/// The devices the guide has step-by-step words for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// iPhone or iPad.
    Iphone,
    /// Android phone or tablet.
    Android,
    /// Windows PC.
    Windows,
    /// Mac.
    Mac,
}

impl Device {
    /// Every device, in the order shown.
    pub const ALL: [Device; 4] = [Device::Iphone, Device::Android, Device::Windows, Device::Mac];

    /// The `?device=` word.
    pub fn slug(self) -> &'static str {
        match self {
            Device::Iphone => "iphone",
            Device::Android => "android",
            Device::Windows => "windows",
            Device::Mac => "mac",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        Device::ALL.into_iter().find(|d| d.slug() == word)
    }

    fn name(self) -> &'static str {
        match self {
            Device::Iphone => "iPhone or iPad",
            Device::Android => "Android phone or tablet",
            Device::Windows => "Windows computer",
            Device::Mac => "Mac",
        }
    }

    fn short(self) -> &'static str {
        match self {
            Device::Iphone => "iPhone / iPad",
            Device::Android => "Android",
            Device::Windows => "Windows",
            Device::Mac => "Mac",
        }
    }

    /// The device a `User-Agent` most likely belongs to. Used only to pre-select a button
    /// on this page; it is not stored.
    pub fn guess(user_agent: &str) -> Option<Self> {
        if user_agent.contains("iPhone") || user_agent.contains("iPad") {
            Some(Device::Iphone)
        } else if user_agent.contains("Android") {
            Some(Device::Android)
        } else if user_agent.contains("Windows") {
            Some(Device::Windows)
        } else if user_agent.contains("Macintosh") || user_agent.contains("Mac OS X") {
            Some(Device::Mac)
        } else {
            None
        }
    }
}

/// The customer's handle in `/c/<handle>`: their proxy username when it is safe in a path,
/// else the container's id.
pub fn handle(c: &Container) -> &str {
    let u = c.proxy_username.as_str();
    if !u.is_empty() && u.len() <= 64 && u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        u
    } else {
        &c.id
    }
}

/// The address of a customer's private site.
pub fn address(c: &Container) -> String {
    format!("/c/{}", handle(c))
}

/// The portal address of a customer's relayed private site (`/md/<handle>/`).
pub fn site_address(c: &Container) -> String {
    format!("/md/{}/", handle(c))
}

/// The four details as the steps quote them; the password only when revealed.
struct Details<'a> {
    host: &'a str,
    port: u16,
    username: &'a str,
    password: Option<&'a str>,
}

impl Details<'_> {
    fn password(&self) -> Markup {
        html! {
            @match self.password {
                Some(p) => { code { (p) } }
                None => { "your password (press " strong { "Show my password" } " in step 2 to see it)" }
            }
        }
    }
}

fn steps(device: Device, d: &Details<'_>) -> Markup {
    html! {
        ol.steps-big {
            @match device {
                Device::Iphone => {
                    li { "Open the " strong { "Settings" } " app (the grey cog)." }
                    li { "Tap " strong { "Wi-Fi" } "." }
                    li { "Tap the blue " strong { "ⓘ" } " next to the Wi-Fi name that has a tick beside it." }
                    li { "Scroll to the very bottom and tap " strong { "Configure Proxy" } "." }
                    li { "Tap " strong { "Manual" } "." }
                    li { "In " strong { "Server" } " type " code { (d.host) } }
                    li { "In " strong { "Port" } " type " code { (d.port) } }
                    li { "Turn on the " strong { "Authentication" } " switch." }
                    li { "In " strong { "Username" } " type " code { (d.username) } }
                    li { "In " strong { "Password" } " type " (d.password()) }
                    li { "Tap " strong { "Save" } " at the top right. You are done on this device." }
                }
                Device::Android => {
                    li { "Open the " strong { "Settings" } " app." }
                    li { "Tap " strong { "Network & internet" } " (on a Samsung it is called " strong { "Connections" } "), then " strong { "Wi-Fi" } " or " strong { "Internet" } "." }
                    li { "Tap the " strong { "cog" } " next to the Wi-Fi name you are connected to." }
                    li { "Tap the " strong { "pencil" } " or " strong { "Edit" } ", then " strong { "Advanced options" } " or " strong { "View more" } "." }
                    li { "Tap " strong { "Proxy" } " and choose " strong { "Manual" } "." }
                    li { "In " strong { "Proxy hostname" } " type " code { (d.host) } }
                    li { "In " strong { "Proxy port" } " type " code { (d.port) } }
                    li { "Tap " strong { "Save" } "." }
                    li { "Open " strong { "Chrome" } " and go to any website. A box asks you to sign in." }
                    li { "In " strong { "Username" } " type " code { (d.username) } }
                    li { "In " strong { "Password" } " type " (d.password()) " and tap " strong { "Sign in" } ". You are done on this device." }
                }
                Device::Windows => {
                    li { "Click the " strong { "Start" } " button, then " strong { "Settings" } " (the cog)." }
                    li { "Click " strong { "Network & internet" } ", then " strong { "Proxy" } "." }
                    li { "Under " strong { "Manual proxy setup" } " click " strong { "Set up" } " and turn on " strong { "Use a proxy server" } "." }
                    li { "In " strong { "Proxy IP address" } " type " code { (d.host) } }
                    li { "In " strong { "Port" } " type " code { (d.port) } }
                    li { "Click " strong { "Save" } "." }
                    li { "Open your web browser and go to any website. A box asks you to sign in." }
                    li { "In " strong { "Username" } " type " code { (d.username) } }
                    li { "In " strong { "Password" } " type " (d.password()) " and click " strong { "Sign in" } ". You are done on this computer." }
                }
                Device::Mac => {
                    li { "Click the " strong { "Apple" } " logo at the top left, then " strong { "System Settings" } "." }
                    li { "Click " strong { "Network" } ", click your connection (usually " strong { "Wi-Fi" } "), then click " strong { "Details…" } "." }
                    li { "Click " strong { "Proxies" } "." }
                    li { "Turn on " strong { "Web proxy (HTTP)" } "." }
                    li { "In " strong { "Server" } " type " code { (d.host) } " and in " strong { "Port" } " type " code { (d.port) } }
                    li { "Turn on " strong { "Proxy server requires password" } "." }
                    li { "In " strong { "Username" } " type " code { (d.username) } " and in " strong { "Password" } " type " (d.password()) }
                    li { "Turn on " strong { "Secure web proxy (HTTPS)" } " and type the same five things again." }
                    li { "Click " strong { "OK" } ". You are done on this Mac." }
                }
            }
        }
    }
}

/// The "did it work?" panel; also served alone for htmx polling.
pub fn check_fragment(c: &Content, base: &str, v: VerifyState) -> Markup {
    let poll = if c.is_preview() { format!("{base}/check?preview=1") } else { format!("{base}/check") };
    html! {
        div #check hx-get=(poll) hx-trigger="every 4s" hx-swap="outerHTML" {
            @if !v.reachable {
                p.big { (c.slot_line("PRIVATE-CHECK-STARTING")) }
            } @else if v.classes > 0 {
                div.ok { p.big { (c.slot_inline("PRIVATE-CHECK-WORKS")) } }
                // Stays in code: it states that everything starts switched off (information architecture, section 7).
                p.big { "Websites will not open yet. That is on purpose: everything starts switched off, so nothing passes or is recorded until you say so." }
                p.big { (c.slot_inline("PRIVATE-CHECK-WORKS-NEXT")) }
                p { a.btn href="/app" { "Open my dashboard" } }
            } @else {
                p.big { (c.slot_line("PRIVATE-CHECK-WAITING")) }
                p.big { (c.slot_inline("PRIVATE-CHECK-WAITING-NORMAL")) }
            }
            p { a.btn.secondary.small href=(base) { "Check again" } }
        }
    }
}

/// `/c/<handle>` — the private site's page.
#[allow(clippy::too_many_arguments)]
pub fn private_page(content: &Content, user: &User, csrf: &str, c: &Container, device: Option<Device>, guessed: bool, password: Option<&str>, verify: VerifyState, site: crate::site::SiteLink) -> Markup {
    let base = address(c);
    let details = Details { host: &c.proxy_host, port: c.proxy_port, username: &c.proxy_username, password };
    let local_only = matches!(c.proxy_host.as_str(), "localhost" | "127.0.0.1" | "::1");
    layout(
        "Your private site",
        Some(user),
        Some(csrf),
        html! {
            div.mine {
                h1 { (content.slot_line("PRIVATE-TITLE")) }
                p.big { (content.slot_line("PRIVATE-INTRO")) }
                @if local_only {
                    div.notice { "The server address below is " code { (c.proxy_host) } ", which only works on the computer that runs MineDefender. Other devices need the service's public address; whoever runs this service has to set it." }
                }

                section.band {
                    h2 { span.n { "1" } (content.slot_line("PRIVATE-STEP-1-TITLE")) }
                    @if guessed { @if let Some(d) = device { p.big { "We think you are using this right now: " strong { (d.name()) } ". It is chosen for you. Pick another if you are setting up a different device." } } }
                    div.devices {
                        @for d in Device::ALL {
                            a class=(if device == Some(d) { "device sel" } else { "device" }) href=(format!("{base}?device={}", d.slug())) { (d.short()) }
                        }
                    }
                    p.muted { "Something else, such as Firefox or Linux? See " a href="/setup" { "all the instructions" } "." }
                }

                @if let Some(d) = device {
                    section.band {
                        h2 { span.n { "2" } (content.slot_line("PRIVATE-STEP-2-TITLE")) }
                        p.big { (content.slot_line("PRIVATE-STEP-2-INTRO")) }
                        div.details {
                            div.detail { div.k { "Server" } div.v { (c.proxy_host) } }
                            div.detail { div.k { "Port" } div.v { (c.proxy_port) } }
                            div.detail { div.k { "Username" } div.v { (c.proxy_username) } }
                            div.detail {
                                div.k { "Password" }
                                @match password {
                                    Some(p) => { div.v { (p) } }
                                    None => { div.v { "••••••••" } }
                                }
                            }
                        }
                        @if password.is_some() {
                            div.notice { "Your password is showing. It appears inside the steps below too. This viewing was noted in your account's record." }
                        } @else {
                            form method="post" action=(format!("{base}/reveal")) {
                                input type="hidden" name="csrf" value=(csrf);
                                input type="hidden" name="device" value=(d.slug());
                                button.btn type="submit" { "Show my password" }
                            }
                            p.muted { "Each time you show it, a note is added to your account's record." }
                        }
                    }

                    section.band {
                        h2 { span.n { "3" } (content.slot_line_with("PRIVATE-STEP-3-TITLE", &[("{device}", d.name())])) }
                        (steps(d, &details))
                        p.muted { (content.slot_line("PRIVATE-STEP-3-NOTE")) }
                    }

                    section.band {
                        h2 { span.n { "4" } (content.slot_line("PRIVATE-STEP-4-TITLE")) }
                        (check_fragment(content, &base, verify))
                    }
                }

                p.links {
                    (crate::site::site_notice(site, c))
                    a href="/app" { "My dashboard" }
                    a href="/learn" { "Lessons" }
                    a href="/help" { "Help" }
                    a href="/account" { "My account" }
                }
            }
        },
    )
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// The logged-in user's live container when `handle` is theirs; 404 for anyone else's (or an
/// unknown) handle, a redirect to the user's next step when they have no container.
fn own_container(state: &AppState, user: &User, wanted: &str) -> Result<Result<Container, ()>, AppError> {
    match state.store().live_container_for_user(&user.id)? {
        Some(c) if handle(&c) == wanted => Ok(Ok(c)),
        Some(_) => Err(AppError::NotFound),
        None => Ok(Err(())),
    }
}

#[derive(Debug, Deserialize)]
struct DeviceQuery {
    device: Option<String>,
    preview: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PreviewQuery {
    preview: Option<String>,
}

/// `GET /my` — forward to the user's private site, or to their next step without one.
async fn my(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    Ok(Redirect::to(&home_for(&state, &user.user).await?).into_response())
}

/// `GET /c/{handle}[?device=]` — the private site.
async fn private_home(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(wanted): Path<String>,
    Query(q): Query<DeviceQuery>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let Ok(c) = own_container(&state, &user.user, &wanted)? else {
        return Ok(Redirect::to(&home_for(&state, &user.user).await?).into_response());
    };
    let chosen = q.device.as_deref().and_then(Device::parse);
    let guess = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).and_then(Device::guess);
    let device = chosen.or(guess);
    let verify = verify_state(&state, &c.hosting_customer_id).await;
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    let site = crate::site::site_link(&state, &c).await;
    Ok(private_page(&content, &user.user, user.csrf(), &c, device, chosen.is_none() && guess.is_some(), None, verify, site).into_response())
}

#[derive(Debug, Deserialize)]
struct RevealForm {
    #[serde(default)]
    csrf: Option<String>,
    #[serde(default)]
    device: Option<String>,
}

/// `POST /c/{handle}/reveal` (CSRF) — the same page with the password shown; audited.
async fn private_reveal(State(state): State<AppState>, user: CurrentUser, Path(wanted): Path<String>, Form(f): Form<RevealForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let Ok(c) = own_container(&state, &user.user, &wanted)? else {
        return Ok(Redirect::to(&home_for(&state, &user.user).await?).into_response());
    };
    let rec = state.hosting().status(&c.hosting_customer_id, true).await?;
    state.store().audit(Some(&user.user.id), "proxy_password.revealed", Some("private site"))?;
    let device = f.device.as_deref().and_then(Device::parse).or(Some(Device::Iphone));
    let verify = verify_state(&state, &c.hosting_customer_id).await;
    let content = page_content(&state, Some(&user.user), None)?;
    Ok(private_page(&content, &user.user, user.csrf(), &c, device, false, rec.proxy.password.as_deref(), verify, crate::site::SiteLink::from_word(&rec.site.status)).into_response())
}

/// `GET /c/{handle}/check` — the step-4 fragment (htmx polling).
async fn private_check(State(state): State<AppState>, user: CurrentUser, Path(wanted): Path<String>, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    let Ok(c) = own_container(&state, &user.user, &wanted)? else { return Err(AppError::NotFound) };
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    Ok(check_fragment(&content, &address(&c), verify_state(&state, &c.hosting_customer_id).await).into_response())
}

/// The routes of this module, merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/my", get(my))
        .route("/c/{handle}", get(private_home))
        .route("/c/{handle}/reveal", post(private_reveal))
        .route("/c/{handle}/check", get(private_check))
}
