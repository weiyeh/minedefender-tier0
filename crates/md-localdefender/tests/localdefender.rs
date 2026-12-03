//! In-process tests of the Tier 0 box: the management router via
//! `tower::ServiceExt::oneshot` with a fake peer address, a real proxy
//! listener on 127.0.0.1:0 against a tiny local origin that serves a secret,
//! and the `FakeMailbox` for everything that leaves the box.

use axum::body::{to_bytes, Body};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use axum::Router;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use md_core::audit::{Event, EventType};
use md_core::messages::{AnchorRecord, PrivacyClass, TelemetryFeed};
use md_core::pq::SymmetricSealed;
use md_core::MessageType;
use md_localdefender::testing::{awaiting_import_config, seed_identity, temp_data_dir, test_config, FakeMailbox, TempDir};
use md_localdefender::{build_state, mgmt_router, run_proxy, spawn_background, AppState, Config, MailboxClient};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

const SECRET: &str = "SECRET-7f3a9c";
const LAN_PEER: &str = "127.0.0.1:40001";
const WAN_PEER: &str = "8.8.8.8:40001";
const TOKEN: &str = "test-token";

// ---------------------------------------------------------------------------
// Log capture (the secret must never reach a log line)
// ---------------------------------------------------------------------------

static LOG: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();

#[derive(Clone)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log").extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogWriter {
    type Writer = LogWriter;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn captured_log() -> String {
    let buf = LOG.get_or_init(|| {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let _ = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(LogWriter(buf.clone()))
            .with_ansi(false)
            .try_init();
        buf
    });
    String::from_utf8_lossy(&buf.lock().expect("log")).into_owned()
}

fn init_log() {
    let _ = captured_log();
}

fn log_tail(n: usize) -> String {
    let log = captured_log();
    let start = log.len().saturating_sub(n);
    log[start..].to_string()
}

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

struct TestBox {
    state: AppState,
    fake: Arc<FakeMailbox>,
    router: Router,
    proxy: SocketAddr,
    /// Removed when the test's `TestBox` drops (F5).
    dir: TempDir,
    cfg: Config,
}

async fn boot_with(mutate: impl FnOnce(&mut Config)) -> TestBox {
    init_log();
    let dir = temp_data_dir();
    seed_identity(&dir);
    let mut cfg = test_config(&dir);
    mutate(&mut cfg);
    let fake = Arc::new(FakeMailbox::new());
    let client: Arc<dyn MailboxClient> = fake.clone();
    let state = build_state(cfg.clone(), client).await.expect("build_state");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind proxy");
    let proxy = listener.local_addr().expect("addr");
    tokio::spawn(run_proxy(state.clone(), listener));
    TestBox { router: mgmt_router(state.clone()), state, fake, proxy, dir, cfg }
}

async fn boot() -> TestBox {
    boot_with(|_| {}).await
}

/// A fresh LocalDefender that awaits its migration bundle (R81, R116): no
/// identity, no setup code, sharing `fake` with the exporting box so the
/// imported mailbox session keeps working (same identity, same mailbox).
async fn boot_awaiting(fake: Arc<FakeMailbox>) -> TestBox {
    init_log();
    let dir = temp_data_dir();
    let cfg = awaiting_import_config(&dir);
    let client: Arc<dyn MailboxClient> = fake.clone();
    let state = build_state(cfg.clone(), client).await.expect("build_state (awaiting import)");
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind proxy");
    let proxy = listener.local_addr().expect("addr");
    tokio::spawn(run_proxy(state.clone(), listener));
    TestBox { router: mgmt_router(state.clone()), state, fake, proxy, dir, cfg }
}

impl TestBox {
    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        call(&self.router, method, path, body, LAN_PEER, Some(TOKEN)).await
    }

    fn events(&self) -> Vec<Event> {
        self.state.inner().audit.lock().expect("audit").events(1, 100_000).expect("events")
    }

    fn events_of(&self, t: EventType) -> Vec<Event> {
        self.events().into_iter().filter(|e| e.event_type == t).collect()
    }

    fn rows(&self) -> Vec<md_core::orecart::ConnectionMetadata> {
        self.state.inner().orecart.lock().expect("orecart").rows(None, 1000).expect("rows")
    }

    /// Every byte of every file in the data dir (dbs, WAL files, json).
    fn data_bytes(&self) -> Vec<(String, Vec<u8>)> {
        std::fs::read_dir(&self.dir)
            .expect("dir")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).unwrap_or_default()))
            .collect()
    }

    fn assert_secret_absent_from_data(&self) {
        for (name, bytes) in self.data_bytes() {
            assert!(!contains(&bytes, SECRET.as_bytes()), "{name} contains the secret");
        }
    }

    async fn enable(&self, class: &str, egress: bool, capture: bool) {
        let (st, _) = self.call("PUT", &format!("/v1/switchboard/{class}"), Some(json!({ "egress": egress, "capture": capture }))).await;
        assert_eq!(st, StatusCode::OK);
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

async fn call(router: &Router, method: &str, path: &str, body: Option<Value>, peer: &str, token: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let req = match body {
        Some(v) => req.header("content-type", "application/json").body(Body::from(v.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("request");
    let mut req = req;
    req.extensions_mut().insert(ConnectInfo(peer.parse::<SocketAddr>().expect("peer")));
    let resp = router.clone().oneshot(req).await.expect("oneshot");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 10_000_000).await.expect("body");
    let value = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into_owned())) };
    (status, value)
}

async fn wait_until(secs: f64, mut f: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs_f64(secs);
    loop {
        if f() {
            return true;
        }
        if Instant::now() > deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
}

/// A tiny plain-HTTP origin: reads the request head, answers 200 with a body
/// that carries the secret and echoes what it got, then closes.
async fn start_origin() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("origin bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else { break };
            tokio::spawn(async move {
                let mut got = Vec::new();
                let mut buf = vec![0u8; 8192];
                loop {
                    match tokio::time::timeout(Duration::from_millis(500), s.read(&mut buf)).await {
                        Ok(Ok(n)) if n > 0 => {
                            got.extend_from_slice(&buf[..n]);
                            if contains(&got, b"\r\n\r\n") {
                                break;
                            }
                        }
                        _ => break,
                    }
                }
                let mut body = format!("origin saw {} bytes; {SECRET}; echo: {}", got.len(), String::from_utf8_lossy(&got));
                while body.len() < 1024 {
                    body.push('.');
                }
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(resp.as_bytes()).await;
                let _ = s.shutdown().await;
            });
        }
    });
    addr
}

/// CONNECT through the proxy; on 200 send `payload` and read until EOF.
async fn connect_through(proxy: SocketAddr, target: &str, payload: &[u8]) -> (u16, Vec<u8>) {
    connect_through_with(proxy, target, "", payload).await
}

/// [`connect_through`] with extra header lines (each ending in CRLF). For a
/// non-200 answer the returned bytes are the whole response, head included.
async fn connect_through_with(proxy: SocketAddr, target: &str, extra_headers: &str, payload: &[u8]) -> (u16, Vec<u8>) {
    let mut s = TcpStream::connect(proxy).await.expect("connect proxy");
    s.write_all(format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n{extra_headers}\r\n").as_bytes()).await.expect("write");
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    loop {
        let n = s.read(&mut b).await.expect("read");
        if n == 0 {
            break;
        }
        head.push(b[0]);
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let status = parse_status(&head);
    if status != 200 {
        let mut whole = head;
        let _ = s.read_to_end(&mut whole).await;
        return (status, whole);
    }
    s.write_all(payload).await.expect("write payload");
    let mut out = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(3), s.read_to_end(&mut out)).await;
    drop(s);
    (status, out)
}

/// Absolute-form GET through the proxy; read until EOF.
async fn http_through(proxy: SocketAddr, url: &str, host: &str, extra_header: &str) -> (u16, Vec<u8>) {
    let mut s = TcpStream::connect(proxy).await.expect("connect proxy");
    s.write_all(format!("GET {url} HTTP/1.1\r\nHost: {host}\r\n{extra_header}\r\n\r\n").as_bytes()).await.expect("write");
    let mut out = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(3), s.read_to_end(&mut out)).await;
    drop(s);
    (parse_status(&out), out)
}

