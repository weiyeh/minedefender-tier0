//! "My data" — `GET /account/data` and the downloads behind it (information architecture
//! section 11.1).
//!
//! One page lists everything held for the logged-in customer and offers a readable download
//! of each part plus one "everything" file. Two places hold data: the customer's own
//! container (connection records, switchboard, audit chain), read through hosting's
//! management relay like every other container read, and the portal's own database (account,
//! subscriptions, payments, containers, orders with their delivery address, the account's audit trail).
//!
//! Hard rule: a download is built from explicitly chosen fields. Nothing here serialises an
//! internal struct or relays a box response unread: every box payload is rebuilt field by
//! field, and a field that cannot be classified as safe is dropped. A download never holds the
//! proxy password, a management token, the hosting token, a pseudonym, a mailbox id, a password
//! hash, a session id, a CSRF token, an invite code, or another user's data (R24).

use crate::adapters::HostingError;
use crate::content::Content;
use crate::error::AppError;
use crate::handlers::{page_content, CurrentUser};
use crate::store::Container;
use crate::views::layout;
use crate::AppState;
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use maud::{html, Markup};
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// The most connection records the box returns in one call (`/v1/orecart/summary?rows=true`,
/// limit clamped to 10 000); the box has no paging for them, so this is the most any
/// download holds.
pub const CONNECTION_LIMIT: usize = 10_000;
/// Events fetched per page of `/v1/audit/events` (the box clamps to 1000).
pub const AUDIT_PAGE: usize = 1000;
/// A safety ceiling of this portal on the audit chain download (100 pages). The box pages
/// without a cap; a chain longer than this is reported as truncated.
pub const MAX_AUDIT_EVENTS: usize = 100_000;
/// The most audit-trail rows of the account in `account.json`.
const MAX_ACCOUNT_AUDIT: usize = 100_000;
/// `format_version` of `everything.json`.
pub const FORMAT_VERSION: u32 = 1;

/// The CSV columns, in order: the fields the box returns for one connection record.
pub const CSV_COLUMNS: [&str; 9] = ["ts_start", "ts_end", "dst_host", "dst_port", "protocol", "class", "bytes_up", "bytes_down", "schema_version"];

const HOW_TO_VERIFY: &str = "Each event's hash is SHA3-256 over the previous event's hash (as hex) followed by the canonical JSON of {seq, ts, event_type, payload, prev_hash}; the first event's prev_hash is the genesis value (64 zeros). Recompute the hashes in order and check that every event's prev_hash equals the hash of the event before it: changing, reordering or removing any event breaks every hash after it. Events that list payload_fields_omitted had those payload fields left out of this file by the portal (they could not be classified as safe to hand over), so their hash cannot be recomputed from this file alone; the box's own result over the complete chain is in the verification object.";

/// The payload keys of box audit events that are handed over; every other key is dropped
/// and named in the event's `payload_fields_omitted` (for example `receipt_id`, `path`,
/// `token_expires_at`).
const PAYLOAD_KEYS: [&str; 30] = [
    "class", "category", "protocol", "before", "after", "switches", "egress", "capture", "refine_and_sell", "source", "notice_id", "actions", "undone_seq", "of_seq",
    "consent_seq", "reason", "classes", "chain_length", "chain_length_before", "head_hash", "restored_from_head", "bundle_id", "window_start", "window_end", "metrics",
    "attempts", "orecart_rows_deleted", "outbox_messages_deleted", "classes_switched_off", "anchor_head",
];

/// The parts that can be downloaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Connection records, CSV.
    ConnectionsCsv,
    /// Connection records, JSON.
    ConnectionsJson,
    /// The switchboard and notices.
    Switchboard,
    /// The container's audit chain.
    AuditChain,
    /// What the customer's private site itself stores.
    Site,
    /// The portal database's account data.
    Account,
    /// All of the above in one document.
    Everything,
}

impl Part {
    /// The word in the file name and the audit row.
    pub fn name(self) -> &'static str {
        match self {
            Part::ConnectionsCsv | Part::ConnectionsJson => "connections",
            Part::Switchboard => "switchboard",
            Part::AuditChain => "audit-chain",
            Part::Site => "site",
            Part::Account => "account",
            Part::Everything => "everything",
        }
    }

    fn ext(self) -> &'static str {
        if self == Part::ConnectionsCsv {
            "csv"
        } else {
            "json"
        }
    }

    fn needs_container(self) -> bool {
        matches!(self, Part::ConnectionsCsv | Part::ConnectionsJson | Part::Switchboard | Part::AuditChain | Part::Site)
    }
}

