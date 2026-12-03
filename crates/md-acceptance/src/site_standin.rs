//! The acceptance stand-in of a customer's private site container
//! (`contracts/site/README.md`, increment 3): a small in-process HTTP server
//! that implements §3 (the site token on every request but the health check)
//! and §4 (the page, the assets, the JSON API, the `/ui/…` fragments) and
//! reaches the customer's **real** in-process box at `MD_BOX_URL` with
//! `MD_MGMT_TOKEN` for every box-backed route — so a switch changed through
//! the site really lands in the box's switchboard and its hash-chained audit
//! log (§8: the site adds nothing of its own to the chain).
//!
//! The real image (PocketBase + hooks, `backend/site/`) is verified by
//! `scripts/site-test.sh`; this stand-in proves the relay chain browser →
//! portal → hosting → site → box. It keeps preferences and devices in
//! memory and records every request it served (the "records no call"
//! assertions of a refused path read [`SiteStandIn::calls`]).
//!
//! The `/ui/…` fragments are minimal: each carries its stable root id and the
//! data as escaped text. They are not a rendering of the real pages.

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::Response;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The three fixed statements (`contracts/site/README.md` §5), verbatim.
pub const RECORDED: [&str; 3] = [
    "Which server was contacted (its name and port).",
    "When the connection started and ended.",
    "How many bytes went each way.",
];
/// `not_recorded` of §5.
pub const NOT_RECORDED: [&str; 3] = [
    "Nothing inside the connection: no page contents, messages, searches, passwords or form entries.",
    "Not the address of the page you opened, only the server's name.",
    "Nothing at all for a class whose capture switch is off.",
];
/// `not_covered` of §5.
pub const NOT_COVERED: [&str; 3] = [
    "Devices you have not pointed at your private proxy.",
    "A phone's traffic over mobile data; the proxy setting applies to Wi-Fi only.",
    "Apps and devices that ignore the proxy setting, such as many smart TVs and games consoles.",
];

/// One request the stand-in served (the health check is not recorded).
#[derive(Clone, Debug)]
pub struct SiteCall {
    /// HTTP method.
    pub method: String,
    /// Path and query as received.
    pub target: String,
    /// Whether it carried the right site token.
    pub authorised: bool,
}

/// Container name → management base URL of every live box (shared with the runtime).
pub type BoxBases = Arc<Mutex<BTreeMap<String, String>>>;

struct Inner {
    site_token: String,
    box_name: String,
    mgmt_token: String,
    box_bases: BoxBases,
    http: reqwest::Client,
    calls: Mutex<Vec<SiteCall>>,
    prefs: Mutex<Value>,
    devices: Mutex<Vec<Value>>,
}

/// A running stand-in: its handle is what the runtime keeps per `-site` container.
pub struct SiteStandIn {
    inner: Arc<Inner>,
    /// `http://127.0.0.1:<port>` (the handle's `mgmt_base_url`).
    pub base: String,
    task: tokio::task::JoinHandle<()>,
}

impl SiteStandIn {
    /// Start a stand-in for a container whose environment is `MD_SITE_TOKEN`, `MD_MGMT_TOKEN`
    /// and `MD_BOX_URL`.
    pub async fn start(site_token: String, mgmt_token: String, box_url: String, box_bases: BoxBases) -> anyhow::Result<Self> {
        // `http://md-customer-<id>:8080` → the container name the runtime knows the box by.
        let box_name = box_url.trim_start_matches("http://").split(':').next().unwrap_or("").to_owned();
        let http = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(5)).build()?;
        let inner = Arc::new(Inner {
            site_token,
            box_name,
            mgmt_token,
            box_bases,
            http,
            calls: Mutex::new(Vec::new()),
            prefs: Mutex::new(json!({ "display_name": "", "default_device": "", "notify_new_class": true })),
            devices: Mutex::new(Vec::new()),
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let base = format!("http://{}", listener.local_addr()?);
        let app = axum::Router::new().fallback(handle).with_state(inner.clone());
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Ok(Self { inner, base, task })
    }

    /// Every request served so far, oldest first.
    pub fn calls(&self) -> Vec<SiteCall> {
        self.inner.calls.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// The site token this stand-in was started with (the suite checks that
    /// it never reaches a browser).
    pub fn token(&self) -> &str {
        &self.inner.site_token
    }

    /// Stop serving.
    pub fn stop(&self) {
        self.task.abort();
    }
}

impl Drop for SiteStandIn {
    fn drop(&mut self) {
        self.task.abort();
    }
}

// ----- plumbing ---------------------------------------------------------------------

fn json_resp(status: u16, v: &Value) -> Response {
    let mut r = Response::new(Body::from(v.to_string()));
    *r.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json; charset=utf-8"));
    r
}

fn err(status: u16, code: &str, message: &str) -> Response {
    json_resp(status, &json!({ "error": code, "message": message }))
}

fn typed(status: u16, content_type: &'static str, body: String) -> Response {
    let mut r = Response::new(Body::from(body));
    *r.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    r
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn fragment(root: &str, body: &str) -> Response {
    typed(200, "text/html; charset=utf-8", format!("<div id=\"{root}\">{body}</div>"))
}

fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        diff |= usize::from(a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0));
    }
    diff == 0
}