fn parse_status(resp: &[u8]) -> u16 {
    let line = String::from_utf8_lossy(resp);
    line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0)
}

fn tunnel_payload() -> Vec<u8> {
    let mut p = format!("GET /private/{SECRET}?token={SECRET} HTTP/1.0\r\nHost: origin\r\nX-Secret: {SECRET}\r\n\r\n").into_bytes();
    while p.len() < 1024 {
        p.push(b'.');
    }
    p
}

// ---------------------------------------------------------------------------
// Proxy: metadata only (R4, R21)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn connect_tunnel_records_metadata_only_and_secret_never_stored() {
    let b = boot().await;
    let origin = start_origin().await;
    let target = format!("localhost:{}", origin.port());
    b.enable("localhost", true, true).await;
    let (status, out) = connect_through(b.proxy, &target, &tunnel_payload()).await;
    assert_eq!(status, 200);
    assert!(contains(&out, SECRET.as_bytes()), "the tunnel itself carries the secret end to end");
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await, "one row");
    let row = &b.rows()[0];
    assert_eq!(row.dst_host, "localhost");
    assert_eq!(row.dst_port, origin.port());
    assert_eq!(row.protocol, md_core::orecart::Protocol::Connect);
    assert_eq!(row.class, "localhost");
    assert!(row.bytes_up > 0 && row.bytes_down > 0);
    assert!(row.ts_start <= row.ts_end);
    assert_eq!(row.schema_version, 1);
    let v = serde_json::to_value(row).expect("ser");
    let keys: Vec<&String> = v.as_object().expect("obj").keys().collect();
    assert_eq!(keys, ["bytes_down", "bytes_up", "class", "dst_host", "dst_port", "protocol", "schema_version", "ts_end", "ts_start"]);
    b.assert_secret_absent_from_data();
    assert!(!captured_log().contains(SECRET), "the secret must not be logged");
    let columns: Vec<String> = {
        let conn = rusqlite::Connection::open(b.cfg.orecart_path()).expect("open");
        let mut stmt = conn.prepare("PRAGMA table_info(connection_metadata)").expect("pragma");
        stmt.query_map([], |r| r.get::<_, String>(1)).expect("q").collect::<Result<_, _>>().expect("cols")
    };
    assert_eq!(columns, ["id", "ts_start", "ts_end", "dst_host", "dst_port", "bytes_up", "bytes_down", "protocol", "class", "schema_version"]);
}

#[tokio::test]
async fn absolute_form_http_records_host_and_port_never_path_query_or_headers() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    let url = format!("http://localhost:{}/private/{SECRET}?token={SECRET}", origin.port());
    let (status, out) = http_through(b.proxy, &url, &format!("localhost:{}", origin.port()), &format!("X-Secret: {SECRET}")).await;
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&out));
    assert!(contains(&out, b"origin saw"), "the origin's response is relayed");
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    let row = &b.rows()[0];
    assert_eq!(row.dst_host, "localhost");
    assert_eq!(row.dst_port, origin.port());
    assert_eq!(row.protocol, md_core::orecart::Protocol::Http);
    b.assert_secret_absent_from_data();
    assert!(!captured_log().contains(SECRET));
}

#[tokio::test]
async fn bad_requests_get_400_and_unreachable_destinations_502() {
    let b = boot().await;
    let mut s = TcpStream::connect(b.proxy).await.expect("connect");
    s.write_all(b"GET /index.html HTTP/1.1\r\nHost: x\r\n\r\n").await.expect("write");
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out).await;
    assert_eq!(parse_status(&out), 400);
    // Egress on, but nothing listens on the port → 502, no row.
    let free = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = free.local_addr().expect("addr").port();
    drop(free);
    b.enable("localhost", true, true).await;
    let (status, _) = connect_through(b.proxy, &format!("localhost:{port}"), b"x").await;
    assert_eq!(status, 502);
    assert_eq!(b.state.orecart_count().expect("count"), 0);
}

// ---------------------------------------------------------------------------
// Switchboard (R7, R8, R40, R41, R48, R1)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn egress_refused_for_new_class_then_permitted_after_enable() {
    let b = boot().await;
    let origin = start_origin().await;
    let target = format!("localhost:{}", origin.port());
    let (status, body) = connect_through(b.proxy, &target, b"").await;
    assert_eq!(status, 403);
    assert!(String::from_utf8_lossy(&body).contains("egress is off"));
    assert_eq!(b.events_of(EventType::EgressRefused).len(), 1);
    assert_eq!(b.events_of(EventType::NoticeRaised).len(), 1);
    assert_eq!(b.state.orecart_count().expect("count"), 0, "no OreCart row on refusal");
    let (st, board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(board["localhost"]["egress"], false);
    assert_eq!(board["localhost"]["capture"], false);
    assert_eq!(board["localhost"]["refine_and_sell"], false);
    assert_eq!(board["localhost"]["category"], "unknown");
    b.enable("localhost", true, true).await;
    let (status, _) = connect_through(b.proxy, &target, &tunnel_payload()).await;
    assert_eq!(status, 200);
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    assert_eq!(b.events_of(EventType::EgressRefused).len(), 1, "no new refusal");
}

#[tokio::test]
async fn capture_off_tunnels_without_writing_a_row() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, false).await;
    let (status, out) = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert_eq!(status, 200);
    assert!(contains(&out, SECRET.as_bytes()));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(b.state.orecart_count().expect("count"), 0, "R41: nothing recorded while capture is off");
    assert!(b.events_of(EventType::EgressRefused).is_empty());
    b.assert_secret_absent_from_data();
}

#[tokio::test]
async fn refine_and_sell_cannot_be_enabled_at_tier0() {
    let b = boot().await;
    b.enable("echo.test", true, true).await;
    let before = b.events_of(EventType::SwitchChanged).len();
    let (st, body) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({ "refine_and_sell": true }))).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let (_, board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(board["echo.test"]["egress"], true);
    assert_eq!(board["echo.test"]["capture"], true);
    assert_eq!(board["echo.test"]["refine_and_sell"], false);
    assert_eq!(b.events_of(EventType::SwitchChanged).len(), before);
    assert!(b.events_of(EventType::SwitchChanged).iter().all(|e| e.payload["refine_and_sell"] == false));
    let (st, _) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({}))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "empty patch");
    let (st, _) = b.call("PUT", "/v1/switchboard/bad%20class", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "bad class name");
}

#[tokio::test]
async fn first_sight_raises_a_notice_with_enable_actions_and_acting_resolves_it() {
    let b = boot().await;
    let origin = start_origin().await;
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), b"").await;
    let (st, notices) = b.call("GET", "/v1/notices", None).await;
    assert_eq!(st, StatusCode::OK);
    let list = notices.as_array().expect("array");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["class"], "localhost");
    assert_eq!(list[0]["actions"], json!(["enable_egress", "enable_capture"]));
    let id = list[0]["id"].as_str().expect("id").to_string();
    assert_eq!(b.events_of(EventType::NoticeRaised).len(), 1);
    let (st, _) = b.call("POST", &format!("/v1/notices/{id}/enable_sell"), None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, resp) = b.call("POST", &format!("/v1/notices/{id}/enable_egress"), None).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["egress"], true);
    assert_eq!(resp["capture"], false);
    assert_eq!(resp["consent"]["status"], "sent");
    let (_, board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(board["localhost"]["egress"], true);
    assert_eq!(board["localhost"]["capture"], false);
    assert_eq!(b.events_of(EventType::SwitchChanged).len(), 1);
    let (_, notices) = b.call("GET", "/v1/notices", None).await;
    assert!(notices.as_array().expect("array").is_empty(), "resolved once a gate is on");
    let (st, _) = b.call("POST", &format!("/v1/notices/{id}/enable_capture"), None).await;
    assert_eq!(st, StatusCode::NOT_FOUND, "the notice is gone");
    // A second sighting of the same class raises no second notice.
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), b"").await;
    assert_eq!(b.events_of(EventType::NoticeRaised).len(), 1);
}

