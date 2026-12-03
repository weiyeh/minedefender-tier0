//! The portal relay to a customer's private site: `/md/{username}` and `/md/{username}/{path}`
//! (`contracts/site/README.md` section 7).
//!
//! The browser talks only to the portal. The portal checks that the logged-in user owns the
//! handle, checks the CSRF header on every write, and passes method, path, query,
//! `Content-Type` and body to the hosting relay (`ANY /v1/customers/{id}/site[/{path}]`).
//! Nothing else of the request goes on (no cookie, no `Authorization`, no custom header), and
//! nothing but status, `Content-Type` and body comes back; the portal adds its own four
//! security headers. The raw path and query come straight from the request URI and are
//! forwarded untouched: this module neither decodes, normalises nor re-encodes them (hosting
//! does the allowlist).
//!
//! Only the root document (`GET /md/{username}/` answering 200 `text/html`) has the literal
//! `__MD_CSRF__` replaced by the session's CSRF token, which `site.js` sends back as
//! `X-CSRF-Token` on every request.

use crate::error::AppError;
use crate::handlers::{home_for, CurrentUser};
use crate::private::handle;
use crate::store::Container;
use crate::views::CSS;
use crate::AppState;
use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::Router;
use maud::{html, PreEscaped, DOCTYPE};
use serde_json::{json, Value};

/// The largest request body relayed (the hosting relay and the site have the same cap).
pub const MAX_SITE_BODY: usize = 64 * 1024;
/// What the site's page carries where the session's CSRF token goes.
pub const CSRF_PLACEHOLDER: &str = "__MD_CSRF__";
/// The header the browser sends the token in.
pub const CSRF_HEADER: &str = "x-csrf-token";
/// The policy on every relayed answer: the site loads only its own files, no inline script.
pub const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

/// The routes of this module, merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/md/{username}", get(add_slash))
        .route("/md/{username}/", get(relay).post(relay).put(relay).delete(relay))
        .route("/md/{username}/{*path}", get(relay).post(relay).put(relay).delete(relay))
}

/// What the portal does with the customer's private site, from hosting's `site.status`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SiteLink {
    /// `healthy` or `starting`: land on it and link to it.
    Available,
    /// `unhealthy`: no link; the pages say it is not answering.
    NotAnswering,
    /// `absent`, an unknown word, or hosting did not answer: as if there were no site.
    #[default]
    None,
}

impl SiteLink {
    /// Read a hosting status word.
    pub fn from_word(word: &str) -> Self {
        match word {
            "healthy" | "starting" => Self::Available,
            "unhealthy" => Self::NotAnswering,
            _ => Self::None,
        }
    }
}

/// The customer's site as the pages treat it. A hosting that does not answer counts as no site.
pub(crate) async fn site_link(state: &AppState, c: &Container) -> SiteLink {
    match state.hosting().site_status(&c.hosting_customer_id).await {
        Ok(word) => SiteLink::from_word(&word),
        Err(e) => {
            tracing::warn!(error = %e, "site status unavailable; treating as no site");
            SiteLink::None
        }
    }
}

/// The link to the site, or the one fixed sentence when it is not answering; nothing otherwise.
pub(crate) fn site_notice(site: SiteLink, c: &Container) -> maud::Markup {
    html! {
        @match site {
            SiteLink::Available => { a href=(crate::private::site_address(c)) { "Open my private site" } }
            SiteLink::NotAnswering => { span.muted { "Your private site is not answering right now. Your proxy and your dashboard still work." } }
            SiteLink::None => {}
        }
    }
}

/// `(username, tail)` of `/md/{username}{tail}`, both raw: the tail is empty or starts with `/`.
fn split_target(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("/md/")?;
    Some(match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    })
}

/// `GET /md/{username}` → 308 to `/md/{username}/`, query kept.
async fn add_slash(_user: CurrentUser, req: Request) -> Result<Response, AppError> {
    let uri = req.uri();
    let mut to = format!("{}/", uri.path());
    if let Some(q) = uri.query() {
        to.push('?');
        to.push_str(q);
    }
    Ok(Redirect::permanent(&to).into_response())
}