// ---------------------------------------------------------------------------
// Reading the container
// ---------------------------------------------------------------------------

/// A management GET that must succeed: any failure is a 502 (the box did not answer).
async fn box_get(state: &AppState, customer_id: &str, path: &str) -> Result<Value, AppError> {
    let r = state.hosting().mgmt(customer_id, Method::GET, path, None).await?;
    if r.ok() {
        Ok(r.body)
    } else {
        Err(AppError::Hosting(HostingError::Status { status: r.status, code: "mgmt".to_owned() }))
    }
}

fn pick_str(v: &Value, key: &str) -> Value {
    v.get(key).and_then(Value::as_str).map_or(Value::Null, |s| json!(s))
}

fn pick_u64(v: &Value, key: &str) -> Value {
    v.get(key).and_then(Value::as_u64).map_or(Value::Null, |n| json!(n))
}

fn pick_bool(v: &Value, key: &str) -> Value {
    v.get(key).and_then(Value::as_bool).map_or(Value::Null, |b| json!(b))
}

/// One connection record, rebuilt from the nine fields the box documents.
fn connection_row(r: &Value) -> Value {
    json!({
        "ts_start": pick_str(r, "ts_start"),
        "ts_end": pick_str(r, "ts_end"),
        "dst_host": pick_str(r, "dst_host"),
        "dst_port": pick_u64(r, "dst_port"),
        "protocol": pick_str(r, "protocol"),
        "class": pick_str(r, "class"),
        "bytes_up": pick_u64(r, "bytes_up"),
        "bytes_down": pick_u64(r, "bytes_down"),
        "schema_version": pick_u64(r, "schema_version"),
    })
}

/// The container's connection records and what the cap did to them.
#[derive(Debug)]
pub struct Connections {
    /// Newest first, as the box returns them.
    pub rows: Vec<Value>,
    /// Every connection the box counts (the sum of its per-class counts), when it said.
    pub total: Option<u64>,
    /// The cap on one fetch.
    pub limit: usize,
    /// Whether the box holds more than `rows`.
    pub truncated: bool,
}

impl Connections {
    fn to_json(&self) -> Value {
        json!({
            "order": "newest first",
            "limit": self.limit,
            "truncated": self.truncated,
            "total_connections": self.total,
            "returned": self.rows.len(),
            "rows": self.rows,
        })
    }
}

/// Fetch the connection records: one call, capped by the box at [`CONNECTION_LIMIT`].
pub async fn fetch_connections(state: &AppState, customer_id: &str) -> Result<Connections, AppError> {
    let body = box_get(state, customer_id, &format!("v1/orecart/summary?rows=true&limit={CONNECTION_LIMIT}")).await?;
    let rows: Vec<Value> = body.get("rows").and_then(Value::as_array).map(|a| a.iter().map(connection_row).collect()).unwrap_or_default();
    let total = body.get("classes").and_then(Value::as_object).map(|m| m.values().filter_map(|c| c.get("connections").and_then(Value::as_u64)).sum::<u64>());
    let truncated = match total {
        Some(t) => t > rows.len() as u64,
        None => rows.len() >= CONNECTION_LIMIT,
    };
    Ok(Connections { rows, total, limit: CONNECTION_LIMIT, truncated })
}

/// Why the private site's data could not be fetched: a stable word for the file and the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteGap {
    /// Hosting runs without sites (`404 site_disabled`).
    Disabled,
    /// The site did not answer, or answered something other than its export.
    Unavailable,
}

impl SiteGap {
    /// The word in `site_reason`.
    pub fn reason(self) -> &'static str {
        match self {
            SiteGap::Disabled => "site_disabled",
            SiteGap::Unavailable => "site_unavailable",
        }
    }
}

/// The most devices one download lists (the site allows 50).
const SITE_DEVICES_MAX: usize = 100;