#[tokio::test]
async fn undo_restores_the_previous_state_and_appends_undo_without_deleting() {
    let b = boot().await;
    b.enable("echo.test", true, false).await;
    let changed = b.events_of(EventType::SwitchChanged);
    assert_eq!(changed.len(), 1);
    let seq = changed[0].seq;
    assert_eq!(changed[0].payload["before"]["egress"], false);
    assert_eq!(changed[0].payload["after"]["egress"], true);
    let (st, resp) = b.call("POST", &format!("/v1/activity/{seq}/undo"), None).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["undone_seq"], seq);
    let (_, board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(board["echo.test"]["egress"], false);
    assert_eq!(board["echo.test"]["capture"], false);
    let undo = b.events_of(EventType::Undo);
    assert_eq!(undo.len(), 1);
    assert_eq!(undo[0].payload["undone_seq"], seq);
    assert_eq!(b.events_of(EventType::SwitchChanged).len(), 1, "nothing deleted");
    let (st, _) = b.call("POST", "/v1/activity/999/undo", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = b.call("POST", &format!("/v1/activity/{}/undo", undo[0].seq), None).await;
    assert_eq!(st, StatusCode::CONFLICT, "an undo event is not itself undoable");
    let (_, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true);
}

#[tokio::test]
async fn activity_lists_recent_events_newest_first_and_audit_events_ascend() {
    let b = boot().await;
    b.enable("a.com", true, false).await;
    b.enable("b.com", false, true).await;
    let (st, act) = b.call("GET", "/v1/activity?limit=2", None).await;
    assert_eq!(st, StatusCode::OK);
    let list = act.as_array().expect("array");
    assert_eq!(list.len(), 2);
    assert!(list[0]["seq"].as_u64() > list[1]["seq"].as_u64());
    let (_, evs) = b.call("GET", "/v1/audit/events?from=1&limit=100", None).await;
    let list = evs.as_array().expect("array");
    assert_eq!(list[0]["seq"], 1);
    assert_eq!(list[0]["prev_hash"], "0".repeat(64));
    assert!(list.len() >= 4);
}

// ---------------------------------------------------------------------------
// Audit chain and anchoring (R46)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn chain_verifies_and_head_is_signed_with_the_box_key() {
    let b = boot().await;
    b.enable("echo.test", true, true).await;
    let (st, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(verify["ok"], true);
    assert!(verify["length"].as_u64().expect("len") > 0);
    for e in b.events() {
        let recomputed = md_core::audit::event_hash(e.seq, &e.ts, e.event_type, &e.payload, &e.prev_hash);
        assert_eq!(recomputed, e.hash);
    }
    let (st, head) = b.call("GET", "/v1/audit/head", None).await;
    assert_eq!(st, StatusCode::OK);
    let mut keys: Vec<&String> = head.as_object().expect("obj").keys().collect();
    keys.sort();
    assert_eq!(keys, ["chain_length", "head_hash", "head_signature", "signed_at"]);
    assert_eq!(head["head_signature"]["alg"], "ML-DSA-65");
    let rec = AnchorRecord {
        pseudonym: b.state.pseudonym().expect("pseudonym").to_string(),
        chain_length: head["chain_length"].as_u64().expect("len"),
        head_hash: head["head_hash"].as_str().expect("hash").to_string(),
        signed_at: head["signed_at"].as_str().expect("at").to_string(),
        head_signature: serde_json::from_value(head["head_signature"].clone()).expect("sig"),
    };
    rec.verify(&b.state.identity().expect("identity").verifying_key()).expect("head signature verifies with the box key");
}

#[tokio::test]
async fn anchor_is_sent_after_three_events() {
    let b = boot().await;
    let handles = spawn_background(b.state.clone());
    b.enable("a.com", true, false).await; // switch.changed + consent.sent
    b.enable("b.com", true, false).await; // 2 more → ≥ 3
    assert!(wait_until(3.0, || !b.fake.dropped_of_type(MessageType::AnchorRecord).is_empty()).await, "anchor dropped");
    assert!(wait_until(2.0, || !b.events_of(EventType::AnchorSent).is_empty()).await);
    let env = &b.fake.dropped_of_type(MessageType::AnchorRecord)[0];
    b.fake.verify(env).expect("box signature");
    let payload = b.fake.open(env).expect("open");
    let rec: AnchorRecord = serde_json::from_value(payload).expect("record");
    assert_eq!(rec.pseudonym, b.state.pseudonym().expect("pseudonym"));
    assert!(rec.chain_length >= 3);
    rec.verify(&b.state.identity().expect("identity").verifying_key()).expect("head signature");
    for h in handles {
        h.abort();
    }
}

#[tokio::test]
async fn local_anchor_when_mailbox_is_down_and_retried_when_back() {
    let b = boot().await;
    let handles = spawn_background(b.state.clone());
    b.fake.set_down(true);
    for c in ["a.com", "b.com", "c.com"] {
        b.enable(c, true, false).await; // each: switch.changed (consent queued)
    }
    let path = b.cfg.local_anchor_path();
    assert!(wait_until(3.0, || md_localdefender::audit_anchor::read_local_anchors(&path).map(|v| v.len()).unwrap_or(0) == 1).await, "local anchor");
    assert_eq!(b.events_of(EventType::AnchorLocal).len(), 1);
    assert!(b.events_of(EventType::AnchorSent).is_empty());
    assert!(b.fake.dropped_of_type(MessageType::AnchorRecord).is_empty());
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(md_localdefender::audit_anchor::read_local_anchors(&path).expect("read").len(), 1, "no duplicate local anchors while down");
    b.fake.set_down(false);
    assert!(wait_until(3.0, || !b.fake.dropped_of_type(MessageType::AnchorRecord).is_empty()).await, "retried once back");
    assert!(wait_until(2.0, || b.events_of(EventType::AnchorSent).len() == 1).await);
    for h in handles {
        h.abort();
    }
}

// ---------------------------------------------------------------------------
// Consent projection (I15, R25)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn consent_update_is_dropped_on_every_switch_change_with_increasing_seq() {
    let b = boot().await;
    assert_eq!(b.fake.setup_calls(), 1);
    b.enable("echo.test", true, true).await;
    let (st, resp) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({ "capture": false }))).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(resp["consent"]["status"], "sent");
    let updates = b.fake.dropped_of_type(MessageType::ConsentUpdate);
    assert_eq!(updates.len(), 2);
    let mut last = 0;
    for env in &updates {
        b.fake.verify(env).expect("signature");
        assert_eq!(env.mailbox_id, b.fake.mailbox_id());
        let p = b.fake.open(env).expect("open");
        assert_eq!(p["pseudonym"], b.state.pseudonym().expect("pseudonym"));
        assert_eq!(p["tier"], 0);
        let seq = p["consent_seq"].as_u64().expect("seq");
        assert!(seq > last, "monotonic");
        last = seq;
    }
    let p = b.fake.open(&updates[1]).expect("open");
    assert_eq!(p["switches"]["echo.test"]["egress"], true);
    assert_eq!(p["switches"]["echo.test"]["capture"], false);
    assert_eq!(p["switches"]["echo.test"]["refine_and_sell"], false);
    assert_eq!(b.events_of(EventType::ConsentSent).len(), 2);
    let sc = b.events_of(EventType::SwitchChanged);
    assert_eq!(sc[1].payload["capture"], false);
    assert_eq!(sc[1].payload["class"], "echo.test");
    // A no-op PUT changes nothing and sends nothing.
    let (st, resp) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(resp["changed"], false);
    assert_eq!(b.fake.dropped_of_type(MessageType::ConsentUpdate).len(), 2);
}