/// `Content-Type`, `X-Content-Type-Options`, ... : the four headers of every relayed answer.
fn secured(status: StatusCode, content_type: &str, body: impl Into<Body>) -> Response {
    let mut resp = Response::new(body.into());
    *resp.status_mut() = status;
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(content_type).unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

fn is_html(content_type: Option<&str>) -> bool {
    content_type.and_then(|c| c.split(';').next()).is_some_and(|m| m.trim().eq_ignore_ascii_case("text/html"))
}

/// Replace every occurrence of the placeholder in `body` with `token`.
fn inject_token(body: &[u8], token: &str) -> Vec<u8> {
    let needle = CSRF_PLACEHOLDER.as_bytes();
    let mut out = Vec::with_capacity(body.len() + 64);
    let mut i = 0;
    while i < body.len() {
        if body[i..].starts_with(needle) {
            out.extend_from_slice(token.as_bytes());
            i += needle.len();
        } else {
            out.push(body[i]);
            i += 1;
        }
    }
    out
}

/// The `error` code of an upstream JSON body, when it is a short lowercase word.
fn error_code(body: &[u8]) -> Option<String> {
    if body.len() > 4096 {
        return None;
    }
    let v: Value = serde_json::from_slice(body).ok()?;
    let code = v.get("error")?.as_str()?;
    (!code.is_empty() && code.len() <= 64 && code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')).then(|| code.to_owned())
}

/// A refusal rebuilt from the upstream status and error code only: a fixed sentence per
/// status, never the upstream text, so nothing identifying can pass through.
fn refusal(status: u16, code: Option<String>) -> Response {
    let st = StatusCode::from_u16(status).ok().filter(|s| s.as_u16() >= 300).unwrap_or(StatusCode::BAD_GATEWAY);
    let message = match st.as_u16() {
        400 => "the request was not accepted",
        403 => "that is not allowed",
        404 => "not found",
        409 => "that cannot be done now",
        413 => "the request body is too large",
        422 => "the request has an invalid value",
        502 => "the private site did not answer",
        _ => "the request failed",
    };
    match code {
        Some(code) => secured(st, "application/json", json!({ "error": code, "message": message }).to_string()),
        None => secured(st, "text/plain; charset=utf-8", message),
    }
}

/// The page shown while the private site is not answering yet; it reloads itself.
fn waiting_page(handle: &str) -> Response {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta http-equiv="refresh" content="3";
                title { "Starting — MineDefender" }
                style { (PreEscaped(CSS)) }
            }
            body {
                header.top { div.in { a.wordmark href="/" { "MineDefender" } nav { a href="/account" { "Account" } } } }
                main {
                    h1 { "Your private site is starting" }
                    p { "It is being made ready and will open by itself in a moment. This page reloads every few seconds. Your dashboard still works in the meantime." }
                    p { a.btn href=(format!("/c/{handle}")) { "Set up a device" } " " a.btn.secondary href="/app" { "Open my dashboard" } }
                }
            }
        }
    };
    let mut resp = page.into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

/// `GET|POST|PUT|DELETE /md/{username}[/{path}]`.
async fn relay(State(state): State<AppState>, user: CurrentUser, req: Request) -> Result<Response, AppError> {
    let (parts, body) = req.into_parts();
    let method = parts.method.clone();
    if !matches!(method, Method::GET | Method::POST | Method::PUT | Method::DELETE) {
        return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
    }
    // The raw path and query of the request line: never decoded, never normalised.
    let uri = &parts.uri;
    let Some((username, tail)) = split_target(uri.path()) else { return Err(AppError::NotFound) };
    let Some(c) = state.store().live_container_for_user(&user.user.id)? else {
        return Ok(Redirect::to(&home_for(&state, &user.user).await?).into_response());
    };
    // Owner only; the same answer for a handle that is someone else's and one that is nobody's.
    if username != handle(&c) {
        return Err(AppError::NotFound);
    }
    if method != Method::GET {
        user.check_csrf(parts.headers.get(CSRF_HEADER).and_then(|v| v.to_str().ok()))?;
    }
    if !(tail.is_empty() || tail.starts_with('/')) {
        return Err(AppError::NotFound);
    }
    let Ok(body) = axum::body::to_bytes(body, MAX_SITE_BODY).await else {
        return Ok(secured(StatusCode::PAYLOAD_TOO_LARGE, "text/plain; charset=utf-8", "the request body is too large"));
    };
    let content_type = parts.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).filter(|v| !v.is_empty());

    let r = state.hosting().site(&c.hosting_customer_id, method.clone(), tail, uri.query(), content_type, body).await?;

    let root_get = method == Method::GET && (tail.is_empty() || tail == "/");
    let code = if r.status >= 400 { error_code(&r.body) } else { None };
    if root_get && r.status == 404 && code.as_deref() == Some("site_disabled") {
        return Ok(Redirect::to("/app").into_response());
    }
    if root_get && r.status == 502 && code.as_deref() == Some("site_unavailable") {
        return Ok(waiting_page(handle(&c)));
    }
    if !(200..300).contains(&r.status) {
        return Ok(refusal(r.status, code));
    }
    let content_type = r.content_type.as_deref().unwrap_or("application/octet-stream");
    let status = StatusCode::from_u16(r.status).unwrap_or(StatusCode::BAD_GATEWAY);
    let body: Vec<u8> = if root_get && r.status == 200 && is_html(r.content_type.as_deref()) {
        // The token is hex, so it needs no escaping anywhere in the page; make sure.
        let token = user.csrf();
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(AppError::Internal("csrf token is not hex".to_owned()));
        }
        inject_token(&r.body, token)
    } else {
        r.body.to_vec()
    };
    Ok(secured(status, content_type, Bytes::from(body)))
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn target_is_split_raw() {
        assert_eq!(split_target("/md/md-abc/"), Some(("md-abc", "/")));
        assert_eq!(split_target("/md/md-abc"), Some(("md-abc", "")));
        assert_eq!(split_target("/md/md-abc/a/%2e%2e/b"), Some(("md-abc", "/a/%2e%2e/b")));
        assert_eq!(split_target("/md/md-abc//x"), Some(("md-abc", "//x")));
        assert_eq!(split_target("/other"), None);
    }

    #[test]
    fn every_placeholder_is_replaced_and_nothing_else() {
        let out = inject_token(b"a __MD_CSRF__ b __MD_CSRF__ __MD_CSRF c", "abc123");
        assert_eq!(String::from_utf8(out).expect("utf8"), "a abc123 b abc123 __MD_CSRF c");
    }

    #[test]
    fn upstream_error_codes_are_short_words_only() {
        assert_eq!(error_code(br#"{"error":"site_disabled","message":"x"}"#).as_deref(), Some("site_disabled"));
        assert_eq!(error_code(br#"{"error":"has space"}"#), None);
        assert_eq!(error_code(b"plain"), None);
    }
}