/// What the private site stores, rebuilt field by field from its `GET /api/md/export`: the
/// three preferences and, per device, name, kind and when it was added. Any other upstream
/// field is dropped.
pub async fn fetch_site(state: &AppState, customer_id: &str) -> Result<Value, SiteGap> {
    let r = match state.hosting().site(customer_id, Method::GET, "/api/md/export", None, None, Bytes::new()).await {
        Ok(r) => r,
        Err(_) => return Err(SiteGap::Unavailable),
    };
    if r.status == 404 && String::from_utf8_lossy(&r.body).contains("site_disabled") {
        return Err(SiteGap::Disabled);
    }
    if r.status != 200 {
        return Err(SiteGap::Unavailable);
    }
    let v: Value = serde_json::from_slice(&r.body).map_err(|_| SiteGap::Unavailable)?;
    let prefs = v.get("preferences").unwrap_or(&Value::Null);
    let devices: Vec<Value> = v
        .get("devices")
        .and_then(Value::as_array)
        .map(|a| a.iter().take(SITE_DEVICES_MAX).map(|d| json!({ "name": pick_str(d, "name"), "kind": pick_str(d, "kind"), "added_at": pick_str(d, "added_at") })).collect())
        .unwrap_or_default();
    Ok(json!({
        "preferences": {
            "display_name": pick_str(prefs, "display_name"),
            "default_device": pick_str(prefs, "default_device"),
            "notify_new_class": pick_bool(prefs, "notify_new_class"),
        },
        "devices": devices,
    }))
}