#[tokio::test]
async fn consent_update_is_queued_while_the_mailbox_is_down_and_delivered_when_back() {
    let b = boot().await;
    let handles = spawn_background(b.state.clone());
    b.fake.set_down(true);
    let (st, resp) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(resp["consent"]["status"], "queued");
    assert_eq!(b.state.outbox_count(Some(MessageType::ConsentUpdate)).expect("count"), 1);
    assert!(b.events_of(EventType::ConsentSent).is_empty());
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(b.state.outbox_count(None).expect("count"), 1, "still queued while down");
    // F8: the retry loop ran while down; the outbox records a category, not the error text.
    let pending = b.state.inner().outbox.lock().expect("outbox").pending(10).expect("pending");
    assert_eq!(pending.len(), 1);
    assert!(pending[0].attempts >= 1, "the outbox loop retried while down");
    assert_eq!(pending[0].last_error.as_deref(), Some("transport"));
    b.fake.set_down(false);
    assert!(wait_until(3.0, || b.state.outbox_count(None).unwrap_or(1) == 0).await, "delivered; log tail:\n{}", log_tail(4000));
    let updates = b.fake.dropped_of_type(MessageType::ConsentUpdate);
    assert_eq!(updates.len(), 1);
    let p = b.fake.open(&updates[0]).expect("open");
    assert_eq!(p["consent_seq"], resp["consent"]["consent_seq"]);
    assert_eq!(p["switches"]["echo.test"]["egress"], true);
    assert!(wait_until(2.0, || b.events_of(EventType::ConsentSent).len() == 1).await);
    for h in handles {
        h.abort();
    }
}

#[tokio::test]
async fn purge_deletes_rows_and_outbox_and_sends_all_off() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    b.fake.set_down(true);
    b.enable("other.test", true, false).await; // queued
    assert_eq!(b.state.outbox_count(None).expect("count"), 1);
    b.fake.set_down(false);
    let (st, resp) = b.call("POST", "/v1/account/purge", None).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["orecart_rows_deleted"], 1);
    assert_eq!(resp["outbox_messages_deleted"], 1);
    assert_eq!(resp["consent"]["status"], "sent");
    assert_eq!(b.state.orecart_count().expect("count"), 0);
    assert_eq!(b.state.outbox_count(None).expect("count"), 0);
    assert_eq!(b.events_of(EventType::HostingPurge).len(), 1);
    let updates = b.fake.dropped_of_type(MessageType::ConsentUpdate);
    let p = b.fake.open(updates.last().expect("final update")).expect("open");
    let switches = p["switches"].as_object().expect("obj");
    assert_eq!(switches.len(), 2);
    for (_, s) in switches {
        assert_eq!(s["egress"], false);
        assert_eq!(s["capture"], false);
        assert_eq!(s["refine_and_sell"], false);
    }
    let (_, board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(board["localhost"]["egress"], false);
    let (_, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true);
}

// ---------------------------------------------------------------------------
// Telemetry (I8, R43)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn telemetry_feed_carries_only_class_counts_and_aggregate_bytes() {
    // A catalogue entry so the class name ("local-origin") differs from the host ("localhost").
    let dir = temp_data_dir();
    let catalogue = dir.join("catalogue.json");
    std::fs::write(&catalogue, r#"{ "entries": [ { "suffix": "localhost", "class": "local-origin", "category": "test" } ] }"#).expect("catalogue");
    let b = boot_with(|c| c.catalogue_path = Some(catalogue.clone())).await;
    let origin = start_origin().await;
    b.enable("local-origin", true, true).await;
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    let _ = connect_through(b.proxy, "nowhere.test:1", b"").await; // refused: egress off for a new class
    let outcome = md_localdefender::telemetry::send_telemetry_once(&b.state).await.expect("send");
    assert!(matches!(outcome, md_localdefender::telemetry::TelemetryOutcome::Sent { .. }));
    let feeds = b.fake.dropped_of_type(MessageType::TelemetryFeed);
    assert_eq!(feeds.len(), 1);
    let p = b.fake.open(&feeds[0]).expect("open");
    let feed: TelemetryFeed = serde_json::from_value(p.clone()).expect("feed");
    assert!(!feed.has_local_only());
    assert!(feed.metrics.iter().all(|m| m.privacy_class != PrivacyClass::PerDeviceLocalOnly));
    let text = p.to_string();
    assert!(!text.contains("localhost"), "a destination host must never leave the box: {text}");
    assert!(!text.contains(&origin.port().to_string()));
    let names: Vec<&str> = feed.metrics.iter().map(|m| m.name.as_str()).collect();
    assert!(names.contains(&"connections_total"));
    assert!(names.contains(&"bytes_total"));
    assert!(names.contains(&"egress_refused_total"));
    let refused = feed.metrics.iter().find(|m| m.name == "egress_refused_total").expect("refused");
    assert_eq!(refused.labels.as_ref().and_then(|l| l.class.clone()).as_deref(), Some("nowhere.test"));
    let conns = feed.metrics.iter().find(|m| m.name == "connections_total").expect("connections");
    assert_eq!(conns.labels.as_ref().and_then(|l| l.class.clone()).as_deref(), Some("local-origin"));
    assert_eq!(b.rows()[0].dst_host, "localhost", "the row keeps the host; the feed carries only the class");
    assert_eq!(b.events_of(EventType::TelemetrySent).len(), 1);
}