fn class_ok(c: &str) -> bool {
    (1..=253).contains(&c.len()) && !c.contains("..") && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b':' | b'-'))
}

fn is_uuid(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn control_free(s: &str) -> bool {
    !s.chars().any(char::is_control)
}

fn form_decode(body: &[u8]) -> BTreeMap<String, String> {
    fn dec(s: &str) -> String {
        let b = s.replace('+', " ");
        let bytes = b.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                if let Ok(v) = u8::from_str_radix(&b[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }
    String::from_utf8_lossy(body)
        .split('&')
        .filter_map(|kv| kv.split_once('=').map(|(k, v)| (dec(k), dec(v))))
        .collect()
}

impl Inner {
    /// The management base URL of the box named in `MD_BOX_URL`, as the runtime knows it.
    fn box_base(&self) -> Option<String> {
        self.box_bases.lock().unwrap_or_else(|e| e.into_inner()).get(&self.box_name).cloned()
    }

    /// One call to the box. `Err(())` = the box did not answer. `Ok((status, body))` otherwise.
    async fn box_call(&self, method: Method, path: &str, body: Option<&Value>) -> Result<(u16, Value), ()> {
        let base = self.box_base().ok_or(())?;
        let mut req = self.http.request(method, format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'))).bearer_auth(&self.mgmt_token);
        if let Some(b) = body {
            req = req.json(b);
        }
        let resp = req.send().await.map_err(|_| ())?;
        let status = resp.status().as_u16();
        let text = resp.text().await.map_err(|_| ())?;
        Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
    }

    /// Box-backed JSON route: 2xx → the box's body; 400/404/409/422 → the box's own error;
    /// anything else (down, 5xx, 401, 403, unexpected) → `502 box_unavailable`.
    async fn boxed(&self, method: Method, path: &str, body: Option<&Value>) -> Response {
        match self.box_call(method, path, body).await {
            Ok((s, v)) if (200..300).contains(&s) => json_resp(s, &v),
            Ok((s @ (400 | 404 | 409 | 422), v)) => {
                let code = v.get("error").and_then(Value::as_str).filter(|c| c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')).unwrap_or("rejected");
                err(s, code, "the private service did not accept that")
            }
            _ => err(502, "box_unavailable", "the private service is not answering"),
        }
    }

    async fn status_json(&self) -> Value {
        let verify = self.box_call(Method::GET, "v1/audit/verify", None).await;
        let board = self.box_call(Method::GET, "v1/switchboard", None).await;
        let notices = self.box_call(Method::GET, "v1/notices", None).await;
        match (verify, board, notices) {
            (Ok((200, v)), Ok((200, b)), Ok((200, n))) => json!({
                "box_reachable": true,
                "audit": { "ok": v.get("ok").and_then(Value::as_bool).unwrap_or(false), "length": v.get("length").and_then(Value::as_u64).unwrap_or(0) },
                "classes": b.as_object().map_or(0, Map::len),
                "pending_notices": n.as_array().map_or(0, Vec::len),
            }),
            _ => json!({ "box_reachable": false, "audit": null, "classes": 0, "pending_notices": 0 }),
        }
    }

    fn prefs_get(&self) -> Value {
        self.prefs.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Partial update; `Err` = invalid.
    fn prefs_put(&self, patch: &Value) -> Result<Value, ()> {
        let obj = patch.as_object().ok_or(())?;
        let mut next = self.prefs_get();
        for (k, v) in obj {
            match (k.as_str(), v) {
                ("display_name", Value::String(s)) if s.chars().count() <= 64 && control_free(s) => next[k] = v.clone(),
                ("default_device", Value::String(s)) if matches!(s.as_str(), "iphone" | "android" | "windows" | "mac" | "") => next[k] = v.clone(),
                ("notify_new_class", Value::Bool(_)) => next[k] = v.clone(),
                _ => return Err(()),
            }
        }
        *self.prefs.lock().unwrap_or_else(|e| e.into_inner()) = next.clone();
        Ok(next)
    }

    fn devices_get(&self) -> Value {
        json!({ "devices": self.devices.lock().unwrap_or_else(|e| e.into_inner()).clone() })
    }

    /// `Ok(device)`, `Err(true)` = too many, `Err(false)` = invalid.
    fn device_add(&self, body: &Value) -> Result<Value, bool> {
        let name = body.get("name").and_then(Value::as_str).ok_or(false)?;
        let kind = body.get("kind").and_then(Value::as_str).ok_or(false)?;
        if !(1..=64).contains(&name.chars().count()) || !control_free(name) || !matches!(kind, "phone" | "tablet" | "computer" | "tv" | "other") {
            return Err(false);
        }
        let mut devices = self.devices.lock().unwrap_or_else(|e| e.into_inner());
        if devices.len() >= 50 {
            return Err(true);
        }
        let id: String = uuid::Uuid::new_v4().simple().to_string().chars().take(16).collect();
        let d = json!({ "id": id, "name": name, "kind": kind, "added_at": md_core::time::now_rfc3339() });
        devices.push(d.clone());
        Ok(d)
    }

    fn device_delete(&self, id: &str) -> bool {
        let mut devices = self.devices.lock().unwrap_or_else(|e| e.into_inner());
        let before = devices.len();
        devices.retain(|d| d.get("id").and_then(Value::as_str) != Some(id));
        devices.len() != before
    }
}

const PAGE: &str = "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"md-csrf\" content=\"__MD_CSRF__\">\n<title>My private site</title>\n<link rel=\"stylesheet\" href=\"assets/site.css\">\n<script src=\"assets/htmx.min.js\"></script><script src=\"assets/site.js\"></script></head>\n<body><main><h1>My private site</h1>\n<p>Everything starts switched off. A new kind of connection is refused until you allow it.</p>\n<p>The hosted plan never sells your data.</p>\n<div id=\"md-status\" hx-get=\"ui/status\" hx-trigger=\"load\"></div>\n<div id=\"md-notices\" hx-get=\"ui/notices\" hx-trigger=\"load\"></div>\n<div id=\"md-switchboard\" hx-get=\"ui/switchboard\" hx-trigger=\"load\"></div>\n<div id=\"md-activity\" hx-get=\"ui/activity\" hx-trigger=\"load\"></div>\n<div id=\"md-tracker\" hx-get=\"ui/tracker\" hx-trigger=\"load\"></div>\n<div id=\"md-devices\" hx-get=\"ui/devices\" hx-trigger=\"load\"></div>\n<div id=\"md-preferences\" hx-get=\"ui/preferences\" hx-trigger=\"load\"></div>\n</main></body></html>\n";

const SITE_JS: &str = "document.addEventListener('htmx:configRequest',function(e){var m=document.querySelector('meta[name=md-csrf]');if(m){e.detail.headers['X-CSRF-Token']=m.content;}});\n";

fn headers_token(h: &HeaderMap) -> Option<String> {
    h.get("x-md-site-token").and_then(|v| v.to_str().ok()).map(str::to_owned)
}

// ----- the router -------------------------------------------------------------------

async fn handle(State(s): State<Arc<Inner>>, req: Request) -> Response {
    let (parts, body) = req.into_parts();
    let method = parts.method.clone();
    let path = parts.uri.path().to_owned();
    let query = parts.uri.query().map(str::to_owned);
    // Health: no token, not recorded.
    if method == Method::GET && path == "/api/health" {
        return json_resp(200, &json!({ "code": 200, "message": "API is healthy.", "data": {} }));
    }
    let authorised = headers_token(&parts.headers).is_some_and(|t| ct_eq(&t, &s.site_token));
    s.calls.lock().unwrap_or_else(|e| e.into_inner()).push(SiteCall {
        method: method.to_string(),
        target: parts.uri.path_and_query().map(|p| p.as_str().to_owned()).unwrap_or_else(|| path.clone()),
        authorised,
    });
    if !authorised {
        return err(401, "unauthorized", "a valid site token is required");
    }
    let Ok(body) = axum::body::to_bytes(body, 64 * 1024).await else {
        return err(413, "body_too_large", "the request body is over 64 KiB");
    };
    let segs: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let json_body = || serde_json::from_slice::<Value>(&body).ok();
    let q = query.as_deref();

    match (method.as_str(), segs.as_slice()) {
        ("GET", [""]) => typed(200, "text/html; charset=utf-8", PAGE.to_owned()),
        ("GET", ["assets", file]) => {
            if !(1..=64).contains(&file.len()) || !file.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')) {
                return err(422, "invalid_asset", "invalid file name");
            }
            match *file {
                "site.js" => typed(200, "text/javascript; charset=utf-8", SITE_JS.to_owned()),
                "htmx.min.js" => typed(200, "text/javascript; charset=utf-8", "/* htmx stand-in */\n".to_owned()),
                "site.css" => typed(200, "text/css; charset=utf-8", "body{font-family:sans-serif}\n".to_owned()),
                _ => err(404, "not_found", "not found"),
            }
        }
        // ----- JSON API -----
        ("GET", ["api", "md", "status"]) => json_resp(200, &s.status_json().await),
        ("GET", ["api", "md", "switchboard"]) => s.boxed(Method::GET, "v1/switchboard", None).await,
        ("PUT", ["api", "md", "switchboard", class]) => {
            if !class_ok(class) {
                return err(422, "invalid_class", "invalid class");
            }
            let Some(v) = json_body().filter(Value::is_object) else { return err(422, "invalid_switch", "a JSON object is required") };
            let obj = v.as_object().cloned().unwrap_or_default();
            if obj.is_empty() || obj.keys().any(|k| k != "egress" && k != "capture") {
                return err(422, "not_available_on_hosted", "only egress and capture can be changed here");
            }
            if obj.values().any(|x| !x.is_boolean()) {
                return err(422, "invalid_switch", "egress and capture must be true or false");
            }
            s.boxed(Method::PUT, &format!("v1/switchboard/{class}"), Some(&v)).await
        }
        ("GET", ["api", "md", "notices"]) => s.boxed(Method::GET, "v1/notices", None).await,
        ("POST", ["api", "md", "notices", id, action]) => {
            if !is_uuid(id) {
                return err(422, "invalid_notice_id", "invalid notice id");
            }
            if !matches!(*action, "enable_egress" | "enable_capture") {
                return err(422, "invalid_action", "invalid action");
            }
            s.boxed(Method::POST, &format!("v1/notices/{id}/{action}"), None).await
        }
        ("GET", ["api", "md", "activity"]) => {
            let limit = match q.and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("limit="))) {
                None => 20,
                Some(l) => match l.parse::<u32>() {
                    Ok(n) if (1..=100).contains(&n) => n,
                    _ => return err(422, "invalid_limit", "limit must be 1 to 100"),
                },
            };
            s.boxed(Method::GET, &format!("v1/activity?limit={limit}"), None).await
        }
        ("POST", ["api", "md", "activity", seq_s, "undo"]) => {
            if seq_s.is_empty() || !seq_s.bytes().all(|b| b.is_ascii_digit()) || seq_s.len() > 18 {
                return err(422, "invalid_seq", "invalid sequence number");
            }
            s.boxed(Method::POST, &format!("v1/activity/{seq_s}/undo"), None).await
        }
        ("GET", ["api", "md", "tracker"]) => s.boxed(Method::GET, "v1/education/tracker-view", None).await,
        ("GET", ["api", "md", "coverage"]) => json_resp(200, &json!({ "recorded": RECORDED, "not_recorded": NOT_RECORDED, "not_covered": NOT_COVERED })),
        ("GET", ["api", "md", "preferences"]) => json_resp(200, &s.prefs_get()),
        ("PUT", ["api", "md", "preferences"]) => match json_body().and_then(|v| s.prefs_put(&v).ok()) {
            Some(p) => json_resp(200, &p),
            None => err(422, "invalid_preferences", "invalid preferences"),
        },
        ("GET", ["api", "md", "devices"]) => json_resp(200, &s.devices_get()),
        ("POST", ["api", "md", "devices"]) => match json_body().map(|v| s.device_add(&v)) {
            Some(Ok(d)) => json_resp(201, &d),
            Some(Err(true)) => err(409, "too_many_devices", "at most 50 devices"),
            _ => err(422, "invalid_device", "invalid device"),
        },
        ("DELETE", ["api", "md", "devices", id]) => {
            if !(1..=32).contains(&id.len()) || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
                return err(422, "invalid_device_id", "invalid device id");
            }
            if s.device_delete(id) {
                let mut r = Response::new(Body::empty());
                *r.status_mut() = StatusCode::NO_CONTENT;
                r
            } else {
                err(404, "not_found", "not found")
            }
        }
        ("GET", ["api", "md", "export"]) => json_resp(200, &json!({ "preferences": s.prefs_get(), "devices": s.devices_get()["devices"] })),
        // ----- fragments -----
        ("GET", ["ui", "status"]) => fragment("md-status", &escape(&s.status_json().await.to_string())),
        ("GET", ["ui", "notices"]) => ui_box(&s, "md-notices", "v1/notices").await,
        ("POST", ["ui", "notices", id, action]) => {
            if is_uuid(id) && matches!(*action, "enable_egress" | "enable_capture") {
                let _ = s.box_call(Method::POST, &format!("v1/notices/{id}/{action}"), None).await;
            }
            ui_box(&s, "md-notices", "v1/notices").await
        }
        ("GET", ["ui", "switchboard"]) => ui_box(&s, "md-switchboard", "v1/switchboard").await,
        ("PUT", ["ui", "switchboard", class]) => {
            let f = form_decode(&body);
            let gate = f.get("switch").map(String::as_str).unwrap_or("");
            let value = f.get("value").map(String::as_str) == Some("on");
            if class_ok(class) && matches!(gate, "egress" | "capture") {
                let _ = s.box_call(Method::PUT, &format!("v1/switchboard/{class}"), Some(&json!({ gate: value }))).await;
            }
            ui_box(&s, "md-switchboard", "v1/switchboard").await
        }
        ("GET", ["ui", "activity"]) => ui_box(&s, "md-activity", "v1/activity?limit=20").await,
        ("POST", ["ui", "activity", seq_s, "undo"]) => {
            if !seq_s.is_empty() && seq_s.bytes().all(|b| b.is_ascii_digit()) && seq_s.len() <= 18 {
                let _ = s.box_call(Method::POST, &format!("v1/activity/{seq_s}/undo"), None).await;
            }
            ui_box(&s, "md-activity", "v1/activity?limit=20").await
        }
        ("GET", ["ui", "tracker"]) => ui_box(&s, "md-tracker", "v1/education/tracker-view").await,
        ("GET", ["ui", "devices"]) => fragment("md-devices", &escape(&s.devices_get().to_string())),
        ("POST", ["ui", "devices"]) => {
            let f = form_decode(&body);
            let _ = s.device_add(&json!({ "name": f.get("name").cloned().unwrap_or_default(), "kind": f.get("kind").cloned().unwrap_or_default() }));
            fragment("md-devices", &escape(&s.devices_get().to_string()))
        }
        ("DELETE", ["ui", "devices", id]) => {
            s.device_delete(id);
            fragment("md-devices", &escape(&s.devices_get().to_string()))
        }
        ("GET", ["ui", "preferences"]) => fragment("md-preferences", &escape(&s.prefs_get().to_string())),
        ("PUT", ["ui", "preferences"]) => {
            let f = form_decode(&body);
            let patch = json!({
                "display_name": f.get("display_name").cloned().unwrap_or_default(),
                "default_device": f.get("default_device").cloned().unwrap_or_default(),
                "notify_new_class": f.get("notify_new_class").map(String::as_str) == Some("on"),
            });
            let _ = s.prefs_put(&patch);
            fragment("md-preferences", &escape(&s.prefs_get().to_string()))
        }
        _ => err(404, "not_found", "not found"),
    }
}

/// A fragment of box data: the escaped JSON, or the plain "not answering" sentence (200).
async fn ui_box(s: &Inner, root: &str, path: &str) -> Response {
    match s.box_call(Method::GET, path, None).await {
        Ok((200, v)) => fragment(root, &escape(&v.to_string())),
        _ => fragment(root, "<p>The private service is not answering. Try again in a moment.</p>"),
    }
}