/// The switchboard and the pending notices, rebuilt field by field.
pub async fn fetch_switchboard(state: &AppState, customer_id: &str) -> Result<Value, AppError> {
    let board = box_get(state, customer_id, "v1/switchboard").await?;
    let notices = box_get(state, customer_id, "v1/notices").await?;
    let mut classes = Map::new();
    if let Some(map) = board.as_object() {
        for (name, c) in map {
            classes.insert(
                name.clone(),
                json!({
                    "category": pick_str(c, "category"),
                    "egress": pick_bool(c, "egress"),
                    "capture": pick_bool(c, "capture"),
                    "refine_and_sell": pick_bool(c, "refine_and_sell"),
                    "first_seen": pick_str(c, "first_seen"),
                    "last_seen": pick_str(c, "last_seen"),
                }),
            );
        }
    }
    let notices: Vec<Value> = notices
        .as_array()
        .map(|a| {
            a.iter()
                .map(|n| {
                    let actions: Vec<&str> = n.get("actions").and_then(Value::as_array).map(|x| x.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
                    json!({ "id": pick_str(n, "id"), "class": pick_str(n, "class"), "category": pick_str(n, "category"), "raised_at": pick_str(n, "raised_at"), "actions": actions })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({ "classes": classes, "notices": notices }))
}

/// A `{egress, capture, refine_and_sell}` object, booleans only.
fn switches_only(v: &Value) -> Option<Value> {
    let o = v.as_object()?;
    let mut out = Map::new();
    for k in ["egress", "capture", "refine_and_sell"] {
        if let Some(b) = o.get(k).and_then(Value::as_bool) {
            out.insert(k.to_owned(), json!(b));
        }
    }
    Some(Value::Object(out))
}

/// A payload value of a known key: a scalar, a list of strings, or a switches object.
fn safe_value(key: &str, v: &Value) -> Option<Value> {
    match (key, v) {
        ("before" | "after" | "switches", _) => switches_only(v),
        (_, Value::String(_) | Value::Number(_) | Value::Bool(_)) => Some(v.clone()),
        (_, Value::Array(a)) if a.iter().all(Value::is_string) => Some(v.clone()),
        _ => None,
    }
}

/// The payload of one audit event with only the known keys; the dropped key names.
fn safe_payload(p: &Value) -> (Value, Vec<String>) {
    let mut out = Map::new();
    let mut dropped = Vec::new();
    if let Some(o) = p.as_object() {
        for (k, v) in o {
            match PAYLOAD_KEYS.contains(&k.as_str()).then(|| safe_value(k, v)).flatten() {
                Some(x) => {
                    out.insert(k.clone(), x);
                }
                None => dropped.push(k.clone()),
            }
        }
    }
    (Value::Object(out), dropped)
}

/// The whole audit chain of the container, paged through `v1/audit/events`, with the box's
/// own verification result.
pub async fn fetch_audit_chain(state: &AppState, customer_id: &str) -> Result<Value, AppError> {
    let mut events: Vec<Value> = Vec::new();
    let mut from: u64 = 1;
    let mut truncated = false;
    loop {
        let page = box_get(state, customer_id, &format!("v1/audit/events?from={from}&limit={AUDIT_PAGE}")).await?;
        let items = page.as_array().cloned().unwrap_or_default();
        let n = items.len();
        let mut last_seq = from.saturating_sub(1);
        for e in &items {
            let seq = e.get("seq").and_then(Value::as_u64).unwrap_or(0);
            last_seq = last_seq.max(seq);
            let (payload, dropped) = safe_payload(e.get("payload").unwrap_or(&Value::Null));
            let mut ev = json!({
                "seq": seq,
                "ts": pick_str(e, "ts"),
                "event_type": pick_str(e, "event_type"),
                "payload": payload,
                "prev_hash": pick_str(e, "prev_hash"),
                "hash": pick_str(e, "hash"),
            });
            if !dropped.is_empty() {
                ev["payload_fields_omitted"] = json!(dropped);
            }
            events.push(ev);
        }
        if n < AUDIT_PAGE || last_seq < from {
            break;
        }
        if events.len() >= MAX_AUDIT_EVENTS {
            truncated = true;
            break;
        }
        from = last_seq + 1;
    }
    let v = box_get(state, customer_id, "v1/audit/verify").await?;
    Ok(json!({
        "how_to_verify": HOW_TO_VERIFY,
        "verification": { "ok": pick_bool(&v, "ok"), "length": pick_u64(&v, "length") },
        "truncated": truncated,
        "limit": MAX_AUDIT_EVENTS,
        "length": events.len(),
        "events": events,
    }))
}

// ---------------------------------------------------------------------------
// Reading the portal database
// ---------------------------------------------------------------------------

/// The account's own data from the portal database; fields chosen one by one.
pub fn account_json(state: &AppState, user: &crate::store::User) -> Result<Value, AppError> {
    let store = state.store();
    let plans = store.list_plans()?;
    let plan_name = |code: i64| plans.iter().find(|p| p.code == code).map_or_else(|| format!("plan {code}"), |p| p.name.clone());
    let subscriptions: Vec<Value> = store
        .subscriptions_for_user(&user.id)?
        .iter()
        .map(|s| json!({ "plan_code": s.plan_code, "plan": plan_name(s.plan_code), "status": s.status, "created_at": s.created_at, "activated_at": s.activated_at, "cancelled_at": s.cancelled_at }))
        .collect();
    let payments: Vec<Value> = store
        .payments_for_user(&user.id)?
        .iter()
        .map(|p| json!({ "amount_cents": p.amount_cents, "currency": p.currency, "date": p.received_at, "reference": p.payment_ref }))
        .collect();
    let containers: Vec<Value> = store
        .containers_for_user(&user.id)?
        .iter()
        .map(|c| json!({ "status": c.status, "proxy_host": c.proxy_host, "proxy_port": c.proxy_port, "proxy_username": c.proxy_username, "created_at": c.created_at, "purged_at": c.purged_at }))
        .collect();
    // The orders, drafts included, with their delivery fields: the customer's own data. Not
    // the order id or the account id.
    let orders: Vec<Value> = store
        .orders_for_user(&user.id)?
        .iter()
        .map(|o| {
            let a = &o.address;
            let opt = |s: &str| if s.is_empty() { Value::Null } else { json!(s) };
            json!({
                "plan_code": o.plan_code, "plan": plan_name(o.plan_code), "status": o.status,
                "full_name": a.full_name, "line1": a.line1, "line2": opt(&a.line2), "city": a.city, "region": opt(&a.region),
                "postal_code": a.postal_code, "country": a.country, "phone": opt(&a.phone), "tracking_ref": opt(&o.tracking_ref),
                "created_at": o.created_at, "placed_at": o.placed_at, "shipped_at": o.shipped_at, "delivered_at": o.delivered_at,
            })
        })
        .collect();
    // Oldest first. The detail of `content_editor.*` rows names another account (the one an
    // administrator granted or revoked), so it is left out.
    let audit: Vec<Value> = store
        .audit_for_user(&user.id, MAX_ACCOUNT_AUDIT)?
        .iter()
        .rev()
        .map(|a| {
            let detail = if a.event.starts_with("content_editor.") { None } else { a.detail.clone() };
            json!({ "at": a.at, "event": a.event, "detail": detail })
        })
        .collect();
    Ok(json!({
        "account": { "email": user.email, "created_at": user.created_at, "role": user.role },
        "subscriptions": subscriptions,
        "payments": payments,
        "containers": containers,
        "orders": orders,
        "audit_trail": audit,
    }))
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

/// One CSV cell: formulas neutralised (a leading `'` before `=`, `+`, `-`, `@`, tab or
/// carriage return), then quoted per RFC 4180 when it holds a comma, quote, CR or LF.
pub fn csv_cell(raw: &str) -> String {
    let mut s = String::with_capacity(raw.len() + 2);
    if raw.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        s.push('\'');
    }
    s.push_str(raw);
    if s.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

fn cell_of(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => csv_cell(s),
        other => other.to_string(),
    }
}

/// The CSV of the connection rows: header first, CRLF line ends.
pub fn connections_csv(rows: &[Value]) -> String {
    let mut out = CSV_COLUMNS.join(",");
    out.push_str("\r\n");
    for r in rows {
        let line: Vec<String> = CSV_COLUMNS.iter().map(|c| cell_of(r.get(*c).unwrap_or(&Value::Null))).collect();
        out.push_str(&line.join(","));
        out.push_str("\r\n");
    }
    out
}

// ---------------------------------------------------------------------------
// Downloads
// ---------------------------------------------------------------------------

fn today() -> String {
    md_core::time::now().format("%Y-%m-%d").to_string()
}

fn pretty(v: &Value) -> String {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_else(|_| "null".to_owned());
    s.push('\n');
    s
}

fn attachment(part: Part, content_type: &'static str, body: String, truncated: Option<(bool, usize)>) -> Response {
    let filename = format!("minedefender-{}-{}.{}", part.name(), today(), part.ext());
    let mut resp = (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type.to_owned()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
            (header::CACHE_CONTROL, "no-store".to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        body,
    )
        .into_response();
    if let Some((cut, limit)) = truncated {
        let h = resp.headers_mut();
        if let (Ok(a), Ok(b)) = (cut.to_string().parse(), limit.to_string().parse()) {
            h.insert("x-md-truncated", a);
            h.insert("x-md-limit", b);
        }
    }
    resp
}

/// The live container a container part needs, or a 409 (the page offers no link then).
fn live_container(state: &AppState, user: &CurrentUser) -> Result<Container, AppError> {
    state.store().live_container_for_user(&user.user.id)?.ok_or_else(|| AppError::Conflict("there is no live container to download from".to_owned()))
}

/// Everything but the account part, which is read after the download is recorded.
async fn everything(state: &AppState, container: Option<&Container>) -> Result<Value, AppError> {
    let (container_json, conns, board, chain, site) = match container {
        Some(c) => {
            let id = c.hosting_customer_id.as_str();
            let conns = fetch_connections(state, id).await?;
            let board = fetch_switchboard(state, id).await?;
            let chain = fetch_audit_chain(state, id).await?;
            let site = fetch_site(state, id).await;
            (json!({ "status": c.status, "proxy_host": c.proxy_host, "proxy_port": c.proxy_port, "proxy_username": c.proxy_username, "created_at": c.created_at }), conns.to_json(), board, chain, site)
        }
        None => (Value::Null, Value::Null, Value::Null, Value::Null, Err(SiteGap::Unavailable)),
    };
    let mut doc = json!({
        "format_version": FORMAT_VERSION,
        "exported_at": md_core::time::now_rfc3339(),
        "container": container_json,
        "connections": conns,
        "switchboard": board,
        "audit_chain": chain,
    });
    match site {
        Ok(v) => doc["site"] = v,
        Err(gap) => {
            doc["site"] = Value::Null;
            doc["site_reason"] = json!(if container.is_none() { "no live container" } else { gap.reason() });
        }
    }
    if container.is_none() {
        doc["reason"] = json!("no live container: none was created yet, or it was purged after a migration; only the account data exists");
    }
    Ok(doc)
}

async fn download(state: AppState, user: CurrentUser, part: Part) -> Result<Response, AppError> {
    let u = &user.user;
    let container = if part.needs_container() { Some(live_container(&state, &user)?) } else { state.store().live_container_for_user(&u.id)? };
    let id = container.as_ref().map(|c| c.hosting_customer_id.as_str()).unwrap_or_default();
    // Fetch from the container first: a box that does not answer is a 502 and nothing is
    // recorded as handed over.
    let mut cut = None;
    let mut doc = Value::Null;
    let mut csv = String::new();
    match part {
        Part::ConnectionsCsv | Part::ConnectionsJson => {
            let conns = fetch_connections(&state, id).await?;
            cut = Some((conns.truncated, conns.limit));
            if part == Part::ConnectionsCsv {
                csv = connections_csv(&conns.rows);
            } else {
                doc = conns.to_json();
            }
        }
        Part::Switchboard => doc = fetch_switchboard(&state, id).await?,
        Part::AuditChain => doc = fetch_audit_chain(&state, id).await?,
        Part::Site => {
            doc = match fetch_site(&state, id).await {
                Ok(v) => v,
                Err(SiteGap::Disabled) => return Err(AppError::Conflict("there is no private site to download from".to_owned())),
                Err(SiteGap::Unavailable) => return Err(AppError::Hosting(HostingError::Status { status: 502, code: "site".to_owned() })),
            };
        }
        Part::Account => {}
        Part::Everything => doc = everything(&state, container.as_ref()).await?,
    }
    state.store().audit(Some(&u.id), "data.downloaded", Some(part.name()))?;
    // The account trail is read after the row above, so the file shows its own download.
    match part {
        Part::Account => doc = account_json(&state, u)?,
        Part::Everything => doc["account"] = account_json(&state, u)?,
        _ => {}
    }
    if part == Part::ConnectionsCsv {
        Ok(attachment(part, "text/csv; charset=utf-8", csv, cut))
    } else {
        Ok(attachment(part, "application/json", pretty(&doc), cut))
    }
}

async fn connections_csv_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::ConnectionsCsv).await
}

async fn connections_json_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::ConnectionsJson).await
}

async fn switchboard_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::Switchboard).await
}