// ---------------------------------------------------------------------------
// Management API guard (R85)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn peer_outside_the_lan_cidrs_gets_403_and_a_lan_peer_200() {
    let b = boot_with(|c| c.mgmt_allowed_cidrs = Config::parse_cidrs("10.0.0.0/8, 192.168.0.0/16").expect("cidrs")).await;
    let (st, body) = call(&b.router, "GET", "/v1/switchboard", None, LAN_PEER, Some(TOKEN)).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "127.0.0.1 is outside the configured LAN");
    assert!(body.get("error").is_some() && body.as_object().map(|o| o.len()) == Some(1), "no switchboard in the body");
    let (st, _) = call(&b.router, "GET", "/v1/switchboard", None, "192.168.1.9:5000", Some(TOKEN)).await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = call(&b.router, "GET", "/v1/switchboard", None, WAN_PEER, Some(TOKEN)).await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let lan = boot().await;
    let (st, _) = lan.call("GET", "/v1/switchboard", None).await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn missing_or_wrong_token_gets_401_and_healthz_needs_none() {
    let b = boot().await;
    let (st, _) = call(&b.router, "GET", "/v1/switchboard", None, LAN_PEER, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = call(&b.router, "GET", "/v1/switchboard", None, LAN_PEER, Some("not-the-token")).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, health) = call(&b.router, "GET", "/healthz", None, LAN_PEER, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(health["status"], "ok");
    assert_eq!(health["service"], "md-localdefender");
    assert!(health["version"].is_string());
}

// ---------------------------------------------------------------------------
// Identity, summary, tracker view, education, rotation, restart
// ---------------------------------------------------------------------------

#[tokio::test]
async fn identity_returns_pseudonym_and_mailbox_id() {
    let b = boot().await;
    let (st, id) = b.call("GET", "/v1/identity", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(id["pseudonym"], b.state.pseudonym().expect("pseudonym"));
    assert_eq!(id["pseudonym"].as_str().map(str::len), Some(64));
    assert_eq!(id["mailbox_id"], b.fake.mailbox_id());
    assert_ne!(id["pseudonym"], id["mailbox_id"]);
}

#[tokio::test]
async fn orecart_summary_counts_per_class_and_rows_only_on_request() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    for _ in 0..2 {
        let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    }
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 2).await);
    let (st, summary) = b.call("GET", "/v1/orecart/summary", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(summary["localhost"]["connections"], 2);
    assert!(!summary.to_string().contains("dst_host"));
    let (st, with_rows) = b.call("GET", "/v1/orecart/summary?rows=true", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(with_rows["classes"]["localhost"]["connections"], 2);
    assert_eq!(with_rows["rows"].as_array().map(Vec::len), Some(2));
    assert_eq!(with_rows["rows"][0]["dst_host"], "localhost");
}

#[tokio::test]
async fn tracker_view_is_built_from_metadata_only() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    let (st, view) = b.call("GET", "/v1/education/tracker-view", None).await;
    assert_eq!(st, StatusCode::OK);
    let cls = &view["localhost"];
    assert_eq!(cls["connection_count"], 1);
    for k in ["destinations", "connection_count", "bytes", "first_seen", "last_seen", "hours_of_day"] {
        assert!(cls.get(k).is_some(), "{k}");
    }
    assert_eq!(cls["destinations"], json!(["localhost"]));
    assert_eq!(cls["hours_of_day"].as_array().map(Vec::len), Some(24));
    assert_eq!(cls["hours_of_day"].as_array().expect("h").iter().map(|v| v.as_u64().unwrap_or(0)).sum::<u64>(), 1);
    assert!(!view.to_string().contains(SECRET));
    let (st, lessons) = b.call("GET", "/v1/education/lessons", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(lessons["lessons"][0]["id"], 1);
    assert_eq!(lessons["lessons"][0]["counsel_review"], "pending");
}

#[tokio::test]
async fn ask_sends_a_prompt_without_identifiers_to_the_inference_service() {
    // A stub I4 that records the request body and answers a canned completion.
    let seen: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let seen2 = seen.clone();
    let stub = Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let seen = seen2.clone();
            async move {
                seen.lock().expect("seen").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-1", "object": "chat.completion", "created": 0, "model": "md-canned-1",
                    "choices": [{ "index": 0, "message": { "role": "assistant", "content": "Connection metadata alone reveals your routine." }, "finish_reason": "stop" }],
                    "usage": { "prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2 }
                }))
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, stub).await;
    });
    let b = boot_with(|c| c.inference_url = format!("http://{addr}")).await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    let _ = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    let (st, resp) = b.call("POST", "/v1/education/ask", Some(json!({ "question": "what can a tracker see?" }))).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert!(resp["answer"].as_str().expect("answer").contains("metadata"));
    assert_eq!(resp["model"], "md-canned-1");
    let bodies = seen.lock().expect("seen").clone();
    assert_eq!(bodies.len(), 1);
    let text = bodies[0].to_string();
    assert!(!text.contains(b.state.pseudonym().expect("pseudonym")));
    assert!(!text.contains(&b.fake.mailbox_id()));
    assert!(!text.contains(&b.fake.current_token()));
    assert!(!text.contains(TOKEN));
    assert!(!text.contains(&origin.port().to_string()));
    assert!(text.contains("Classes seen: localhost (1)"), "{text}");
    let keys: Vec<&String> = bodies[0].as_object().expect("obj").keys().collect();
    assert_eq!(keys, ["messages", "model"]);
    let (st, _) = b.call("POST", "/v1/education/ask", Some(json!({ "question": "" }))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn token_rotation_updates_the_session_and_appends_an_event() {
    let b = boot().await;
    let before = b.state.session().expect("session").token;
    md_localdefender::transport::rotate_token(&b.state).await.expect("rotate");
    let after = b.state.session().expect("session").token;
    assert_ne!(before, after);
    assert_eq!(after, b.fake.current_token());
    assert_eq!(b.fake.rotations(), 1);
    assert_eq!(b.events_of(EventType::TokenRotated).len(), 1);
    let on_disk = md_localdefender::session::MailboxSession::load(&b.cfg.session_path()).expect("load").expect("some");
    assert_eq!(on_disk.token, after);
    b.enable("echo.test", true, false).await;
    assert_eq!(b.fake.dropped_of_type(MessageType::ConsentUpdate).len(), 1, "drops work with the rotated token");
}

#[tokio::test]
async fn expired_token_is_recovered_by_reauth_and_the_drop_succeeds() {
    let b = boot().await;
    let before = b.state.session().expect("session").token;
    b.fake.expire_token();
    // The next drop meets a 401; rotation is refused too (expired); the box
    // re-authenticates with its key and the drop goes through (R67, R68).
    let (st, resp) = b.call("PUT", "/v1/switchboard/echo.test", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["consent"]["status"], "sent");
    assert_eq!(b.fake.reauths(), 1);
    assert_eq!(b.fake.rotations(), 0, "the expired token could not rotate");
    assert_eq!(b.fake.dropped_of_type(MessageType::ConsentUpdate).len(), 1);
    let after = b.state.session().expect("session").token;
    assert_ne!(after, before);
    assert_eq!(after, b.fake.current_token());
    let on_disk = md_localdefender::session::MailboxSession::load(&b.cfg.session_path()).expect("load").expect("some");
    assert_eq!(on_disk.token, after);
    let rotated = b.events_of(EventType::TokenRotated);
    assert_eq!(rotated.len(), 1);
    assert_eq!(rotated[0].payload["reason"], "reauth");
    assert!(rotated[0].payload["token_expires_at"].is_string());
    // Subsequent drops use the recovered token without another re-authentication.
    b.enable("other.test", true, false).await;
    assert_eq!(b.fake.reauths(), 1);
    assert_eq!(b.fake.dropped_of_type(MessageType::ConsentUpdate).len(), 2);
    assert_eq!(b.fake.setup_calls(), 1, "never a second setup");
    let (_, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true);
}

#[tokio::test]
async fn rotation_loop_path_reauthenticates_on_401_and_survives_a_dead_mailbox() {
    let b = boot().await;
    b.fake.expire_token();
    // The scheduled rotation meets a 401 and falls back to re-authentication.
    md_localdefender::transport::rotate_or_reauthenticate(&b.state).await.expect("recovered");
    assert_eq!((b.fake.rotations(), b.fake.reauths()), (0, 1));
    assert_eq!(b.events_of(EventType::TokenRotated).len(), 1);
    assert_eq!(b.events_of(EventType::TokenRotated)[0].payload["reason"], "reauth");
    // With a working token the same call is a plain rotation.
    md_localdefender::transport::rotate_or_reauthenticate(&b.state).await.expect("rotated");
    assert_eq!((b.fake.rotations(), b.fake.reauths()), (1, 1));
    assert!(b.events_of(EventType::TokenRotated)[1].payload.get("reason").is_none());
    // Expired again while the mailbox is down: the error comes back (the
    // caller retries on its cadence), nothing panics, the session stays.
    b.fake.expire_token();
    b.fake.set_down(true);
    let err = md_localdefender::transport::rotate_or_reauthenticate(&b.state).await.expect_err("down");
    assert_eq!(md_localdefender::transport::failure_category(&err), "transport");
    assert!(b.state.session().is_some());
    assert_eq!(b.fake.reauths(), 1);
    b.fake.set_down(false);
    md_localdefender::transport::rotate_or_reauthenticate(&b.state).await.expect("recovered once back");
    assert_eq!(b.fake.reauths(), 2);
    assert!(!captured_log().contains(&b.fake.mailbox_id()), "no mailbox_id in the log");
    assert!(!captured_log().contains(b.state.pseudonym().expect("pseudonym")), "no pseudonym in the log");
}

#[tokio::test]
async fn state_survives_a_restart_without_repeating_setup() {
    let b = boot().await;
    b.enable("echo.test", true, true).await;
    let seq_before = b.state.consent_seq();
    let client: Arc<dyn MailboxClient> = b.fake.clone();
    let again = build_state(b.cfg.clone(), client).await.expect("rebuild");
    assert_eq!(b.fake.setup_calls(), 1, "the session file is reused");
    assert_eq!(again.pseudonym().expect("pseudonym"), b.state.pseudonym().expect("pseudonym"));
    assert_eq!(again.session().expect("session").mailbox_id, b.fake.mailbox_id());
    assert!(again.switchboard()["echo.test"].switches.egress);
    assert_eq!(again.consent_seq(), seq_before);
    assert_eq!(again.audit_len().expect("len"), b.state.audit_len().expect("len"));
    let (seq, _) = again.build_consent_update().expect("build");
    assert_eq!(seq, seq_before + 1, "consent_seq keeps counting");
}

#[tokio::test]
async fn box_serves_the_proxy_when_the_mailbox_is_unreachable_at_boot() {
    init_log();
    let dir = temp_data_dir();
    seed_identity(&dir);
    let cfg = test_config(&dir);
    let fake = Arc::new(FakeMailbox::new());
    fake.set_down(true);
    let client: Arc<dyn MailboxClient> = fake.clone();
    let state = build_state(cfg.clone(), client).await.expect("build_state without mailbox");
    assert!(state.session().is_none());
    let router = mgmt_router(state.clone());
    let (st, id) = call(&router, "GET", "/v1/identity", None, LAN_PEER, Some(TOKEN)).await;
    assert_eq!(st, StatusCode::OK);
    assert!(id["mailbox_id"].is_null());
    let (st, resp) = call(&router, "PUT", "/v1/switchboard/echo.test", Some(json!({ "egress": true })), LAN_PEER, Some(TOKEN)).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["consent"]["status"], "queued");
    let handles = spawn_background(state.clone());
    fake.set_down(false);
    assert!(wait_until(3.0, || state.session().is_some()).await, "setup retried in the background");
    assert!(wait_until(3.0, || state.outbox_count(None).unwrap_or(1) == 0).await, "queued consent delivered");
    assert_eq!(fake.dropped_of_type(MessageType::ConsentUpdate).len(), 1);
    for h in handles {
        h.abort();
    }
}

// ---------------------------------------------------------------------------
// Proxy credentials (A-14, R116)
// ---------------------------------------------------------------------------

const PROXY_USER: &str = "md-1a2b3c4d";
const PROXY_PASS: &str = "pw-ZmVlZGZhY2U-never-logged";

fn basic_header(user: &str, pass: &str) -> String {
    format!("Proxy-Authorization: Basic {}", B64.encode(format!("{user}:{pass}")))
}

#[tokio::test]
async fn proxy_requires_credentials_when_configured_and_records_nothing_on_407() {
    let b = boot_with(|c| c.proxy_auth = Some(format!("{PROXY_USER}:{PROXY_PASS}").parse().expect("credentials"))).await;
    let origin = start_origin().await;
    let target = format!("localhost:{}", origin.port());
    // No credentials → 407 with the challenge.
    let (status, out) = connect_through_with(b.proxy, &target, "", b"").await;
    assert_eq!(status, 407);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("Proxy-Authenticate: Basic realm=\"MineDefender\""), "{text}");
    // Wrong password, wrong user, wrong scheme → 407.
    for header in [basic_header(PROXY_USER, "wrong"), basic_header("someone", PROXY_PASS), format!("Proxy-Authorization: Bearer {PROXY_PASS}")] {
        let (status, _) = connect_through_with(b.proxy, &target, &format!("{header}\r\n"), b"").await;
        assert_eq!(status, 407, "{header}");
    }
    // Absolute-form HTTP without credentials → 407 too.
    let (status, _) = http_through(b.proxy, &format!("http://localhost:{}/", origin.port()), &target, "").await;
    assert_eq!(status, 407);
    // Nothing was recorded by any of those: no class, no notice, no event, no row.
    assert!(b.events().is_empty(), "no audit event after a 407: {:?}", b.events());
    let (_, notices) = b.call("GET", "/v1/notices", None).await;
    assert!(notices.as_array().expect("array").is_empty(), "no notice after a 407");
    let (_, board) = b.call("GET", "/v1/switchboard", None).await;
    assert!(board.as_object().expect("obj").is_empty(), "no class after a 407");
    assert_eq!(b.state.orecart_count().expect("count"), 0, "no OreCart row after a 407");
    // The right credentials take the normal path: default deny first (R8), then the tunnel.
    let good = format!("{}\r\n", basic_header(PROXY_USER, PROXY_PASS));
    let (status, _) = connect_through_with(b.proxy, &target, &good, b"").await;
    assert_eq!(status, 403);
    assert_eq!(b.events_of(EventType::NoticeRaised).len(), 1);
    b.enable("localhost", true, true).await;
    let (status, out) = connect_through_with(b.proxy, &target, &good, &tunnel_payload()).await;
    assert_eq!(status, 200);
    assert!(contains(&out, SECRET.as_bytes()));
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
    // Absolute form with credentials: 200, and the credential header is not forwarded to the origin.
    let (status, out) = http_through(b.proxy, &format!("http://localhost:{}/", origin.port()), &target, &basic_header(PROXY_USER, PROXY_PASS)).await;
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&out));
    assert!(contains(&out, b"origin saw"));
    assert!(!contains(&out, B64.encode(format!("{PROXY_USER}:{PROXY_PASS}")).as_bytes()), "Proxy-Authorization is stripped before forwarding");
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 2).await);
    // The password reaches neither a log line nor a data file (hard rule 4).
    let log = captured_log();
    assert!(!log.contains(PROXY_PASS), "the proxy password must never be logged");
    assert!(!log.contains(&B64.encode(format!("{PROXY_USER}:{PROXY_PASS}"))), "the credential header must never be logged");
    for (name, bytes) in b.data_bytes() {
        assert!(!contains(&bytes, PROXY_PASS.as_bytes()), "{name} contains the proxy password");
    }
    b.assert_secret_absent_from_data();
}

#[tokio::test]
async fn proxy_without_configured_credentials_ignores_the_header() {
    let b = boot().await;
    let origin = start_origin().await;
    b.enable("localhost", true, true).await;
    let (status, _) = connect_through_with(b.proxy, &format!("localhost:{}", origin.port()), &format!("{}\r\n", basic_header("x", "y")), &tunnel_payload()).await;
    assert_eq!(status, 200, "MD_PROXY_AUTH unset: any header is accepted");
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 1).await);
}