async fn audit_chain_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::AuditChain).await
}

async fn site_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::Site).await
}

async fn account_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::Account).await
}

async fn everything_get(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    download(state, user, Part::Everything).await
}

// ---------------------------------------------------------------------------
// The page
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct PageQuery {
    preview: Option<String>,
}

/// What the page knows about the container's records, from the cheap summary call.
enum BoxState {
    /// No live container.
    None,
    /// The container did not answer.
    Silent,
    /// The container answered: how many connections it counts.
    Counted(u64),
}

fn part_panel(title: Markup, body: Markup, held: &'static str, actions: Markup) -> Markup {
    html! {
        div.panel {
            h2 { (title) }
            p { (body) }
            p.muted { "Held " (held) "." }
            (actions)
        }
    }
}

fn container_actions(c: &Content, offered: bool, buttons: Markup) -> Markup {
    html! {
        @if offered { p { (buttons) } } @else { p.notice { (c.slot_line("DATA-NO-CONTAINER")) } }
    }
}

fn data_page(c: &Content, user: &crate::store::User, csrf: &str, b: &BoxState) -> Markup {
    let has = !matches!(b, BoxState::None);
    layout(
        "My data",
        Some(user),
        Some(csrf),
        html! {
            h1 { (c.slot_line("DATA-TITLE")) }
            p { (c.slot_inline("DATA-INTRO")) }
            @if matches!(b, BoxState::Silent) {
                div.notice { "Your container did not answer just now. The downloads from your container will fail until it does; the account download still works." }
            }

            (part_panel(
                c.slot_line("DATA-CONNECTIONS-TITLE"),
                c.slot_inline("DATA-CONNECTIONS-BODY"),
                "in your container",
                html! {
                    (container_actions(c, has, html! {
                        a.btn href="/account/data/connections.csv" { "Download CSV" } " "
                        a.btn.secondary href="/account/data/connections.json" { "Download JSON" }
                    }))
                    @if let BoxState::Counted(total) = b {
                        p.muted {
                            "The container records " (total) " connection" @if *total != 1 { "s" } ". A download holds at most " (CONNECTION_LIMIT)
                            " of the newest (the most the container returns at once; it has no paging). "
                            @if *total > CONNECTION_LIMIT as u64 { strong { "That cap is reached: " (CONNECTION_LIMIT) " of " (total) " are included." } }
                            @else { "That cap is not reached: the download is complete." }
                        }
                    }
                },
            ))
            (part_panel(
                c.slot_line("DATA-SWITCHBOARD-TITLE"),
                c.slot_inline("DATA-SWITCHBOARD-BODY"),
                "in your container",
                container_actions(c, has, html! { a.btn href="/account/data/switchboard.json" { "Download JSON" } }),
            ))
            (part_panel(
                c.slot_line("DATA-AUDIT-TITLE"),
                c.slot_inline("DATA-AUDIT-BODY"),
                "in your container",
                container_actions(c, has, html! { a.btn href="/account/data/audit-chain.json" { "Download JSON" } }),
            ))
            (part_panel(
                c.slot_line("DATA-SITE-TITLE"),
                c.slot_inline("DATA-SITE-BODY"),
                "in your private site",
                container_actions(c, has, html! { a.btn href="/account/data/site.json" { "Download JSON" } }),
            ))
            (part_panel(
                c.slot_line("DATA-ACCOUNT-TITLE"),
                c.slot_inline("DATA-ACCOUNT-BODY"),
                "in your account",
                html! { p { a.btn href="/account/data/account.json" { "Download JSON" } } },
            ))
            (part_panel(
                c.slot_line("DATA-EVERYTHING-TITLE"),
                c.slot_inline("DATA-EVERYTHING-BODY"),
                "in your container and in your account",
                html! { p { a.btn href="/account/data/everything.json" { "Download everything" } } },
            ))
            div.panel {
                p { (c.slot_inline("DATA-BUNDLE-EXPLAIN")) }
                p { a.btn.secondary href="/account" { "Go to my account" } }
            }
        },
    )
}