// ---------------------------------------------------------------------------
// Migration bundle: export, awaiting-import boot, import (R116, R6, R26, R81)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn export_then_import_into_a_fresh_box_continues_the_chain_and_the_switchboard() {
    let a = boot().await;
    let origin = start_origin().await;
    a.enable("localhost", true, true).await;
    a.enable("tracker.test", true, false).await;
    let _ = connect_through(a.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert!(wait_until(3.0, || a.state.orecart_count().unwrap_or(0) == 1).await);
    let (_, a_identity) = a.call("GET", "/v1/identity", None).await;
    assert_eq!(a_identity["awaiting_import"], false);
    assert!(a_identity["pseudonym"].is_string() && a_identity["mailbox_id"].is_string());
    let (_, a_board) = a.call("GET", "/v1/switchboard", None).await;
    assert_eq!(a_board.as_object().map(|o| o.len()), Some(2));
    let seq_before = a.state.consent_seq();
    let len_before_export = a.state.audit_len().expect("len");

    // Export: the bundle, the key shown once, the audit record.
    let (st, export) = a.call("POST", "/v1/account/export", None).await;
    assert_eq!(st, StatusCode::OK, "{export}");
    let mut keys: Vec<&String> = export.as_object().expect("obj").keys().collect();
    keys.sort();
    assert_eq!(keys, ["bundle", "bundle_id", "migration_key", "size_bytes", "verification"]);
    assert_eq!(export["bundle"]["alg"], "AES-256-GCM");
    // The migration check of the export: a 12-character code over one connection and two classes.
    let check = &export["verification"];
    let code = check["code"].as_str().expect("code").to_string();
    assert_eq!(code.len(), 14, "{code}");
    assert!(code.split('-').count() == 3 && code.chars().all(|c| c == '-' || "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c)), "{code}");
    assert_eq!((check["connections"].as_u64(), check["classes"].as_u64()), (Some(1), Some(2)));
    let (st, v) = a.call("GET", "/v1/account/verification", None).await;
    assert_eq!((st, v["code"].as_str()), (StatusCode::NOT_FOUND, Some("no_import")), "a box that was never restored has no check to show");
    let key_b64 = export["migration_key"].as_str().expect("migration_key").to_string();
    assert_eq!(B64.decode(&key_b64).expect("b64").len(), 32);
    let exported = a.events_of(EventType::BundleExported);
    assert_eq!(exported.len(), 1);
    assert_eq!(exported[0].seq, len_before_export + 1);
    assert_eq!(exported[0].payload["bundle_id"], export["bundle_id"]);
    assert_eq!(exported[0].payload["chain_length"], len_before_export + 1);
    let (_, a_head) = a.call("GET", "/v1/audit/head", None).await;
    let old_len = a_head["chain_length"].as_u64().expect("chain_length");
    assert_eq!(old_len, len_before_export + 1, "the exported chain ends with bundle.exported");
    let old_head = a_head["head_hash"].as_str().expect("head_hash").to_string();
    assert_eq!(old_head, exported[0].hash);

    // A fresh box awaiting its bundle: identity null, proxy 503, API 503, export 409, nothing on disk.
    let b = boot_awaiting(a.fake.clone()).await;
    assert!(b.state.awaiting_import());
    let (st, id) = b.call("GET", "/v1/identity", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(id, json!({ "pseudonym": null, "mailbox_id": null, "awaiting_import": true }));
    let (status, out) = connect_through(b.proxy, &format!("localhost:{}", origin.port()), b"").await;
    assert_eq!(status, 503, "{}", String::from_utf8_lossy(&out));
    let (st, v) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["code"], "awaiting_import");
    let (st, v) = b.call("PUT", "/v1/switchboard/x.test", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    let (st, v) = b.call("POST", "/v1/account/export", None).await;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "awaiting_import");
    let (st, v) = b.call("GET", "/v1/account/verification", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    let (st, health) = call(&b.router, "GET", "/healthz", None, LAN_PEER, None).await;
    assert_eq!((st, health["status"].as_str()), (StatusCode::OK, Some("ok")));
    assert_eq!(std::fs::read_dir(&b.dir).expect("dir").count(), 0, "an awaiting box writes nothing before the import");
    assert_eq!(a.fake.setup_calls(), 1, "the fresh box never sets up: the bundle brings the session");

    // Import.
    let body = json!({ "migration_key": key_b64, "bundle": export["bundle"] });
    let (st, imported) = b.call("POST", "/v1/account/import", Some(body.clone())).await;
    assert_eq!(st, StatusCode::OK, "{imported}");
    assert_eq!(imported["bundle_id"], export["bundle_id"]);
    assert_eq!(imported["restored_from_head"], old_head);
    assert_eq!(imported["chain_length_before"], old_len);
    assert_eq!(imported["chain_length"], old_len + 1);
    assert_eq!(imported["restore_seq"], old_len + 1);
    assert_eq!(imported["consent_seq"], seq_before, "the imported consent_seq (R25)");
    // The importing box computed the same check from what arrived, and keeps showing it.
    assert_eq!(imported["verification"], export["verification"], "equal codes: the whole bundle is on this box");
    assert_eq!(imported["verification"]["chain_length"], old_len);
    let (st, shown) = b.call("GET", "/v1/account/verification", None).await;
    assert_eq!(st, StatusCode::OK, "{shown}");
    assert_eq!((&shown["bundle_id"], &shown["verification"]), (&export["bundle_id"], &export["verification"]));
    assert!(shown["imported_at"].is_string());
    assert!(!shown.to_string().contains(a_identity["pseudonym"].as_str().expect("p")) && !shown.to_string().contains(&key_b64), "the check carries no pseudonym and no key");
    assert!(!imported.to_string().contains(a_identity["pseudonym"].as_str().expect("p")), "no pseudonym in the import response");

    // R81: the chain verifies, is one longer and ends with `restore` linked to the old head.
    let (_, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true, "{verify}");
    assert_eq!(verify["length"], old_len + 1);
    let events = b.events();
    let last = events.last().expect("events");
    assert_eq!(last.event_type, EventType::Restore);
    assert_eq!(last.seq, old_len + 1);
    assert_eq!(last.prev_hash, old_head);
    assert_eq!(last.payload["restored_from_head"], old_head);
    assert_eq!(last.payload["chain_length_before"], old_len);
    assert_eq!(last.payload["bundle_id"], export["bundle_id"]);
    assert_eq!(events[events.len() - 2].event_type, EventType::BundleExported, "the export record travelled with the chain");
    assert_eq!(events[0].prev_hash, "0".repeat(64));

    // Same identity, same mailbox session, same switchboard, same rows.
    let (_, b_identity) = b.call("GET", "/v1/identity", None).await;
    assert_eq!(b_identity["pseudonym"], a_identity["pseudonym"]);
    assert_eq!(b_identity["mailbox_id"], a_identity["mailbox_id"]);
    assert_eq!(b_identity["awaiting_import"], false);
    assert!(!b.state.awaiting_import());
    let (_, b_board) = b.call("GET", "/v1/switchboard", None).await;
    assert_eq!(b_board, a_board, "the switchboard is identical");
    assert_eq!(b.state.consent_seq(), seq_before, "consent_seq travelled with the switchboard");
    assert_eq!(b.state.orecart_count().expect("count"), 1);
    assert_eq!(b.rows()[0].dst_host, "localhost");

    // Afterwards the restored box runs normally: a switch change drops a
    // consent.update with a greater consent_seq, signed with the same
    // registered key, through the same mailbox (Layer-1's binding holds).
    let dropped_before = b.fake.dropped_of_type(MessageType::ConsentUpdate).len();
    let (st, resp) = b.call("PUT", "/v1/switchboard/other.test", Some(json!({ "egress": true }))).await;
    assert_eq!(st, StatusCode::OK, "{resp}");
    assert_eq!(resp["consent"]["status"], "sent");
    assert_eq!(resp["consent"]["consent_seq"], seq_before + 1);
    assert_eq!(b.state.consent_seq(), seq_before + 1);
    let updates = b.fake.dropped_of_type(MessageType::ConsentUpdate);
    assert_eq!(updates.len(), dropped_before + 1);
    let last_update = updates.last().expect("consent.update after the import");
    assert_eq!(last_update.mailbox_id, a.fake.mailbox_id());
    b.fake.verify(last_update).expect("same identity, same registered key");
    let p = b.fake.open(last_update).expect("open");
    assert_eq!(p["consent_seq"], seq_before + 1);
    assert_eq!(p["pseudonym"], a_identity["pseudonym"]);
    assert_eq!(p["switches"]["localhost"]["egress"], true);
    assert_eq!(p["switches"]["other.test"]["egress"], true);
    assert_eq!(b.events().last().expect("events").event_type, EventType::ConsentSent, "the chain keeps growing after restore");
    // Its proxy serves and records into its own data dir.
    let (status, _) = connect_through(b.proxy, &format!("localhost:{}", origin.port()), &tunnel_payload()).await;
    assert_eq!(status, 200);
    assert!(wait_until(3.0, || b.state.orecart_count().unwrap_or(0) == 2).await);
    assert_eq!(a.state.orecart_count().expect("count"), 1, "the old box is untouched");
    for name in ["identity.json", "mailbox_session.json", "switchboard.json", "audit.db", "orecart.db", "outbox.db"] {
        assert!(b.dir.join(name).exists(), "{name} is on the new box's disk");
    }
    assert!(!b.dir.join(format!("import-{}", export["bundle_id"].as_str().expect("id"))).exists(), "no staging leftovers");

    // A box with an identity refuses an import: the restored one and the old one alike.
    let (st, v) = b.call("POST", "/v1/account/import", Some(body.clone())).await;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "already_initialised");
    let (st, v) = a.call("POST", "/v1/account/import", Some(body)).await;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["code"], "already_initialised");

    // A restart of the new box finds everything on disk and boots normally.
    let client: Arc<dyn MailboxClient> = b.fake.clone();
    let again = build_state(b.cfg.clone(), client).await.expect("rebuild");
    assert!(!again.awaiting_import());
    assert_eq!(again.pseudonym().expect("pseudonym"), a.state.pseudonym().expect("pseudonym"));
    assert_eq!(again.session().expect("session").mailbox_id, a.fake.mailbox_id());
    assert_eq!(again.audit_len().expect("len"), b.state.audit_len().expect("len"));
    assert!(again.switchboard()["localhost"].switches.capture);
    assert_eq!(a.fake.setup_calls(), 1, "still never a second setup");

    // After the customer confirms, the hosted copy is purged: hosting.purge is its last event (R5).
    let (st, _) = a.call("POST", "/v1/account/purge", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(a.events().last().expect("events").event_type, EventType::HostingPurge);
    let (_, verify) = a.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true);
}

/// Re-seal a modified manifest under the same key.
fn reseal(key_b64: &str, manifest: &Value) -> Value {
    let key: [u8; 32] = B64.decode(key_b64).expect("b64").try_into().expect("32 bytes");
    let sealed = md_core::pq::seal_symmetric(&key, &serde_json::to_vec(manifest).expect("json")).expect("seal");
    serde_json::to_value(sealed).expect("value")
}

#[tokio::test]
async fn bundle_hides_the_pseudonym_and_import_refuses_wrong_key_tampering_and_broken_chains() {
    let a = boot().await;
    a.enable("echo.test", true, false).await;
    let pseudonym = a.state.pseudonym().expect("pseudonym").to_string();
    let (st, export) = a.call("POST", "/v1/account/export", None).await;
    assert_eq!(st, StatusCode::OK, "{export}");
    let key_b64 = export["migration_key"].as_str().expect("key").to_string();

    // Never in clear: not in the response JSON, not in the ciphertext bytes.
    assert!(!export.to_string().contains(&pseudonym), "the pseudonym must not appear in the export response");
    let ct = B64.decode(export["bundle"]["ct"].as_str().expect("ct")).expect("b64");
    assert!(!contains(&ct, pseudonym.as_bytes()), "the pseudonym must not appear in the ciphertext");
    assert_eq!(export["size_bytes"], ct.len());
    // Only inside the sealed files: open the bundle with the key.
    let key: [u8; 32] = B64.decode(&key_b64).expect("b64").try_into().expect("32 bytes");
    let sealed: SymmetricSealed = serde_json::from_value(export["bundle"].clone()).expect("sealed");
    let plaintext = md_core::pq::open_symmetric(&key, &sealed).expect("open with the migration key");
    let manifest: Value = serde_json::from_slice(&plaintext).expect("json");
    md_core::schemas::validate_migration_bundle(&manifest).expect("the manifest satisfies its schema");
    assert!(!manifest.to_string().contains(&pseudonym), "the manifest carries only the hash (R24)");
    assert_eq!(manifest["pseudonym_hash"], md_core::pq::sha3_256_hex(pseudonym.as_bytes()));
    assert_eq!(manifest["bundle_id"], export["bundle_id"]);
    assert_eq!(manifest["bundle_version"], 1);
    assert_eq!(manifest["audit_head"]["chain_length"], a.state.audit_len().expect("len"));
    let identity_json = B64.decode(manifest["files"]["identity.json"].as_str().expect("b64")).expect("b64");
    assert!(contains(&identity_json, pseudonym.as_bytes()), "the pseudonym lives only inside the sealed identity.json");
    assert!(manifest["files"]["mailbox_session.json"].is_string(), "the session travels (same mailbox)");
    let session_json = B64.decode(manifest["files"]["mailbox_session.json"].as_str().expect("b64")).expect("b64");
    assert!(contains(&session_json, a.fake.mailbox_id().as_bytes()));
    for db in ["audit.db", "orecart.db", "outbox.db"] {
        let bytes = B64.decode(manifest["files"][db].as_str().expect("b64")).expect("b64");
        assert!(bytes.starts_with(b"SQLite format 3\0"), "{db} is a SQLite file");
    }
    // The snapshot carries the WAL content: the audit.db inside the bundle verifies on its own.
    let scratch = temp_data_dir();
    let audit_path = scratch.join("audit.db");
    std::fs::write(&audit_path, B64.decode(manifest["files"]["audit.db"].as_str().expect("b64")).expect("b64")).expect("write");
    let chain = md_core::audit::AuditChain::open(&audit_path).expect("open");
    assert_eq!(chain.verify_chain().expect("verify"), a.state.audit_len().expect("len"));
    assert_eq!(chain.head().expect("head").expect("some").head_hash, manifest["audit_head"]["head_hash"]);
    drop(chain);

    // Refusals leave the fresh box fresh.
    let b = boot_awaiting(a.fake.clone()).await;
    let import = |body: Value| b.call("POST", "/v1/account/import", Some(body));
    let (st, v) = import(json!({ "migration_key": B64.encode([7u8; 32]), "bundle": export["bundle"] })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "bundle_does_not_open");
    let (st, v) = import(json!({ "migration_key": "AQID", "bundle": export["bundle"] })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "bad_migration_key");
    let mut tampered = export["bundle"].clone();
    let mut ct_bytes = ct.clone();
    let mid = ct_bytes.len() / 2;
    ct_bytes[mid] ^= 0x01;
    tampered["ct"] = json!(B64.encode(ct_bytes));
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": tampered })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "bundle_does_not_open");
    let (st, v) = import(json!({ "migration_key": key_b64 })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "invalid_body");
    let (st, _) = b.call("POST", "/v1/account/import", Some(json!("not an object"))).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    // A manifest that opens but lies: wrong head, wrong pseudonym hash, unknown file, a chain with a rewritten row.
    let mut wrong_head = manifest.clone();
    wrong_head["audit_head"]["head_hash"] = json!("0".repeat(64));
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": reseal(&key_b64, &wrong_head) })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "audit_head_mismatch");
    let mut wrong_hash = manifest.clone();
    wrong_hash["pseudonym_hash"] = json!("f".repeat(64));
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": reseal(&key_b64, &wrong_hash) })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "pseudonym_hash_mismatch");
    let mut extra_file = manifest.clone();
    extra_file["files"]["local-anchors.jsonl"] = json!("AQID");
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": reseal(&key_b64, &extra_file) })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "invalid_bundle");
    assert!(!v["error"].as_str().expect("error").contains("AQID"), "no bundle content is echoed");
    {
        // Rewrite one row of the chain (dropping the append-only guard first) and declare the same head.
        let conn = rusqlite::Connection::open(&audit_path).expect("open");
        conn.execute_batch("DROP TRIGGER events_append_only_no_update; UPDATE events SET payload_json = '{\"forged\":true}' WHERE seq = 1;").expect("forge");
        drop(conn);
    }
    let mut broken = manifest.clone();
    broken["files"]["audit.db"] = json!(B64.encode(std::fs::read(&audit_path).expect("read")));
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": reseal(&key_b64, &broken) })).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "audit_chain_broken");
    assert!(b.state.awaiting_import(), "every refusal leaves the box fresh");
    let (_, id) = b.call("GET", "/v1/identity", None).await;
    assert_eq!(id["awaiting_import"], true);
    assert_eq!(std::fs::read_dir(&b.dir).expect("dir").count(), 0, "a refused import leaves nothing behind");
    // The genuine bundle still imports.
    let (st, v) = import(json!({ "migration_key": key_b64, "bundle": export["bundle"] })).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(!b.state.awaiting_import());
    let (_, verify) = b.call("GET", "/v1/audit/verify", None).await;
    assert_eq!(verify["ok"], true);
    assert!(!captured_log().contains(&pseudonym), "no pseudonym in the log");
}

#[tokio::test]
async fn service_replies_are_picked_up_verified_and_acked() {
    let b = boot().await;
    let session = b.state.session().expect("session");
    let reply = b
        .fake
        .reply_envelope(&session.mailbox_id, &json!({ "transaction_id": "tx-1", "body": { "answer": "hello" } }), &b.state.identity().expect("identity").kem_public_key())
        .expect("reply");
    let receipt = b.fake.push_inbox(reply);
    let n = md_localdefender::transport::pickup_replies(&b.state).await.expect("pickup");
    assert_eq!(n, 1);
    assert_eq!(b.fake.acked(), vec![receipt]);
    let (st, inbox) = b.call("GET", "/v1/inbox", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(inbox["replies"][0]["reply"]["body"]["answer"], "hello");
}