async fn data_get(State(state): State<AppState>, user: CurrentUser, Query(q): Query<PageQuery>) -> Result<Response, AppError> {
    let b = match state.store().live_container_for_user(&user.user.id)? {
        None => BoxState::None,
        Some(c) => match box_get(&state, &c.hosting_customer_id, "v1/orecart/summary").await {
            Ok(Value::Object(m)) => BoxState::Counted(m.values().filter_map(|c| c.get("connections").and_then(Value::as_u64)).sum()),
            Ok(_) => BoxState::Counted(0),
            Err(_) => BoxState::Silent,
        },
    };
    let content = page_content(&state, Some(&user.user), q.preview.as_deref())?;
    Ok(data_page(&content, &user.user, user.csrf(), &b).into_response())
}

/// The routes of this module, merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/account/data", get(data_get))
        .route("/account/data/connections.csv", get(connections_csv_get))
        .route("/account/data/connections.json", get(connections_json_get))
        .route("/account/data/switchboard.json", get(switchboard_get))
        .route("/account/data/audit-chain.json", get(audit_chain_get))
        .route("/account/data/site.json", get(site_get))
        .route("/account/data/account.json", get(account_get))
        .route("/account/data/everything.json", get(everything_get))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_cells_are_quoted_and_formulas_neutralised() {
        assert_eq!(csv_cell("example.com"), "example.com");
        assert_eq!(csv_cell("=cmd|' /C calc'!A0"), "'=cmd|' /C calc'!A0");
        assert_eq!(csv_cell("+1"), "'+1");
        assert_eq!(csv_cell("-1"), "'-1");
        assert_eq!(csv_cell("@sum"), "'@sum");
        assert_eq!(csv_cell("\tx"), "'\tx");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("a\"b"), "\"a\"\"b\"");
        assert_eq!(csv_cell("=a,b"), "\"'=a,b\"");
    }

    #[test]
    fn unknown_payload_fields_are_dropped_and_named() {
        let (p, dropped) = safe_payload(&json!({ "class": "x", "receipt_id": "r", "path": "/p", "before": { "egress": true, "x": 1 }, "actions": ["a"], "nested": { "a": 1 } }));
        assert_eq!(p, json!({ "class": "x", "before": { "egress": true }, "actions": ["a"] }));
        let mut d = dropped;
        d.sort();
        assert_eq!(d, vec!["nested", "path", "receipt_id"]);
    }
}
