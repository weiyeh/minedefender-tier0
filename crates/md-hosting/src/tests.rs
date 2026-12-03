//! Unit tests of `md-hosting` against the [`FakeRuntime`], the
//! [`FakeMailboxAdmin`] and an in-process fake box (an axum router on an
//! ephemeral port that answers `/healthz`, `/v1/switchboard`,
//! `PUT /v1/switchboard/{class}`, `/v1/orecart/summary`, `/v1/identity`,
//! `/v1/account/export` and `/v1/account/purge`, each checking
//! `Authorization: Bearer <mgmt token>`). Each test names the ruling it
//! covers (R116, R24, R5, A-14, hard rule 4).

use crate::config::{parse_env_extra, parse_port_range, Config, RuntimeKind};
use crate::docker::{create_body, map_state, mgmt_base_url, volume_request, CONTAINER_LABEL};
use crate::http::{bearer_matches, raw_mgmt_target, router, MAX_BODY_BYTES};
use crate::mailbox_admin::{AdminError, FakeMailboxAdmin, HttpMailboxAdmin, MailboxAdmin};
use crate::runtime::{
    ContainerRuntime, ContainerSpec, ContainerStatus, FakeRuntime, Journal, RuntimeHandle,
    CONTAINER_PROXY_PORT,
};
use crate::service::{
    is_class, is_digits, is_uuid, percent_decode_once, validate_relay, RelayTarget, ServiceError,
};
use crate::store::{NewCustomer, Store, StoreError, MIGRATION_1};
use crate::{build_state, in_memory_state, AppState};
use axum::body::{to_bytes, Body, Bytes};
use axum::extract::{Path, RawQuery, Request, State};
use axum::http::{header, HeaderMap, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use bollard::models::{ContainerState, ContainerStateStatusEnum, Health, HealthStatusEnum};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

const TOKEN: &str = "hosting-test-token";
const ADMIN_TOKEN: &str = "mailbox-admin-test-token";
/// Values the fake box returns that must never land in `hosting.db`
/// (R116: hosting never stores the migration key or the bundle).
const MIGRATION_KEY: &str = "MIGRATION-KEY-must-not-be-stored-by-hosting";
const BUNDLE_CT: &str = "CIPHERTEXT-must-not-be-stored-by-hosting";
const PSEUDONYM: &str = "PSEUDONYM-must-not-be-relayed";

// ---------------------------------------------------------------------------
// fixtures
// ---------------------------------------------------------------------------

/// A unique directory under `$R/tmp/md-hosting-tests` (never `/tmp`),
/// removed when dropped.
struct TestDir(PathBuf);

impl TestDir {
    fn new(tag: &str) -> Self {
        let base = PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tmp/md-hosting-tests"
        ));
        let dir = base.join(format!("{tag}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
        Self(dir)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn test_config() -> Config {
    Config {
        hosting_token: TOKEN.into(),
        mailbox_url: "http://mailbox.test:8100".into(),
        mailbox_admin_token: ADMIN_TOKEN.into(),
        public_host: "proxy.test".into(),
        inference_url: "http://inference.test:8102".into(),
        container_env_extra: vec![("MD_TEST_EXTRA".into(), "1".into())],
        runtime: RuntimeKind::Fake,
        localdefender_image: "minedefender/md-localdefender:test".into(),
        network: "test_default".into(),
        ..Default::default()
    }
}

#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    query: Option<String>,
    auth: Option<String>,
    body: Value,
}

#[derive(Default)]
struct FakeBoxInner {
    expected_token: Option<String>,
    seen: Vec<Seen>,
    purges: u32,
}

/// The in-process stand-in for a customer's `md-localdefender` management API.
struct FakeBox {
    inner: Mutex<FakeBoxInner>,
    journal: Journal,
}

impl FakeBox {
    fn lock(&self) -> std::sync::MutexGuard<'_, FakeBoxInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn expect_token(&self, token: &str) {
        self.lock().expected_token = Some(token.to_owned());
    }

    fn seen(&self) -> Vec<Seen> {
        self.lock().seen.clone()
    }

    fn purges(&self) -> u32 {
        self.lock().purges
    }
}

fn export_value() -> Value {
    json!({
        "bundle_id": "bndl_0123",
        "migration_key": MIGRATION_KEY,
        "bundle": { "alg": "AES-256-GCM", "nonce": "bm9uY2Vub25jZQ", "ct": BUNDLE_CT },
        "size_bytes": 4321
    })
}

/// Records every request and checks the bearer (except `/healthz`).
async fn fb_guard(State(fb): State<Arc<FakeBox>>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    let bytes = to_bytes(body, usize::MAX).await.unwrap_or_default();
    let auth = parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let path = parts.uri.path().to_owned();
    fb.lock().seen.push(Seen {
        method: parts.method.to_string(),
        path: path.clone(),
        query: parts.uri.query().map(str::to_owned),
        auth: auth.clone(),
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    });
    if path != "/healthz" {
        let expected = fb.lock().expected_token.clone();
        let ok = match (expected, auth) {
            (Some(t), Some(a)) => a == format!("Bearer {t}"),
            (None, _) => true,
            _ => false,
        };
        if !ok {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "unauthorized", "message": "bad management token" })),
            )
                .into_response();
        }
    }
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}

async fn fb_healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "fake-box" }))
}

async fn fb_switchboard() -> Json<Value> {
    Json(
        json!({ "classes": { "example.com": { "egress": false, "capture": false, "refine_and_sell": false } } }),
    )
}

async fn fb_put_switchboard(Path(class): Path<String>, Json(patch): Json<Value>) -> Response {
    if patch.get("refine_and_sell") == Some(&json!(true)) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "error": "refine_and_sell_pinned", "message": "Tier 0 does not sell (R1)" })),
        )
            .into_response();
    }
    Json(json!({ "class": class, "patch": patch, "changed": true, "audit_seq": 7 })).into_response()
}

async fn fb_summary(RawQuery(q): RawQuery) -> Json<Value> {
    Json(json!({ "query": q, "classes": 1 }))
}

async fn fb_identity() -> Json<Value> {
    Json(json!({ "pseudonym": PSEUDONYM, "mailbox_id": "mbx_must-not-be-relayed" }))
}

async fn fb_export() -> Json<Value> {
    Json(export_value())
}

async fn fb_purge(State(fb): State<Arc<FakeBox>>) -> Json<Value> {
    fb.lock().purges += 1;
    fb.journal
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push("box.purge".to_owned());
    Json(json!({
        "orecart_rows_deleted": 3,
        "outbox_messages_deleted": 0,
        "classes_switched_off": ["example.com"],
        "consent": null
    }))
}

/// Every other management route the box has (notices, activity, audit,
/// education, inbox …) answers with an echo of what it was asked.
async fn fb_echo(method: Method, uri: Uri) -> Json<Value> {
    Json(json!({ "echo": uri.path(), "method": method.as_str(), "query": uri.query() }))
}

fn fake_box_router(fb: Arc<FakeBox>) -> Router {
    Router::new()
        .route("/healthz", get(fb_healthz))
        .route("/v1/switchboard", get(fb_switchboard))
        .route("/v1/switchboard/{class}", put(fb_put_switchboard))
        .route("/v1/orecart/summary", get(fb_summary))
        .route("/v1/identity", get(fb_identity))
        .route("/v1/account/export", post(fb_export))
        .route("/v1/account/purge", post(fb_purge))
        .fallback(fb_echo)
        .layer(middleware::from_fn_with_state(fb.clone(), fb_guard))
        .with_state(fb)
}

/// Serve a fake box on an ephemeral port; returns it and its base URL.
async fn spawn_fake_box(journal: Journal) -> (Arc<FakeBox>, String) {
    let fb = Arc::new(FakeBox {
        inner: Mutex::default(),
        journal,
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    let app = fake_box_router(fb.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (fb, format!("http://{addr}"))
}

/// The mailbox's admin endpoint of BRIEF2 §1 as an in-process router:
/// `POST /v1/admin/setup-codes` under bearer `MD_ADMIN_TOKEN` → 201.
async fn spawn_fake_mailbox_admin() -> String {
    async fn allocate(headers: HeaderMap) -> Response {
        if !bearer_matches(&headers, ADMIN_TOKEN) {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "unauthorized", "message": "missing or invalid bearer token" })),
            )
                .into_response();
        }
        (
            StatusCode::CREATED,
            Json(json!({ "setup_code": "c2V0dXAtY29kZS1mcm9tLW1haWxib3g" })),
        )
            .into_response()
    }
    let app = Router::new().route("/v1/admin/setup-codes", post(allocate));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}")
}

/// A base URL nothing listens on (bind, read the port, drop the socket).
async fn dead_url() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    drop(listener);
    format!("http://{addr}")
}

struct Harness {
    state: AppState,
    rt: Arc<FakeRuntime>,
    admin: Arc<FakeMailboxAdmin>,
    journal: Journal,
}

fn harness() -> Harness {
    harness_with(test_config())
}

fn harness_with(cfg: Config) -> Harness {
    let journal: Journal = Arc::new(Mutex::new(Vec::new()));
    let rt = Arc::new(FakeRuntime::with_journal(journal.clone()));
    let admin = Arc::new(FakeMailboxAdmin::new());
    let state = in_memory_state(cfg, rt.clone(), admin.clone()).expect("state");
    Harness {
        state,
        rt,
        admin,
        journal,
    }
}

impl Harness {
    async fn call(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value, Bytes) {
        let mut req = axum::http::Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let req = match body {
            Some(v) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(v.to_string())),
            None => req.body(Body::empty()),
        }
        .expect("request");
        let resp = router(self.state.clone())
            .oneshot(req)
            .await
            .expect("router answers");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, bytes)
    }

    async fn provision(&self, customer_ref: &str) -> (StatusCode, Value) {
        let (s, v, _) = self
            .call(
                Method::POST,
                "/v1/customers",
                Some(TOKEN),
                Some(json!({ "customer_ref": customer_ref })),
            )
            .await;
        (s, v)
    }

    /// Spawn a fake box, point the next container at it, provision, and
    /// tell the box which management token to expect.
    async fn provision_with_box(&self, customer_ref: &str) -> (Arc<FakeBox>, Value) {
        let (fb, url) = spawn_fake_box(self.journal.clone()).await;
        self.rt.push_mgmt_base_url(&url);
        let (status, v) = self.provision(customer_ref).await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        let id = v["customer_id"].as_str().expect("id").to_owned();
        let row = self.state.store.customer(&id).expect("store").expect("row");
        fb.expect_token(&row.mgmt_token);
        (fb, v)
    }

    fn mgmt_token(&self, id: &str) -> String {
        self.state
            .store
            .customer(id)
            .expect("store")
            .expect("row")
            .mgmt_token
    }
}

fn id_of(v: &Value) -> String {
    v["customer_id"].as_str().expect("customer_id").to_owned()
}

// ---------------------------------------------------------------------------
// routes: auth and health
// ---------------------------------------------------------------------------

#[tokio::test]
async fn healthz_is_open_and_names_the_service() {
    let h = harness();
    let (status, v, _) = h.call(Method::GET, "/healthz", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["status"], "ok");
    assert_eq!(v["service"], "md-hosting");
    assert_eq!(v["version"], crate::VERSION);
}

#[tokio::test]
async fn every_v1_route_is_401_without_or_with_a_wrong_token() {
    let h = harness();
    let routes = [
        (Method::POST, "/v1/customers"),
        (Method::GET, "/v1/customers/some-id"),
        (Method::GET, "/v1/customers/some-id?reveal=true"),
        (Method::GET, "/v1/customers/some-id/mgmt/v1/switchboard"),
        (
            Method::PUT,
            "/v1/customers/some-id/mgmt/v1/switchboard/example.com",
        ),
        (Method::POST, "/v1/customers/some-id/export"),
        (Method::POST, "/v1/customers/some-id/purge"),
    ];
    for (m, p) in routes {
        for token in [None, Some("wrong-token"), Some("")] {
            let (status, v, _) = h.call(m.clone(), p, token, Some(json!({}))).await;
            assert_eq!(
                status,
                StatusCode::UNAUTHORIZED,
                "{m} {p} token={token:?}: {v}"
            );
            assert_eq!(v["error"], "unauthorized");
        }
    }
    // An empty configured token closes the API even to an empty bearer.
    let closed = harness_with(Config {
        hosting_token: String::new(),
        ..test_config()
    });
    let (status, _, _) = closed
        .call(
            Method::POST,
            "/v1/customers",
            Some(""),
            Some(json!({ "customer_ref": "u1" })),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(closed.rt.live_containers(), 0);
}

// ---------------------------------------------------------------------------
// provisioning (R116, A-14, A-4, R85)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn provision_creates_one_container_with_the_expected_spec() {
    let h = harness();
    let (status, v) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    let id = id_of(&v);
    assert_eq!(
        v["status"], "provisioning",
        "first poll of the fake runtime is `creating`"
    );
    assert_eq!(v["proxy"]["host"], "proxy.test");
    assert_eq!(v["proxy"]["port"], 20000);
    let username = v["proxy"]["username"].as_str().expect("username");
    assert!(
        username.starts_with("md-") && username.len() == 11,
        "{username}"
    );
    assert!(
        username[3..].chars().all(|c| c.is_ascii_hexdigit()),
        "{username}"
    );
    let password = v["proxy"]["password"]
        .as_str()
        .expect("password shown once to the owner");
    assert_eq!(URL_SAFE_NO_PAD.decode(password).expect("b64url").len(), 24);
    assert!(v["created_at"].as_str().expect("created_at").ends_with('Z'));
    assert!(v["purged_at"].is_null());

    let specs = h.rt.specs();
    assert_eq!(specs.len(), 1);
    let spec = &specs[0];
    assert_eq!(spec.name, format!("md-customer-{id}"));
    assert_eq!(spec.image, "minedefender/md-localdefender:test");
    assert_eq!(spec.network, "test_default");
    assert_eq!(spec.volume_name, format!("md-customer-{id}-data"));
    assert_eq!(spec.volume_mount, "/data");
    assert_eq!(spec.published, vec![(20000, CONTAINER_PROXY_PORT)]);

    let codes = h.admin.issued();
    assert_eq!(codes, vec!["setup-code-1".to_owned()]);
    assert_eq!(spec.env_value("MD_SETUP_CODE"), Some("setup-code-1"));
    assert_eq!(
        spec.env_value("MD_MAILBOX_URL"),
        Some("http://mailbox.test:8100")
    );
    assert_eq!(
        spec.env_value("MD_INFERENCE_URL"),
        Some("http://inference.test:8102")
    );
    let mgmt_token = h.mgmt_token(&id);
    assert_eq!(
        URL_SAFE_NO_PAD.decode(&mgmt_token).expect("b64url").len(),
        32
    );
    assert_eq!(spec.env_value("MD_MGMT_TOKEN"), Some(mgmt_token.as_str()));
    assert_eq!(
        spec.env_value("MD_PROXY_AUTH"),
        Some(format!("{username}:{password}").as_str())
    );
    assert_eq!(spec.env_value("MD_EGRESS_DEFAULT"), Some("deny"));
    assert_eq!(
        spec.env_value("MD_CATALOGUE_PATH"),
        Some("/app/assets/catalogue.json")
    );
    assert_eq!(
        spec.env_value("MD_LESSONS_PATH"),
        Some("/app/assets/lessons.json")
    );
    assert_eq!(
        spec.env_value("MD_MGMT_ALLOWED_CIDRS"),
        Some("10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8")
    );
    assert_eq!(spec.env_value("MD_DATA_DIR"), Some("/data"));
    assert_eq!(
        spec.env_value("MD_TEST_EXTRA"),
        Some("1"),
        "MD_CONTAINER_ENV_EXTRA appended"
    );

    // Hard rule 4: a spec's Debug shows env keys, never values.
    let dbg = format!("{spec:?}");
    assert!(dbg.contains("MD_MGMT_TOKEN") && dbg.contains("MD_SETUP_CODE"));
    assert!(!dbg.contains(&mgmt_token) && !dbg.contains(password) && !dbg.contains("setup-code-1"));

    // The management token is in no response body.
    let (_, _, bytes) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}?reveal=true"),
            Some(TOKEN),
            None,
        )
        .await;
    assert!(!String::from_utf8_lossy(&bytes).contains(&mgmt_token));

    // The store: the mapping and nothing a container knows about itself.
    let row = h.state.store.customer(&id).expect("store").expect("row");
    let dbg = format!("{row:?}");
    assert!(
        !dbg.contains(&mgmt_token) && !dbg.contains(password),
        "a row's Debug redacts its secrets"
    );
    assert_eq!(row.customer_ref, "user-1");
    assert_eq!(row.proxy_port, 20000);
    assert!(row.setup_code_used);
    assert_eq!(row.handle.as_ref().map(|hd| hd.id.as_str()), Some("fake-1"));
    assert_eq!(
        row.handle.as_ref().map(|hd| hd.mgmt_base_url.as_str()),
        Some(format!("http://md-customer-{id}:8080").as_str())
    );
    assert_eq!(
        h.journal.lock().expect("journal").as_slice(),
        [format!("runtime.create_and_start:md-customer-{id}")]
    );
}

#[tokio::test]
async fn provision_is_idempotent_on_customer_ref() {
    let h = harness();
    let (s1, v1) = h.provision("user-1").await;
    assert_eq!(s1, StatusCode::CREATED);
    let (s2, v2) = h.provision("user-1").await;
    assert_eq!(s2, StatusCode::OK, "{v2}");
    assert_eq!(v1["customer_id"], v2["customer_id"]);
    assert_eq!(
        v1["proxy"], v2["proxy"],
        "same record, password included (it is the owner's)"
    );
    assert_eq!(v1["created_at"], v2["created_at"]);
    assert_eq!(h.rt.specs().len(), 1, "no second container");
    assert_eq!(h.rt.live_containers(), 1);
    assert_eq!(h.admin.issued().len(), 1, "no second setup code");
    assert_eq!(h.state.store.customers().expect("rows").len(), 1);
    // Whitespace around the reference does not make a new customer.
    let (s3, v3) = h.provision("  user-1 ").await;
    assert_eq!(s3, StatusCode::OK);
    assert_eq!(v3["customer_id"], v1["customer_id"]);
}

#[tokio::test]
async fn two_customers_get_two_ports_two_volumes_two_containers() {
    let h = harness();
    let (_, a) = h.provision("user-a").await;
    let (_, b) = h.provision("user-b").await;
    assert_ne!(a["customer_id"], b["customer_id"]);
    assert_eq!(a["proxy"]["port"], 20000);
    assert_eq!(b["proxy"]["port"], 20001);
    assert_ne!(a["proxy"]["username"], b["proxy"]["username"]);
    assert_ne!(a["proxy"]["password"], b["proxy"]["password"]);
    let specs = h.rt.specs();
    assert_eq!(specs.len(), 2);
    assert_ne!(specs[0].volume_name, specs[1].volume_name);
    assert_ne!(specs[0].name, specs[1].name);
    assert_ne!(
        specs[0].env_value("MD_SETUP_CODE"),
        specs[1].env_value("MD_SETUP_CODE")
    );
    assert_ne!(
        specs[0].env_value("MD_MGMT_TOKEN"),
        specs[1].env_value("MD_MGMT_TOKEN")
    );
    assert_eq!(
        h.state.store.used_ports().expect("ports"),
        vec![20000, 20001]
    );
}

#[tokio::test]
async fn provision_rejects_a_missing_or_empty_customer_ref() {
    let h = harness();
    for body in [
        json!({}),
        json!({ "customer_ref": "" }),
        json!({ "customer_ref": "   " }),
        json!([1]),
    ] {
        let (status, v, _) = h
            .call(Method::POST, "/v1/customers", Some(TOKEN), Some(body))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
        assert_eq!(v["error"], "bad_request");
    }
    assert_eq!(h.rt.specs().len(), 0);
    assert!(h.admin.issued().is_empty());
}

#[tokio::test]
async fn mailbox_admin_failure_is_502_and_creates_nothing() {
    let h = harness();
    h.admin.fail_next_with(AdminError::Status(503));
    let (status, v) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{v}");
    assert_eq!(v["error"], "mailbox_unavailable");
    assert_eq!(h.rt.specs().len(), 0);
    assert!(h.state.store.customers().expect("rows").is_empty());
    // The next attempt succeeds.
    let (status, _) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn runtime_failure_is_502_and_leaves_nothing_behind() {
    // Before the site work a failed creation left the row in `error`, holding
    // its port and `customer_ref` for good; now the call undoes itself.
    let h = harness();
    h.rt.fail_next_create("daemon said no");
    let (status, v) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{v}");
    assert_eq!(v["error"], "runtime");
    assert!(
        !v["message"]
            .as_str()
            .expect("msg")
            .contains("daemon said no"),
        "no runtime text in a body"
    );
    assert!(h.state.store.customers().expect("rows").is_empty());
    assert!(h.state.store.used_ports().expect("ports").is_empty());
    // The next attempt for the same reference is a fresh creation on the same port.
    let (status, v) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    assert_eq!(v["proxy"]["port"], 20000);
}

#[tokio::test]
async fn port_range_exhaustion_is_503_and_a_purge_frees_the_port() {
    let h = harness_with(Config {
        proxy_port_range: (20000, 20001),
        ..test_config()
    });
    let (fb1, a) = h.provision_with_box("user-a").await;
    let (_, b) = h.provision("user-b").await;
    assert_eq!(a["proxy"]["port"], 20000);
    assert_eq!(b["proxy"]["port"], 20001);
    let (status, v) = h.provision("user-c").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["error"], "no_ports");
    assert_eq!(h.rt.specs().len(), 2);
    assert_eq!(
        h.state.store.customers().expect("rows").len(),
        2,
        "no row for the refused customer"
    );
    // Purge A → its port is the lowest free one again.
    let (status, _, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{}/purge", id_of(&a)),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fb1.purges(), 1);
    let (status, c) = h.provision("user-c").await;
    assert_eq!(status, StatusCode::CREATED, "{c}");
    assert_eq!(c["proxy"]["port"], 20000);
    assert_eq!(
        h.state.store.used_ports().expect("ports"),
        vec![20000, 20001]
    );
}

// ---------------------------------------------------------------------------
// status and reveal
// ---------------------------------------------------------------------------

#[tokio::test]
async fn status_reflects_the_fake_runtime() {
    let h = harness();
    let (_, v) = h.provision("user-1").await;
    let id = id_of(&v);
    assert_eq!(v["status"], "provisioning");
    let path = format!("/v1/customers/{id}");
    let (status, v, _) = h.call(Method::GET, &path, Some(TOKEN), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["status"], "running");
    assert_eq!(v["runtime"], "running");
    let (_, v, _) = h.call(Method::GET, &path, Some(TOKEN), None).await;
    assert_eq!(v["status"], "healthy");
    assert_eq!(v["runtime"], "healthy");
    let (_, v, _) = h.call(Method::GET, &path, Some(TOKEN), None).await;
    assert_eq!(v["status"], "healthy", "stays healthy");
    assert_eq!(
        h.state
            .store
            .customer(&id)
            .expect("store")
            .expect("row")
            .status,
        crate::CustomerStatus::Healthy,
        "the refreshed status is persisted"
    );
    let (status, v, _) = h
        .call(Method::GET, "/v1/customers/no-such-id", Some(TOKEN), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(v["error"], "not_found");
    assert!(
        !v["message"].as_str().expect("msg").contains("no-such-id"),
        "no identifier in an error body"
    );
}

#[tokio::test]
async fn password_is_only_revealed_with_reveal_true() {
    let h = harness();
    let (_, v) = h.provision("user-1").await;
    let id = id_of(&v);
    let password = v["proxy"]["password"]
        .as_str()
        .expect("password")
        .to_owned();
    for q in ["", "?reveal=false", "?reveal=no", "?reveal="] {
        let (status, v, bytes) = h
            .call(
                Method::GET,
                &format!("/v1/customers/{id}{q}"),
                Some(TOKEN),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert!(v["proxy"].get("password").is_none(), "{q}: {v}");
        assert!(!String::from_utf8_lossy(&bytes).contains(&password), "{q}");
        assert_eq!(v["proxy"]["host"], "proxy.test");
        assert_eq!(v["proxy"]["port"], 20000);
        assert!(v["proxy"]["username"].is_string());
    }
    for q in ["?reveal=true", "?reveal=TRUE", "?reveal=1"] {
        let (_, v, _) = h
            .call(
                Method::GET,
                &format!("/v1/customers/{id}{q}"),
                Some(TOKEN),
                None,
            )
            .await;
        assert_eq!(v["proxy"]["password"], password, "{q}");
    }
}

// ---------------------------------------------------------------------------
// management passthrough (R85 via the compose network; hard rule 4; R24)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn mgmt_passthrough_adds_the_token_and_relays_put_body_and_status() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let token = h.mgmt_token(&id);

    // PUT with a JSON body → 200 and the box's body, unchanged.
    let (status, body, bytes) = h
        .call(
            Method::PUT,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard/example.com"),
            Some(TOKEN),
            Some(json!({ "egress": true })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["class"], "example.com");
    assert_eq!(body["patch"], json!({ "egress": true }));
    assert_eq!(body["changed"], true);
    assert!(
        !String::from_utf8_lossy(&bytes).contains(&token),
        "token never in a response"
    );
    let seen = fb.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "PUT");
    assert_eq!(seen[0].path, "/v1/switchboard/example.com");
    assert_eq!(
        seen[0].auth.as_deref(),
        Some(format!("Bearer {token}").as_str())
    );
    assert_eq!(seen[0].body, json!({ "egress": true }));

    // The box's own refusal passes through (422, R1).
    let (status, body, _) = h
        .call(
            Method::PUT,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard/example.com"),
            Some(TOKEN),
            Some(json!({ "refine_and_sell": true })),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "refine_and_sell_pinned");

    // GET with a query string → relayed with the query.
    let (status, body, _) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}/mgmt/v1/orecart/summary?rows=true"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["query"], "rows=true");
    let last = fb.seen().pop().expect("seen");
    assert_eq!(last.method, "GET");
    assert_eq!(last.path, "/v1/orecart/summary");
    assert_eq!(last.query.as_deref(), Some("rows=true"));

    // GET without a body → the switchboard.
    let (status, body, _) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["classes"]["example.com"].is_object());

    // The box's healthz, too.
    let (status, body, _) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}/mgmt/healthz"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["service"], "fake-box");
}

const UUID: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// QA F1 (R24, hard rule 4): every spelling of a denied path — dot segments,
/// encoded slashes, encoded dots, double encoding — and everything else off
/// the allowlist is refused with 403 `not_relayed` before any URL is built;
/// the box sees nothing.
#[tokio::test]
async fn mgmt_passthrough_refuses_everything_off_the_allowlist_including_dot_segments() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let long_class = "a".repeat(254);
    let probes: Vec<(Method, String)> = [
        // QA's probes, verbatim.
        (Method::GET, "v1/x/../identity".to_owned()),
        (Method::GET, "v1/./identity".to_owned()),
        (Method::GET, "v1/x/..%2Fidentity".to_owned()),
        (Method::GET, "v1/%2e%2e/identity".to_owned()),
        (Method::GET, "v1/identity".to_owned()),
        (Method::GET, "v1/inbox".to_owned()),
        (Method::GET, "v1/account/export".to_owned()),
        (Method::GET, "v1/account/import".to_owned()),
        (Method::GET, "v1/account/purge".to_owned()),
        // More spellings of the same.
        (Method::POST, "v1/account/export".to_owned()),
        (Method::POST, "v1/account/purge".to_owned()),
        (Method::POST, "v1/account/import".to_owned()),
        (Method::GET, "v1/x/../inbox".to_owned()),
        (Method::GET, "v1/x/../account/export".to_owned()),
        (Method::GET, "v1/%69dentity".to_owned()),
        (Method::GET, "v1/x/..%2fidentity".to_owned()),
        (Method::GET, "v1/%2E%2E/identity".to_owned()),
        (Method::GET, "v1/switchboard/../identity".to_owned()),
        (Method::GET, "v1/switchboard%2F..%2Fidentity".to_owned()),
        (Method::GET, "v1/%252e%252e/identity".to_owned()),
        (Method::GET, "/v1/identity".to_owned()),
        // Structure: empty, dot and odd segments; characters the box's
        // URL parser would reinterpret.
        (Method::GET, "v1//switchboard".to_owned()),
        (Method::GET, "v1/switchboard/".to_owned()),
        (Method::GET, "v1/switchboard/.".to_owned()),
        (Method::GET, "v1/switchboard%25".to_owned()),
        (Method::GET, "v1/switchboard%3Fx=1".to_owned()),
        (Method::GET, "v1/switchboard%23x".to_owned()),
        (Method::GET, "v1/switchboard%5Cx".to_owned()),
        (Method::GET, "v1/switchboard%00".to_owned()),
        (Method::GET, "v1/sw%C3%ADtchboard".to_owned()),
        // Right path, wrong method or shape.
        (Method::POST, "v1/switchboard".to_owned()),
        (Method::DELETE, "v1/switchboard".to_owned()),
        (Method::GET, "v1/switchboard/example.com".to_owned()),
        (Method::DELETE, "v1/switchboard/example.com".to_owned()),
        (Method::GET, "v1/education/ask".to_owned()),
        (Method::PUT, "v1/notices".to_owned()),
        (Method::POST, "v1/healthz".to_owned()),
        (Method::GET, "healthz/x".to_owned()),
        (Method::GET, "v1".to_owned()),
        (Method::GET, "v1/orecart".to_owned()),
        (Method::GET, "v1/audit".to_owned()),
        (Method::GET, "v1/audit/head/x".to_owned()),
        (Method::GET, "v1/education".to_owned()),
        // Parameters that do not match their shape.
        (Method::PUT, "v1/switchboard/Example.com".to_owned()),
        (Method::PUT, "v1/switchboard/a..b".to_owned()),
        (Method::PUT, "v1/switchboard/exa%2Fmple.com".to_owned()),
        (
            Method::PUT,
            "v1/switchboard/exa mple.com".replace(' ', "%20"),
        ),
        (Method::PUT, format!("v1/switchboard/{long_class}")),
        (Method::POST, format!("v1/notices/{UUID}/delete")),
        (
            Method::POST,
            "v1/notices/not-a-uuid/enable_egress".to_owned(),
        ),
        (
            Method::POST,
            format!("v1/notices/{UUID}/enable_egress/extra"),
        ),
        (Method::POST, format!("v1/notices/{UUID}")),
        (Method::POST, "v1/activity/abc/undo".to_owned()),
        (Method::POST, "v1/activity/12/redo".to_owned()),
        (Method::POST, "v1/activity/-1/undo".to_owned()),
        (Method::POST, format!("v1/activity/{}/undo", "9".repeat(21))),
    ]
    .into_iter()
    .collect();
    for (m, p) in &probes {
        let (status, body, bytes) = h
            .call(
                m.clone(),
                &format!("/v1/customers/{id}/mgmt/{p}"),
                Some(TOKEN),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{m} {p}: {body}");
        assert_eq!(body["error"], "not_relayed", "{m} {p}");
        assert!(
            !String::from_utf8_lossy(&bytes).contains(PSEUDONYM),
            "{m} {p}"
        );
    }
    // Query strings: only on allowlisted GETs, never with `..`, bounded.
    let long_query = format!("a={}", "x".repeat(600));
    let bad_queries: Vec<(Method, String)> = vec![
        (Method::PUT, "v1/switchboard/example.com?x=1".to_owned()),
        (Method::POST, "v1/education/ask?x=1".to_owned()),
        (Method::POST, "v1/activity/1/undo?x=1".to_owned()),
        (Method::GET, "v1/activity?limit=../x".to_owned()),
        (Method::GET, "v1/activity?a=1&b=/x".to_owned()),
        (Method::GET, "v1/activity?a=%2e%2e".to_owned()),
        (Method::GET, "v1/activity?a=%2F".to_owned()),
        (Method::GET, "v1/activity?a=%25".to_owned()),
        (Method::GET, "v1/activity?a=b;c".to_owned()),
        (Method::GET, "v1/activity?a=b/c".to_owned()),
        (Method::GET, format!("v1/activity?{long_query}")),
    ];
    for (m, p) in &bad_queries {
        let (status, body, _) = h
            .call(
                m.clone(),
                &format!("/v1/customers/{id}/mgmt/{p}"),
                Some(TOKEN),
                Some(json!({ "egress": true })),
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{m} {p}: {body}");
        assert_eq!(body["error"], "not_relayed", "{m} {p}");
    }
    assert!(
        fb.seen().is_empty(),
        "the box never saw any of those requests: {:?}",
        fb.seen()
    );
}

/// One positive per allowlisted route: relayed to the exact normalised path
/// with the stored token; query strings on GETs; bodies on PUT/POST.
#[tokio::test]
async fn mgmt_passthrough_relays_every_allowlisted_route() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let token = h.mgmt_token(&id);
    let patch = json!({ "egress": true });
    let ask = json!({ "question": "what does a tracker see?" });
    // (method, path as the portal sends it, body, box path, box query)
    type Route<'a> = (Method, String, Option<Value>, &'a str, Option<&'a str>);
    let routes: Vec<Route<'_>> = vec![
        (Method::GET, "healthz".into(), None, "/healthz", None),
        (
            Method::GET,
            "v1/switchboard".into(),
            None,
            "/v1/switchboard",
            None,
        ),
        (
            Method::PUT,
            "v1/switchboard/example.com".into(),
            Some(patch.clone()),
            "/v1/switchboard/example.com",
            None,
        ),
        (
            Method::PUT,
            "v1/switchboard/cdn-1.tracker_example.net:443".into(),
            Some(json!({ "capture": true })),
            "/v1/switchboard/cdn-1.tracker_example.net:443",
            None,
        ),
        (Method::GET, "v1/notices".into(), None, "/v1/notices", None),
        (
            Method::POST,
            format!("v1/notices/{UUID}/enable_egress"),
            None,
            "/v1/notices/7c9e6679-7425-40de-944b-e07fc1f90ae7/enable_egress",
            None,
        ),
        (
            Method::POST,
            format!("v1/notices/{UUID}/enable_capture"),
            None,
            "/v1/notices/7c9e6679-7425-40de-944b-e07fc1f90ae7/enable_capture",
            None,
        ),
        (
            Method::GET,
            "v1/activity".into(),
            None,
            "/v1/activity",
            None,
        ),
        (
            Method::GET,
            "v1/activity?limit=20".into(),
            None,
            "/v1/activity",
            Some("limit=20"),
        ),
        (
            Method::POST,
            "v1/activity/12/undo".into(),
            None,
            "/v1/activity/12/undo",
            None,
        ),
        (
            Method::GET,
            "v1/audit/head".into(),
            None,
            "/v1/audit/head",
            None,
        ),
        (
            Method::GET,
            "v1/audit/verify".into(),
            None,
            "/v1/audit/verify",
            None,
        ),
        (
            Method::GET,
            "v1/audit/events?limit=50&since=2026-11-12T00:00:00.000Z".into(),
            None,
            "/v1/audit/events",
            Some("limit=50&since=2026-11-12T00:00:00.000Z"),
        ),
        (
            Method::GET,
            "v1/orecart/summary".into(),
            None,
            "/v1/orecart/summary",
            None,
        ),
        (
            Method::GET,
            "v1/orecart/summary?rows=true".into(),
            None,
            "/v1/orecart/summary",
            Some("rows=true"),
        ),
        (
            Method::GET,
            "v1/education/tracker-view".into(),
            None,
            "/v1/education/tracker-view",
            None,
        ),
        (
            Method::GET,
            "v1/education/lessons".into(),
            None,
            "/v1/education/lessons",
            None,
        ),
        (
            Method::POST,
            "v1/education/ask".into(),
            Some(ask.clone()),
            "/v1/education/ask",
            None,
        ),
        // A leading slash from the caller is tolerated; a once-encoded safe
        // character is decoded and rebuilt.
        (
            Method::GET,
            "/v1/switchboard".into(),
            None,
            "/v1/switchboard",
            None,
        ),
        (
            Method::PUT,
            "v1/switchboard/exa%6Dple.com".into(),
            Some(patch.clone()),
            "/v1/switchboard/example.com",
            None,
        ),
    ];
    for (m, p, body, box_path, box_query) in &routes {
        let (status, answer, bytes) = h
            .call(
                m.clone(),
                &format!("/v1/customers/{id}/mgmt/{p}"),
                Some(TOKEN),
                body.clone(),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{m} {p}: {answer}");
        assert!(!String::from_utf8_lossy(&bytes).contains(&token), "{m} {p}");
        let seen = fb.seen().pop().expect("the box saw the call");
        assert_eq!(seen.method, m.as_str(), "{p}");
        assert_eq!(seen.path, *box_path, "{p}");
        assert_eq!(seen.query.as_deref(), *box_query, "{p}");
        assert_eq!(
            seen.auth.as_deref(),
            Some(format!("Bearer {token}").as_str()),
            "{p}"
        );
        assert_eq!(&seen.body, body.as_ref().unwrap_or(&Value::Null), "{p}");
        if *box_path != "/healthz"
            && !box_path.starts_with("/v1/switchboard")
            && *box_path != "/v1/orecart/summary"
        {
            assert_eq!(answer["echo"], *box_path, "{p}");
        }
    }
    assert_eq!(fb.seen().len(), routes.len());
}

/// The relay validator as a pure function (QA F1), plus the undecoded
/// request-target split it relies on.
#[test]
fn validate_relay_normalises_once_and_rebuilds_the_target() {
    let t = validate_relay(&Method::PUT, "/v1/switchboard/exa%6Dple.com", None).expect("ok");
    assert_eq!(
        t,
        RelayTarget {
            method: Method::PUT,
            segments: vec!["v1".into(), "switchboard".into(), "example.com".into()],
            query: None,
        }
    );
    assert_eq!(t.path_and_query(), "v1/switchboard/example.com");
    let t = validate_relay(&Method::GET, "v1/activity", Some("limit=20")).expect("ok");
    assert_eq!(t.path_and_query(), "v1/activity?limit=20");
    assert_eq!(t.path(), "v1/activity");
    let t = validate_relay(&Method::GET, "v1/activity", Some("")).expect("ok");
    assert_eq!(t.query, None);
    let t = validate_relay(
        &Method::GET,
        "v1/audit/events",
        Some("since=2026-11-12T00%3A00%3A00Z&limit=5"),
    )
    .expect("an encoded ':' is fine");
    assert_eq!(
        t.path_and_query(),
        "v1/audit/events?since=2026-11-12T00%3A00%3A00Z&limit=5",
        "raw query forwarded"
    );
    for (m, p, q) in [
        (Method::GET, "v1/x/../identity", None),
        (Method::GET, "v1/./identity", None),
        (Method::GET, "v1/x/..%2Fidentity", None),
        (Method::GET, "v1/%2e%2e/identity", None),
        (Method::GET, "v1/identity", None),
        (Method::GET, "v1/inbox", None),
        (Method::GET, "v1/account/export", None),
        (Method::GET, "v1/switchboard%25", None),
        (Method::GET, "v1/switchboard%3F", None),
        (Method::GET, "v1/switchboard%23", None),
        (Method::GET, "v1/switchboard%5C", None),
        (Method::GET, "v1//switchboard", None),
        (Method::GET, "", None),
        (Method::GET, "/", None),
        (Method::PUT, "v1/switchboard/example.com", Some("x=1")),
        (Method::GET, "v1/activity", Some("a=..")),
        (Method::GET, "v1/activity", Some("a=/")),
        (Method::GET, "v1/activity", Some("a b")),
        (Method::GET, "v1/activity", Some("a=%2e%2e")),
        (Method::GET, "v1/activity", Some("a=%2F")),
        (Method::GET, "v1/activity", Some("a=%25")),
        (Method::GET, "v1/activity", Some("a=%zz")),
        (Method::GET, "v1/activity", Some("a=%")),
        (Method::GET, "v1/activity", Some("a=#")),
        (Method::GET, "v1/activity", Some("a=<b>")),
    ] {
        assert!(
            matches!(validate_relay(&m, p, q), Err(ServiceError::NotRelayed)),
            "{m} {p:?} {q:?}"
        );
    }
    let too_long = "a".repeat(1025);
    assert!(matches!(
        validate_relay(&Method::GET, &too_long, None),
        Err(ServiceError::NotRelayed)
    ));

    assert_eq!(percent_decode_once("%2e%2e").as_deref(), Some(".."));
    assert_eq!(percent_decode_once("%25").as_deref(), Some("%"));
    assert_eq!(percent_decode_once("a%2Fb").as_deref(), Some("a/b"));
    assert_eq!(percent_decode_once("plain").as_deref(), Some("plain"));
    assert_eq!(percent_decode_once("%zz"), None);
    assert_eq!(percent_decode_once("%2"), None);
    assert_eq!(percent_decode_once("%"), None);
    assert_eq!(percent_decode_once("%C3%28"), None, "not UTF-8");

    assert!(is_class("example.com") && is_class("cdn-1.tracker_example.net:443") && is_class("a"));
    assert!(
        !is_class("")
            && !is_class("Example.com")
            && !is_class("a..b")
            && !is_class("a/b")
            && !is_class(&"a".repeat(254))
    );
    assert!(is_class(&"a".repeat(253)));
    assert!(is_uuid(UUID) && is_uuid("7C9E6679-7425-40DE-944B-E07FC1F90AE7"));
    assert!(
        !is_uuid("7c9e66797425-40de-944b-e07fc1f90ae7x") && !is_uuid("not-a-uuid") && !is_uuid("")
    );
    assert!(is_digits("0") && is_digits("12") && is_digits(&"9".repeat(20)));
    assert!(!is_digits("") && !is_digits("-1") && !is_digits("1a") && !is_digits(&"9".repeat(21)));

    let uri: Uri = "/v1/customers/abc/mgmt/v1/x/..%2Fidentity?q=1"
        .parse()
        .expect("uri");
    assert_eq!(
        raw_mgmt_target(&uri),
        Some(("abc", "v1/x/..%2Fidentity")),
        "undecoded"
    );
    let uri: Uri = "/v1/customers/abc/mgmt".parse().expect("uri");
    assert_eq!(raw_mgmt_target(&uri), Some(("abc", "")));
    let uri: Uri = "/v1/customers/abc".parse().expect("uri");
    assert_eq!(raw_mgmt_target(&uri), None);
    let uri: Uri = "/healthz".parse().expect("uri");
    assert_eq!(raw_mgmt_target(&uri), None);
}

/// QA F4: bodies over 64 KiB are refused with 413 before any handler runs.
#[tokio::test]
async fn bodies_over_64_kib_are_refused_with_413() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let big = json!({ "egress": true, "pad": "x".repeat(MAX_BODY_BYTES) });
    let (status, _, _) = h
        .call(
            Method::PUT,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard/example.com"),
            Some(TOKEN),
            Some(big.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(fb.seen().is_empty(), "nothing reached the box");
    let (status, _, _) = h
        .call(
            Method::POST,
            "/v1/customers",
            Some(TOKEN),
            Some(json!({ "customer_ref": "user-2", "pad": "x".repeat(MAX_BODY_BYTES) })),
        )
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        h.state.store.customers().expect("rows").len(),
        1,
        "no second customer"
    );
    // Just under the limit passes through to the handler.
    let (status, v2, _) = h
        .call(
            Method::POST,
            "/v1/customers",
            Some(TOKEN),
            Some(json!({ "customer_ref": "user-2", "pad": "x".repeat(60_000) })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v2}");
    assert_eq!(h.state.store.customers().expect("rows").len(), 2);
}

#[tokio::test]
async fn mgmt_passthrough_box_down_is_502_without_identifiers() {
    let h = harness();
    let dead = dead_url().await;
    h.rt.push_mgmt_base_url(&dead);
    let (_, v) = h.provision("user-1").await;
    let id = id_of(&v);
    let token = h.mgmt_token(&id);
    let (status, body, bytes) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"], "box_unavailable");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        !text.contains(&id) && !text.contains(&token) && !text.contains(&dead),
        "{text}"
    );
    // Export against a dead box is the same answer.
    let (status, body, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/export"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"], "box_unavailable");
}

// ---------------------------------------------------------------------------
// export passthrough (R116, A-15: hosting never holds the key or the bundle)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn export_passthrough_returns_the_box_json_unchanged_and_stores_nothing() {
    let dir = TestDir::new("export");
    let cfg = Config {
        data_dir: dir.0.clone(),
        ..test_config()
    };
    let journal: Journal = Arc::new(Mutex::new(Vec::new()));
    let rt = Arc::new(FakeRuntime::with_journal(journal.clone()));
    let admin = Arc::new(FakeMailboxAdmin::new());
    let state = build_state(cfg, rt.clone(), admin.clone())
        .await
        .expect("state on disk");
    assert!(dir.0.join("hosting.db").exists());
    let h = Harness {
        state,
        rt,
        admin,
        journal,
    };
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let (status, body, bytes) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/export"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, export_value());
    assert_eq!(
        bytes.as_ref(),
        serde_json::to_vec(&export_value())
            .expect("json")
            .as_slice(),
        "bytes relayed unchanged"
    );
    let seen = fb.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        (seen[0].method.as_str(), seen[0].path.as_str()),
        ("POST", "/v1/account/export")
    );
    assert_eq!(
        seen[0].auth.as_deref(),
        Some(format!("Bearer {}", h.mgmt_token(&id)).as_str())
    );

    // hosting.db (and its WAL) hold neither the key nor the ciphertext.
    let mut on_disk = Vec::new();
    for name in ["hosting.db", "hosting.db-wal", "hosting.db-shm"] {
        on_disk.extend(std::fs::read(dir.0.join(name)).unwrap_or_default());
    }
    let text = String::from_utf8_lossy(&on_disk);
    assert!(text.contains("user-1"), "the mapping is on disk");
    assert!(!text.contains(MIGRATION_KEY), "migration key on disk");
    assert!(!text.contains(BUNDLE_CT), "bundle ciphertext on disk");
    for row in h.state.store.customers().expect("rows") {
        let dump = format!("{row:?}");
        assert!(!dump.contains(MIGRATION_KEY) && !dump.contains(BUNDLE_CT));
    }
}

// ---------------------------------------------------------------------------
// purge (R5: audited hosting.purge on the box first, then container + volume)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn purge_calls_the_box_before_stop_and_remove_then_purged_and_port_freed() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let name = format!("md-customer-{id}");
    let password = v["proxy"]["password"]
        .as_str()
        .expect("password")
        .to_owned();

    let (status, body, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "purged");
    let purged_at = body["purged_at"].as_str().expect("purged_at").to_owned();
    assert!(purged_at.ends_with('Z'));

    assert_eq!(
        h.rt.journal_entries(),
        vec![
            format!("runtime.create_and_start:{name}"),
            "box.purge".to_owned(),
            format!("runtime.stop_and_remove:{name}"),
        ],
        "box purge strictly before container removal"
    );
    assert_eq!(fb.purges(), 1);
    let seen = fb.seen();
    assert_eq!(
        (seen[0].method.as_str(), seen[0].path.as_str()),
        ("POST", "/v1/account/purge")
    );
    assert!(h.rt.is_removed(&name));
    assert!(h.rt.volume_removed(&name));
    assert_eq!(h.rt.live_containers(), 0);

    let row = h.state.store.customer(&id).expect("store").expect("row");
    assert_eq!(row.status, crate::CustomerStatus::Purged);
    assert_eq!(row.purged_at.as_deref(), Some(purged_at.as_str()));
    assert!(
        row.proxy_password.is_empty() && row.mgmt_token.is_empty(),
        "secrets blanked"
    );
    assert!(
        h.state.store.used_ports().expect("ports").is_empty(),
        "port freed"
    );

    let (status, v, bytes) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}?reveal=true"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["status"], "purged");
    assert_eq!(v["purged_at"], purged_at);
    assert!(v["proxy"].get("password").is_none());
    assert!(!String::from_utf8_lossy(&bytes).contains(&password));

    // The freed port goes to the next customer.
    let (_, w) = h.provision("user-2").await;
    assert_eq!(w["proxy"]["port"], 20000);
}

#[tokio::test]
async fn purge_is_idempotent_and_a_purged_customer_is_refused_elsewhere() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let (_, first, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    let (status, second, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first, second, "same purged_at");
    assert_eq!(fb.purges(), 1, "the box is not asked twice");
    assert_eq!(
        h.rt.journal_entries()
            .iter()
            .filter(|e| e.starts_with("runtime.stop_and_remove"))
            .count(),
        1
    );
    // Re-provisioning a purged reference, relaying to it and exporting it are refused.
    let (status, v) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["error"], "customer_purged");
    let (status, _, _) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}/mgmt/v1/switchboard"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/export"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(h.rt.specs().len(), 1);
    // Unknown id → 404.
    let (status, _, _) = h
        .call(Method::POST, "/v1/customers/nope/purge", Some(TOKEN), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn purge_stops_when_the_box_refuses_and_can_be_retried() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let name = format!("md-customer-{id}");
    let real = h.mgmt_token(&id);
    fb.expect_token("some-other-token"); // the box answers 401 to our purge
    let (status, body, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(body["error"], "box_purge_failed");
    assert!(
        !h.rt.is_removed(&name),
        "no removal without the audited box purge (R5)"
    );
    assert_eq!(fb.purges(), 0);
    let row = h.state.store.customer(&id).expect("store").expect("row");
    assert_eq!(row.status, crate::CustomerStatus::Purging);
    assert!(!row.mgmt_token.is_empty());
    // GET does not poll the runtime while purging.
    let (_, v, _) = h
        .call(
            Method::GET,
            &format!("/v1/customers/{id}"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(v["status"], "purging");
    assert!(v["runtime"].is_null());
    // Retry once the box accepts the token again.
    fb.expect_token(&real);
    let (status, body, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(h.rt.is_removed(&name) && h.rt.volume_removed(&name));
    assert_eq!(fb.purges(), 1);
}

#[tokio::test]
async fn purge_of_a_missing_container_skips_the_box_and_removes_the_volume() {
    let h = harness();
    let (fb, v) = h.provision_with_box("user-1").await;
    let id = id_of(&v);
    let name = format!("md-customer-{id}");
    let row = h.state.store.customer(&id).expect("store").expect("row");
    let handle = row.handle.expect("handle");
    // The container vanished behind the controller's back.
    h.rt.stop_and_remove(handle.clone(), false)
        .await
        .expect("remove");
    assert_eq!(
        h.rt.status(handle).await.expect("status"),
        ContainerStatus::Missing
    );
    let (status, body, _) = h
        .call(
            Method::POST,
            &format!("/v1/customers/{id}/purge"),
            Some(TOKEN),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(fb.purges(), 0, "no box to ask");
    assert!(h.rt.volume_removed(&name));
    assert_eq!(
        h.state
            .store
            .customer(&id)
            .expect("store")
            .expect("row")
            .status,
        crate::CustomerStatus::Purged
    );
}

// ---------------------------------------------------------------------------
// the HTTP mailbox admin client against an in-process admin endpoint
// ---------------------------------------------------------------------------

#[tokio::test]
async fn http_mailbox_admin_sends_the_bearer_and_reads_the_code() {
    let url = spawn_fake_mailbox_admin().await;
    let admin = HttpMailboxAdmin::new(&url, ADMIN_TOKEN).expect("client");
    let code = admin.allocate_setup_code().await.expect("code");
    assert_eq!(code, "c2V0dXAtY29kZS1mcm9tLW1haWxib3g");

    let wrong = HttpMailboxAdmin::new(&url, "not-the-admin-token").expect("client");
    let err = wrong.allocate_setup_code().await.expect_err("401");
    assert!(matches!(err, AdminError::Status(401)), "{err}");
    assert_eq!(err.safe_reason(), "mailbox returned status 401");

    let closed = HttpMailboxAdmin::new(&url, "").expect("client");
    assert!(matches!(
        closed.allocate_setup_code().await,
        Err(AdminError::Closed)
    ));

    let dead = HttpMailboxAdmin::new(&dead_url().await, ADMIN_TOKEN).expect("client");
    let err = dead.allocate_setup_code().await.expect_err("transport");
    assert!(matches!(err, AdminError::Transport(_)), "{err}");
    assert_eq!(err.safe_reason(), "mailbox transport error");

    // Through the service: the HTTP admin's code reaches the container env.
    let journal: Journal = Arc::new(Mutex::new(Vec::new()));
    let rt = Arc::new(FakeRuntime::with_journal(journal.clone()));
    let state = in_memory_state(test_config(), rt.clone(), Arc::new(admin)).expect("state");
    let h = Harness {
        state,
        rt,
        admin: Arc::new(FakeMailboxAdmin::new()),
        journal,
    };
    let (status, _) = h.provision("user-1").await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        h.rt.specs()[0].env_value("MD_SETUP_CODE"),
        Some("c2V0dXAtY29kZS1mcm9tLW1haWxib3g")
    );
}

// ---------------------------------------------------------------------------
// pure pieces: config, docker mappings, store, fake runtime
// ---------------------------------------------------------------------------

#[test]
fn config_parses_port_range_runtime_and_env_extra() {
    assert_eq!(parse_port_range("20000-20999"), Some((20000, 20999)));
    assert_eq!(parse_port_range(" 1 - 1 "), Some((1, 1)));
    assert_eq!(parse_port_range("20999-20000"), None);
    assert_eq!(parse_port_range("0-10"), None);
    assert_eq!(parse_port_range("abc"), None);
    assert_eq!(parse_port_range("20000"), None);
    assert_eq!(
        parse_env_extra("RUST_LOG=debug, MD_X = y ,novalue,=z,"),
        vec![
            ("RUST_LOG".to_owned(), "debug".to_owned()),
            ("MD_X".to_owned(), "y".to_owned())
        ]
    );
    assert!(parse_env_extra("").is_empty());
    assert_eq!(RuntimeKind::parse("Docker"), Some(RuntimeKind::Docker));
    assert_eq!(RuntimeKind::parse("fake"), Some(RuntimeKind::Fake));
    assert_eq!(RuntimeKind::parse("podman"), None);
    let d = Config::default();
    assert_eq!(d.bind, "0.0.0.0:8104");
    assert_eq!(d.proxy_port_range, (20000, 20999));
    assert_eq!(d.runtime, RuntimeKind::Docker);
    assert_eq!(d.docker_socket, "/var/run/docker.sock");
    assert_eq!(
        d.localdefender_image,
        "minedefender/md-localdefender:phase1"
    );
    assert_eq!(d.network, "minedefender-phase1_default");
    assert_eq!(d.public_host, "localhost");
    assert_eq!(d.db_path(), PathBuf::from("/data/hosting.db"));
    assert!(d.hosting_token.is_empty() && d.mailbox_admin_token.is_empty());
}

#[test]
fn docker_create_body_and_volume_request_map_the_spec() {
    let spec = ContainerSpec {
        name: "md-customer-abc".into(),
        image: "minedefender/md-localdefender:phase1".into(),
        network: "minedefender-phase1_default".into(),
        env: vec![
            ("MD_SETUP_CODE".into(), "code".into()),
            ("MD_EGRESS_DEFAULT".into(), "deny".into()),
        ],
        volume_name: "md-customer-abc-data".into(),
        volume_mount: "/data".into(),
        published: vec![(20000, 3128)],
        memory_bytes: None,
        nano_cpus: None,
        internal_port: None,
    };
    let body = create_body(&spec).expect("body");
    assert_eq!(
        body.image.as_deref(),
        Some("minedefender/md-localdefender:phase1")
    );
    assert_eq!(
        body.env,
        Some(vec![
            "MD_SETUP_CODE=code".to_owned(),
            "MD_EGRESS_DEFAULT=deny".to_owned()
        ])
    );
    assert_eq!(body.exposed_ports, Some(vec!["3128/tcp".to_owned()]));
    let labels = body.labels.expect("labels");
    assert_eq!(
        labels.get(CONTAINER_LABEL).map(String::as_str),
        Some("md-customer-abc")
    );
    let hc = body.host_config.expect("host config");
    assert_eq!(
        hc.binds,
        Some(vec!["md-customer-abc-data:/data".to_owned()])
    );
    assert_eq!(
        hc.network_mode.as_deref(),
        Some("minedefender-phase1_default")
    );
    let bindings = hc.port_bindings.expect("port bindings");
    let b = bindings
        .get("3128/tcp")
        .cloned()
        .flatten()
        .expect("binding");
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].host_ip.as_deref(), Some("0.0.0.0"));
    assert_eq!(b[0].host_port.as_deref(), Some("20000"));
    assert!(hc.restart_policy.is_some());

    let vol = volume_request(&spec);
    assert_eq!(vol.name.as_deref(), Some("md-customer-abc-data"));
    assert_eq!(
        vol.labels
            .expect("labels")
            .get(CONTAINER_LABEL)
            .map(String::as_str),
        Some("md-customer-abc")
    );
    assert_eq!(
        mgmt_base_url("md-customer-abc"),
        "http://md-customer-abc:8080"
    );

    let bad = ContainerSpec {
        name: String::new(),
        ..spec.clone()
    };
    assert!(matches!(
        create_body(&bad),
        Err(crate::RuntimeError::Spec(_))
    ));
    let bad = ContainerSpec {
        image: String::new(),
        ..spec
    };
    assert!(matches!(
        create_body(&bad),
        Err(crate::RuntimeError::Spec(_))
    ));
}

#[test]
fn docker_map_state_reads_status_and_health() {
    fn st(
        status: Option<ContainerStateStatusEnum>,
        health: Option<HealthStatusEnum>,
    ) -> ContainerState {
        ContainerState {
            status,
            health: health.map(|h| Health {
                status: Some(h),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    use ContainerStateStatusEnum as S;
    assert_eq!(map_state(None), ContainerStatus::Creating);
    assert_eq!(map_state(Some(&st(None, None))), ContainerStatus::Creating);
    assert_eq!(
        map_state(Some(&st(Some(S::CREATED), None))),
        ContainerStatus::Creating
    );
    assert_eq!(
        map_state(Some(&st(Some(S::RESTARTING), None))),
        ContainerStatus::Creating
    );
    assert_eq!(
        map_state(Some(&st(Some(S::RUNNING), None))),
        ContainerStatus::Running
    );
    assert_eq!(
        map_state(Some(&st(
            Some(S::RUNNING),
            Some(HealthStatusEnum::STARTING)
        ))),
        ContainerStatus::Running
    );
    assert_eq!(
        map_state(Some(&st(
            Some(S::RUNNING),
            Some(HealthStatusEnum::UNHEALTHY)
        ))),
        ContainerStatus::Running
    );
    assert_eq!(
        map_state(Some(&st(Some(S::RUNNING), Some(HealthStatusEnum::HEALTHY)))),
        ContainerStatus::Healthy
    );
    for s in [S::PAUSED, S::EXITED, S::DEAD, S::REMOVING, S::STOPPING] {
        assert_eq!(
            map_state(Some(&st(Some(s), Some(HealthStatusEnum::HEALTHY)))),
            ContainerStatus::Stopped
        );
    }
}

#[test]
fn store_migration_is_additive_and_customer_ref_is_unique() {
    md_core::migrations::check_additive(1, MIGRATION_1).expect("additive");
    let store = Store::open_in_memory().expect("store");
    let new = NewCustomer {
        id: "id-1".into(),
        customer_ref: "ref-1".into(),
        container_name: "md-customer-id-1".into(),
        volume_name: "md-customer-id-1-data".into(),
        proxy_username: "md-00000000".into(),
        proxy_password: "pw".into(),
        mgmt_token: "tk".into(),
    };
    let row = store
        .insert_provisioning(&new, (20000, 20001))
        .expect("insert");
    assert_eq!(row.proxy_port, 20000);
    assert_eq!(row.status, crate::CustomerStatus::Provisioning);
    let dup = NewCustomer {
        id: "id-2".into(),
        ..new.clone()
    };
    assert!(matches!(
        store.insert_provisioning(&dup, (20000, 20001)),
        Err(StoreError::Conflict)
    ));
    let other = NewCustomer {
        id: "id-3".into(),
        customer_ref: "ref-3".into(),
        ..new.clone()
    };
    assert_eq!(
        store
            .insert_provisioning(&other, (20000, 20001))
            .expect("insert")
            .proxy_port,
        20001
    );
    let third = NewCustomer {
        id: "id-4".into(),
        customer_ref: "ref-4".into(),
        ..new
    };
    assert!(matches!(
        store.insert_provisioning(&third, (20000, 20001)),
        Err(StoreError::NoFreePort)
    ));
    assert_eq!(
        Store::lowest_free_port(&[20000, 20002], (20000, 20003)),
        Some(20001)
    );
    assert_eq!(Store::lowest_free_port(&[20000], (20000, 20000)), None);

    let handle = RuntimeHandle {
        id: "c1".into(),
        mgmt_base_url: "http://c1:8080".into(),
    };
    store
        .set_handle("id-1", &handle, crate::CustomerStatus::Running)
        .expect("handle");
    let row = store.customer("id-1").expect("store").expect("row");
    assert_eq!(row.handle, Some(handle));
    assert_eq!(row.status, crate::CustomerStatus::Running);
    assert_eq!(
        store.customer_by_ref("ref-1").expect("store").map(|r| r.id),
        Some("id-1".into())
    );
    let purged_at = store.mark_purged("id-1").expect("purge");
    let row = store.customer("id-1").expect("store").expect("row");
    assert_eq!(row.purged_at, Some(purged_at));
    assert!(row.proxy_password.is_empty() && row.mgmt_token.is_empty());
    assert_eq!(store.used_ports().expect("ports"), vec![20001]);
    assert!(store.customer("missing").expect("store").is_none());
}

#[tokio::test]
async fn fake_runtime_progresses_and_reports_missing_after_removal() {
    let rt = FakeRuntime::new();
    let spec = ContainerSpec {
        name: "md-customer-x".into(),
        image: "img".into(),
        network: "net".into(),
        env: vec![],
        volume_name: "md-customer-x-data".into(),
        volume_mount: "/data".into(),
        published: vec![(20000, 3128)],
        memory_bytes: None,
        nano_cpus: None,
        internal_port: None,
    };
    rt.set_mgmt_base_url_for("md-customer-x", "http://127.0.0.1:1/");
    let h = rt.create_and_start(spec.clone()).await.expect("create");
    assert_eq!(
        h.mgmt_base_url, "http://127.0.0.1:1",
        "per-name setting wins, trailing slash trimmed"
    );
    assert_eq!(
        rt.status(h.clone()).await.expect("s"),
        ContainerStatus::Creating
    );
    assert_eq!(
        rt.status(h.clone()).await.expect("s"),
        ContainerStatus::Running
    );
    assert_eq!(
        rt.status(h.clone()).await.expect("s"),
        ContainerStatus::Healthy
    );
    assert_eq!(
        rt.status(h.clone()).await.expect("s"),
        ContainerStatus::Healthy
    );
    assert_eq!(rt.spec_for("md-customer-x"), Some(spec.clone()));
    assert!(
        rt.create_and_start(spec.clone()).await.is_err(),
        "a name is used once"
    );
    rt.stop_and_remove(h.clone(), true).await.expect("remove");
    assert_eq!(
        rt.status(h.clone()).await.expect("s"),
        ContainerStatus::Missing
    );
    assert!(rt.is_removed("md-customer-x") && rt.volume_removed("md-customer-x"));
    rt.stop_and_remove(h.clone(), true)
        .await
        .expect("idempotent");
    let unknown = RuntimeHandle {
        id: "nope".into(),
        mgmt_base_url: String::new(),
    };
    assert_eq!(
        rt.status(unknown).await.expect("s"),
        ContainerStatus::Missing
    );
    rt.fail_next_remove("boom");
    assert!(rt.stop_and_remove(h, false).await.is_err());
    // Default and queued URLs.
    rt.set_default_mgmt_base_url("http://default:8080");
    rt.push_mgmt_base_url("http://queued:8080");
    let s2 = ContainerSpec {
        name: "md-customer-y".into(),
        ..spec.clone()
    };
    let s3 = ContainerSpec {
        name: "md-customer-z".into(),
        ..spec
    };
    assert_eq!(
        rt.create_and_start(s2).await.expect("c").mgmt_base_url,
        "http://queued:8080"
    );
    assert_eq!(
        rt.create_and_start(s3).await.expect("c").mgmt_base_url,
        "http://default:8080"
    );
    assert_eq!(rt.specs().len(), 3);
    assert_eq!(rt.live_containers(), 2);
    assert_eq!(
        rt.journal_entries(),
        vec![
            "runtime.create_and_start:md-customer-x",
            "runtime.stop_and_remove:md-customer-x",
            "runtime.stop_and_remove:md-customer-x",
            "runtime.create_and_start:md-customer-y",
            "runtime.create_and_start:md-customer-z",
        ]
    );
}

// ---------------------------------------------------------------------------
// the customer site: second container, relay, clean-up, capacity, limits
// (contracts/site/README.md §2 and §6)
// ---------------------------------------------------------------------------

mod site {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const UUID: &str = "123e4567-e89b-42d3-a456-426614174000";

    #[derive(Clone, Debug)]
    struct SiteSeen {
        method: String,
        path: String,
        query: Option<String>,
        content_type: Option<String>,
        token: Option<String>,
        header_names: Vec<String>,
        body: Vec<u8>,
    }

    #[derive(Default)]
    struct FakeSite {
        seen: Mutex<Vec<SiteSeen>>,
    }

    impl FakeSite {
        fn seen(&self) -> Vec<SiteSeen> {
            self.seen.lock().unwrap_or_else(|e| e.into_inner()).clone()
        }
    }

    /// Records every request; `?big=1` answers 3 MiB, `?slow=1` answers after 12 s;
    /// everything else answers 201 `application/x-test` with two headers that
    /// must never reach the caller.
    async fn fs_any(State(fs): State<Arc<FakeSite>>, req: Request) -> Response {
        let (parts, body) = req.into_parts();
        let bytes = to_bytes(body, usize::MAX).await.unwrap_or_default();
        let header = |n: &str| {
            parts
                .headers
                .get(n)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        let query = parts.uri.query().map(str::to_owned);
        fs.seen
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(SiteSeen {
                method: parts.method.to_string(),
                path: parts.uri.path().to_owned(),
                query: query.clone(),
                content_type: header("content-type"),
                token: header("x-md-site-token"),
                header_names: parts.headers.keys().map(|k| k.as_str().to_owned()).collect(),
                body: bytes.to_vec(),
            });
        match query.as_deref() {
            Some("big=1") => {
                return (
                    StatusCode::OK,
                    [(header::CONTENT_TYPE, "text/plain")],
                    vec![b'x'; 3 * 1024 * 1024],
                )
                    .into_response()
            }
            Some("slow=1") => tokio::time::sleep(std::time::Duration::from_secs(12)).await,
            _ => {}
        }
        (
            StatusCode::CREATED,
            [
                (header::CONTENT_TYPE, "application/x-test"),
                (header::SET_COOKIE, "leak=1"),
                (header::HeaderName::from_static("x-leak"), "1"),
            ],
            format!("site-says:{} {}", parts.method, parts.uri.path()),
        )
            .into_response()
    }

    async fn spawn_fake_site() -> (Arc<FakeSite>, String) {
        let fs = Arc::new(FakeSite::default());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let app = Router::new().fallback(fs_any).with_state(fs.clone());
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (fs, format!("http://{addr}"))
    }

    fn site_config() -> Config {
        Config {
            site_enabled: true,
            site_image: "minedefender/md-site:test".into(),
            ..test_config()
        }
    }

    /// Provision with a fake box and a fake site behind the two containers.
    async fn provision_full(
        h: &Harness,
        customer_ref: &str,
    ) -> (Arc<FakeBox>, Arc<FakeSite>, Value, String) {
        let (fb, box_url) = spawn_fake_box(h.journal.clone()).await;
        let (fs, site_url) = spawn_fake_site().await;
        h.rt.push_mgmt_base_url(&box_url);
        h.rt.push_mgmt_base_url(&site_url);
        let (status, v) = h.provision(customer_ref).await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        let id = id_of(&v);
        let row = h.state.store.customer(&id).expect("store").expect("row");
        fb.expect_token(&row.mgmt_token);
        (fb, fs, v, id)
    }

    struct Answer {
        status: StatusCode,
        headers: HeaderMap,
        bytes: Bytes,
    }

    impl Answer {
        fn json(&self) -> Value {
            serde_json::from_slice(&self.bytes).unwrap_or(Value::Null)
        }
        fn text(&self) -> String {
            String::from_utf8_lossy(&self.bytes).into_owned()
        }
    }

    async fn send(
        state: &AppState,
        method: Method,
        uri: &str,
        token: Option<&str>,
        content_type: Option<&str>,
        body: Vec<u8>,
    ) -> Answer {
        let mut req = axum::http::Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if let Some(ct) = content_type {
            req = req.header(header::CONTENT_TYPE, ct);
        }
        let req = req
            .header(header::COOKIE, "session=secret")
            .header("x-csrf-token", "csrf")
            .body(Body::from(body))
            .expect("request");
        let resp = router(state.clone()).oneshot(req).await.expect("answers");
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        Answer {
            status,
            headers,
            bytes,
        }
    }

    async fn site_call(
        h: &Harness,
        id: &str,
        method: Method,
        rest: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> Answer {
        send(
            &h.state,
            method,
            &format!("/v1/customers/{id}/site{rest}"),
            Some(TOKEN),
            content_type,
            body.as_bytes().to_vec(),
        )
        .await
    }

    fn row_of(h: &Harness, id: &str) -> crate::CustomerRow {
        h.state.store.customer(id).expect("store").expect("row")
    }

    // ---- provisioning -----------------------------------------------------

    #[tokio::test]
    async fn provision_creates_box_and_site_with_the_contract_spec() {
        let h = harness_with(site_config());
        let (_, _, v, id) = provision_full(&h, "user-1").await;
        assert_eq!(v["site"]["status"], "starting");
        let specs = h.rt.specs();
        assert_eq!(specs.len(), 2);
        let (b, s) = (&specs[0], &specs[1]);
        assert_eq!(b.name, format!("md-customer-{id}"));
        assert_eq!(b.volume_name, format!("md-customer-{id}-data"));
        assert_eq!(s.name, format!("md-customer-{id}-site"));
        assert_eq!(s.volume_name, format!("md-customer-{id}-site-data"));
        assert_eq!(s.volume_mount, "/pb_data");
        assert_eq!(s.image, "minedefender/md-site:test");
        assert_eq!(s.network, b.network);
        assert!(s.published.is_empty(), "no published port on the site");
        assert_eq!(s.internal_port, Some(8090));
        assert_eq!(
            s.env_value("MD_BOX_URL"),
            Some(format!("http://md-customer-{id}:8080").as_str())
        );
        let mgmt = row_of(&h, &id).mgmt_token;
        assert_eq!(s.env_value("MD_MGMT_TOKEN"), Some(mgmt.as_str()));
        assert_eq!(b.env_value("MD_MGMT_TOKEN"), Some(mgmt.as_str()));
        let site_token = s.env_value("MD_SITE_TOKEN").expect("site token");
        assert_eq!(URL_SAFE_NO_PAD.decode(site_token).expect("b64url").len(), 32);
        assert_ne!(site_token, mgmt);
        assert_eq!(row_of(&h, &id).site_token.as_deref(), Some(site_token));
        for (k, val) in crate::service::NO_PROXY_ENV {
            assert_eq!(s.env_value(k), Some(*val), "{k}");
        }
        assert_eq!((s.memory_bytes, s.nano_cpus), (None, None));
        assert_eq!((b.memory_bytes, b.nano_cpus), (None, None));
        assert_eq!(h.rt.live_container_names().len(), 2);
        assert_eq!(h.rt.live_volume_names().len(), 2);
        // Another customer: a different site token.
        let (_, _, _, id2) = provision_full(&h, "user-2").await;
        let t2 = row_of(&h, &id2).site_token.expect("t2");
        assert_ne!(t2, site_token);
        assert!(!format!("{:?}", specs[1]).contains(site_token), "Debug hides env values");
        assert!(!format!("{:?}", row_of(&h, &id)).contains(site_token));
    }

    #[tokio::test]
    async fn resource_limits_reach_the_specs_only_when_configured() {
        let h = harness_with(Config {
            customer_memory_mb: Some(256),
            customer_nano_cpus: Some(500_000_000),
            site_memory_mb: Some(128),
            site_nano_cpus: Some(250_000_000),
            ..site_config()
        });
        h.provision("user-1").await;
        let specs = h.rt.specs();
        assert_eq!(specs[0].memory_bytes, Some(256 * 1024 * 1024));
        assert_eq!(specs[0].nano_cpus, Some(500_000_000));
        assert_eq!(specs[1].memory_bytes, Some(128 * 1024 * 1024));
        assert_eq!(specs[1].nano_cpus, Some(250_000_000));
        // Unset → no limit, as before.
        let h = harness_with(site_config());
        h.provision("user-1").await;
        assert!(h
            .rt
            .specs()
            .iter()
            .all(|s| s.memory_bytes.is_none() && s.nano_cpus.is_none()));
    }

    #[test]
    fn docker_body_applies_limits_and_publishes_nothing_for_the_site() {
        let mut spec = ContainerSpec {
            name: "md-customer-x-site".into(),
            image: "img".into(),
            network: "net".into(),
            env: vec![],
            volume_name: "md-customer-x-site-data".into(),
            volume_mount: "/pb_data".into(),
            published: vec![],
            memory_bytes: Some(1 << 28),
            nano_cpus: Some(1_500_000_000),
            internal_port: Some(8090),
        };
        let body = create_body(&spec).expect("body");
        let host = body.host_config.expect("host config");
        assert_eq!(host.memory, Some(1 << 28));
        assert_eq!(host.nano_cpus, Some(1_500_000_000));
        assert!(host.port_bindings.expect("bindings").is_empty());
        assert_eq!(
            host.binds,
            Some(vec!["md-customer-x-site-data:/pb_data".to_owned()])
        );
        spec.memory_bytes = None;
        spec.nano_cpus = None;
        let host = create_body(&spec).expect("body").host_config.expect("host");
        assert_eq!((host.memory, host.nano_cpus), (None, None));
    }

    #[test]
    fn site_config_parsing_and_capacity_defaults() {
        use crate::config::{parse_bool, parse_cpus};
        assert_eq!(parse_bool("TRUE"), Some(true));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("maybe"), None);
        assert_eq!(parse_cpus("0.5"), Some(500_000_000));
        assert_eq!(parse_cpus("2"), Some(2_000_000_000));
        assert_eq!(parse_cpus("0"), None);
        assert_eq!(parse_cpus("x"), None);
        let d = Config::default();
        assert_eq!((d.max_customers(), d.warn_customers()), (1000, 800));
        assert_eq!(d.site_image, "minedefender/md-site:phase1");
        let small = Config {
            proxy_port_range: (1, 7),
            ..Config::default()
        };
        assert_eq!((small.max_customers(), small.warn_customers()), (7, 5));
        let set = Config {
            max_customers: Some(10),
            warn_customers: Some(3),
            ..Config::default()
        };
        assert_eq!((set.max_customers(), set.warn_customers()), (10, 3));
    }

    #[tokio::test]
    async fn site_disabled_keeps_one_container_and_answers_404() {
        let h = harness();
        let (_, v) = h.provision_with_box("user-1").await;
        let id = id_of(&v);
        assert_eq!(h.rt.specs().len(), 1);
        assert_eq!(v["site"]["status"], "absent");
        for rest in ["", "/", "/api/md/status", "/_/"] {
            let a = site_call(&h, &id, Method::GET, rest, None, "").await;
            assert_eq!(a.status, StatusCode::NOT_FOUND, "{rest}");
            assert_eq!(a.json()["error"], "site_disabled");
        }
        assert_eq!(h.rt.specs().len(), 1, "no site was created");
    }

    #[tokio::test]
    async fn site_routes_need_the_bearer_and_unknown_or_purged_customers_are_handled() {
        let h = harness_with(site_config());
        let (_, fs, _, id) = provision_full(&h, "user-1").await;
        for token in [None, Some("wrong")] {
            let a = send(
                &h.state,
                Method::GET,
                &format!("/v1/customers/{id}/site/api/md/status"),
                token,
                None,
                vec![],
            )
            .await;
            assert_eq!(a.status, StatusCode::UNAUTHORIZED);
            let a = send(&h.state, Method::GET, "/v1/capacity", token, None, vec![]).await;
            assert_eq!(a.status, StatusCode::UNAUTHORIZED);
        }
        assert!(fs.seen().is_empty());
        let a = site_call(&h, "nope", Method::GET, "/api/md/status", None, "").await;
        assert_eq!(a.status, StatusCode::NOT_FOUND);
        assert_eq!(a.json()["error"], "not_found");
        let a = send(
            &h.state,
            Method::GET,
            &format!("/v1/customers/%32{}/site/api/md/status", &id[1..]),
            Some(TOKEN),
            None,
            vec![],
        )
        .await;
        assert_eq!(a.status, StatusCode::NOT_FOUND, "an encoded id names no row");
        let (status, _, _) = h
            .call(Method::POST, &format!("/v1/customers/{id}/purge"), Some(TOKEN), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        let a = site_call(&h, &id, Method::GET, "/api/md/status", None, "").await;
        assert_eq!(a.status, StatusCode::CONFLICT);
        assert_eq!(a.json()["error"], "customer_purged");
        assert!(fs.seen().is_empty());
    }

    // ---- clean-up ---------------------------------------------------------

    #[tokio::test]
    async fn every_failure_after_something_was_created_removes_all_of_it() {
        #[derive(Clone, Copy, Debug)]
        enum Step {
            BoxCreate,
            SiteCreate,
            SiteStart,
            StoreSetHandle,
            StoreSetSite,
        }
        for step in [
            Step::BoxCreate,
            Step::SiteCreate,
            Step::SiteStart,
            Step::StoreSetHandle,
            Step::StoreSetSite,
        ] {
            let h = harness_with(site_config());
            match step {
                Step::BoxCreate => h.rt.fail_next_create("boom-box"),
                Step::SiteCreate => h.rt.fail_create_for("-site", "boom-site"),
                Step::SiteStart => h.rt.fail_start_for("-site", "boom-start"),
                Step::StoreSetHandle => {
                    *h.state.store.fail_next.lock().expect("lock") = Some("set_handle")
                }
                Step::StoreSetSite => {
                    *h.state.store.fail_next.lock().expect("lock") = Some("set_site")
                }
            }
            let (status, v) = h.provision("user-1").await;
            let expected = match step {
                Step::StoreSetHandle | Step::StoreSetSite => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::BAD_GATEWAY,
            };
            assert_eq!(status, expected, "{step:?}: {v}");
            assert!(
                h.rt.live_container_names().is_empty(),
                "{step:?}: {:?}",
                h.rt.live_container_names()
            );
            assert!(h.rt.live_volume_names().is_empty(), "{step:?}");
            assert!(h.state.store.customers().expect("rows").is_empty(), "{step:?}");
            assert!(h.state.store.used_ports().expect("ports").is_empty(), "{step:?}");
            // The same reference is a fresh creation and reuses the port.
            h.rt.clear_failures();
            let (status, v) = h.provision("user-1").await;
            assert_eq!(status, StatusCode::CREATED, "{step:?}: {v}");
            assert_eq!(v["proxy"]["port"], 20000, "{step:?}");
            assert_eq!(h.rt.live_container_names().len(), 2);
            let (status, v) = h.provision("user-2").await;
            assert_eq!(status, StatusCode::CREATED);
            assert_eq!(v["proxy"]["port"], 20001);
        }
    }

    #[tokio::test]
    async fn a_failed_cleanup_step_does_not_mask_the_original_error() {
        let h = harness_with(site_config());
        h.rt.fail_create_for("-site", "site refused");
        h.rt.fail_next_remove("remove refused");
        let (status, v) = h.provision("user-1").await;
        assert_eq!(status, StatusCode::BAD_GATEWAY, "{v}");
        assert_eq!(v["error"], "runtime");
        assert!(!v.to_string().contains("refused"));
        // The first removal (the site that never existed) failed, the box's still ran.
        assert!(h.rt.live_container_names().is_empty());
        assert!(h.state.store.customers().expect("rows").is_empty());
    }

    // ---- lazy creation ----------------------------------------------------

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_row_without_a_site_gets_exactly_one_on_concurrent_first_relays() {
        let h = harness(); // site disabled: the row has no site
        let (_, v) = h.provision_with_box("user-1").await;
        let id = id_of(&v);
        assert!(row_of(&h, &id).site_handle.is_none());
        assert_eq!(h.rt.specs().len(), 1);
        let (fs, site_url) = spawn_fake_site().await;
        h.rt.push_mgmt_base_url(&site_url);
        h.rt.set_create_delay_ms(150);
        let enabled = AppState::new(
            site_config(),
            h.state.store.clone(),
            h.rt.clone(),
            h.admin.clone(),
        )
        .expect("state");
        // A forbidden path does not create the site.
        let a = send(
            &enabled,
            Method::GET,
            &format!("/v1/customers/{id}/site/_/"),
            Some(TOKEN),
            None,
            vec![],
        )
        .await;
        assert_eq!(a.status, StatusCode::FORBIDDEN);
        assert_eq!(h.rt.specs().len(), 1, "a refused path creates nothing");
        let hits = Arc::new(AtomicUsize::new(0));
        let mut tasks = Vec::new();
        for _ in 0..8 {
            let (st, id, hits) = (enabled.clone(), id.clone(), hits.clone());
            tasks.push(tokio::spawn(async move {
                let a = send(
                    &st,
                    Method::GET,
                    &format!("/v1/customers/{id}/site/api/md/status"),
                    Some(TOKEN),
                    None,
                    vec![],
                )
                .await;
                if a.status == StatusCode::CREATED {
                    hits.fetch_add(1, Ordering::SeqCst);
                }
            }));
        }
        for t in tasks {
            t.await.expect("task");
        }
        assert_eq!(hits.load(Ordering::SeqCst), 8, "every call was relayed");
        assert_eq!(h.rt.specs().len(), 2, "exactly one site container");
        assert_eq!(h.rt.live_volume_names().len(), 2);
        let row = row_of(&h, &id);
        assert!(row.site_handle.is_some() && row.site_token.is_some());
        let seen = fs.seen();
        assert_eq!(seen.len(), 8);
        assert!(seen.iter().all(|s| s.token == row.site_token));
    }

    #[tokio::test]
    async fn lazy_creation_failure_is_502_and_leaves_nothing_then_retries() {
        let h = harness();
        let (_, v) = h.provision_with_box("user-1").await;
        let id = id_of(&v);
        let enabled = AppState::new(
            site_config(),
            h.state.store.clone(),
            h.rt.clone(),
            h.admin.clone(),
        )
        .expect("state");
        h.rt.fail_start_for("-site", "start refused");
        let a = send(
            &enabled,
            Method::GET,
            &format!("/v1/customers/{id}/site/api/md/status"),
            Some(TOKEN),
            None,
            vec![],
        )
        .await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_unavailable");
        assert!(row_of(&h, &id).site_handle.is_none());
        assert_eq!(h.rt.live_container_names().len(), 1, "only the box remains");
        h.rt.clear_failures();
        let (fs, url) = spawn_fake_site().await;
        h.rt.push_mgmt_base_url(&url);
        let a = send(
            &enabled,
            Method::GET,
            &format!("/v1/customers/{id}/site/api/md/status"),
            Some(TOKEN),
            None,
            vec![],
        )
        .await;
        assert_eq!(a.status, StatusCode::CREATED);
        assert_eq!(fs.seen().len(), 1);
    }

    // ---- relay: happy paths ----------------------------------------------

    #[tokio::test]
    async fn every_allowlisted_site_route_is_relayed_with_token_body_and_type() {
        let h = harness_with(site_config());
        let (_, fs, _, id) = provision_full(&h, "user-1").await;
        let token = row_of(&h, &id).site_token.expect("site token");
        let mgmt = row_of(&h, &id).mgmt_token;
        let form = Some("application/x-www-form-urlencoded");
        let json = Some("application/json");
        let long_class = "a".repeat(253);
        // (method, rest after /site, expected rebuilt path, query, content type, body)
        type Case<'a> = (Method, String, String, Option<&'a str>, Option<&'a str>, &'a str);
        let mut cases: Vec<Case> = Vec::new();
        let mut add = |m: Method, rest: &str, want: &str, q: Option<&'static str>, ct, body| {
            cases.push((m, rest.to_owned(), want.to_owned(), q, ct, body));
        };
        add(Method::GET, "", "/", None, None, "");
        add(Method::GET, "/", "/", None, None, "");
        add(Method::GET, "/?lang=en", "/", Some("lang=en"), None, "");
        add(Method::GET, "/assets/htmx.min.js", "/assets/htmx.min.js", None, None, "");
        add(Method::GET, "/assets/site.css", "/assets/site.css", None, None, "");
        add(Method::GET, "/assets/site.js", "/assets/site.js", None, None, "");
        for p in ["status", "switchboard", "notices", "tracker", "coverage", "preferences", "devices", "export"] {
            add(Method::GET, &format!("/api/md/{p}"), &format!("/api/md/{p}"), None, None, "");
        }
        add(Method::GET, "/api/md/activity?limit=5", "/api/md/activity", Some("limit=5"), None, "");
        add(Method::PUT, "/api/md/switchboard/example.com", "/api/md/switchboard/example.com", None, json, "{\"egress\":true}");
        add(Method::PUT, &format!("/api/md/switchboard/{long_class}"), &format!("/api/md/switchboard/{long_class}"), None, json, "{\"capture\":false}");
        add(Method::POST, &format!("/api/md/notices/{UUID}/enable_egress"), &format!("/api/md/notices/{UUID}/enable_egress"), None, None, "");
        add(Method::POST, &format!("/api/md/notices/{UUID}/enable_capture"), &format!("/api/md/notices/{UUID}/enable_capture"), None, None, "");
        add(Method::POST, "/api/md/activity/12/undo", "/api/md/activity/12/undo", None, None, "");
        add(Method::PUT, "/api/md/preferences", "/api/md/preferences", None, json, "{\"display_name\":\"A\"}");
        add(Method::POST, "/api/md/devices", "/api/md/devices", None, json, "{\"name\":\"Phone\",\"kind\":\"phone\"}");
        add(Method::DELETE, "/api/md/devices/abc123", "/api/md/devices/abc123", None, None, "");
        for p in ["status", "notices", "switchboard", "activity", "tracker", "devices", "preferences"] {
            add(Method::GET, &format!("/ui/{p}"), &format!("/ui/{p}"), None, None, "");
        }
        add(Method::POST, &format!("/ui/notices/{UUID}/enable_capture"), &format!("/ui/notices/{UUID}/enable_capture"), None, None, "");
        add(Method::PUT, "/ui/switchboard/example.com", "/ui/switchboard/example.com", None, form, "switch=egress&value=on");
        add(Method::POST, "/ui/activity/7/undo", "/ui/activity/7/undo", None, None, "");
        add(Method::POST, "/ui/devices", "/ui/devices", None, form, "name=Tv&kind=tv");
        add(Method::DELETE, "/ui/devices/zz9", "/ui/devices/zz9", None, None, "");
        add(Method::PUT, "/ui/preferences", "/ui/preferences", None, form, "display_name=A&default_device=mac&notify_new_class=on");
        // An encoded spelling of an allowed path is decoded once and rebuilt.
        add(Method::GET, "/api/md/%73tatus", "/api/md/status", None, None, "");
        let n = cases.len();
        for (method, rest, want, query, ct, body) in cases {
            let before = fs.seen().len();
            let a = site_call(&h, &id, method.clone(), &rest, ct, body).await;
            assert_eq!(a.status, StatusCode::CREATED, "{method} {rest}: {}", a.text());
            assert_eq!(
                a.headers.get(header::CONTENT_TYPE).map(|v| v.to_str().expect("ct")),
                Some("application/x-test")
            );
            assert_eq!(a.text(), format!("site-says:{method} {want}"));
            assert!(a.headers.get(header::SET_COOKIE).is_none(), "{rest}");
            assert!(a.headers.get("x-leak").is_none(), "{rest}");
            let seen = fs.seen();
            assert_eq!(seen.len(), before + 1, "{method} {rest}");
            let s = &seen[before];
            assert_eq!(s.method, method.as_str());
            assert_eq!(s.path, want, "{rest}");
            assert_eq!(s.query.as_deref(), query, "{rest}");
            assert_eq!(s.token.as_deref(), Some(token.as_str()));
            assert_eq!(s.content_type.as_deref(), ct, "{rest}");
            let sends_body = matches!(method, Method::PUT | Method::POST);
            assert_eq!(s.body, if sends_body { body.as_bytes().to_vec() } else { Vec::new() });
            for forbidden in ["authorization", "cookie", "x-csrf-token"] {
                assert!(!s.header_names.iter().any(|n| n == forbidden), "{forbidden} reached the site");
            }
            assert!(!String::from_utf8_lossy(&s.body).contains(&mgmt));
        }
        assert_eq!(fs.seen().len(), n);
    }

    // ---- relay: refusals --------------------------------------------------

    #[tokio::test]
    async fn everything_off_the_site_allowlist_is_403_and_the_site_sees_nothing() {
        let h = harness_with(site_config());
        let (_, fs, _, id) = provision_full(&h, "user-1").await;
        let c254 = "a".repeat(254);
        let d33 = "a".repeat(33);
        let f65 = format!("{}.js", "a".repeat(63));
        let q513 = format!("/api/md/status?{}", "a".repeat(513));
        let forbidden: Vec<(Method, String)> = vec![
            // PocketBase surfaces
            (Method::GET, "/_/".into()),
            (Method::GET, "/_/x".into()),
            (Method::GET, "/_".into()),
            (Method::GET, "/api/collections/users/records".into()),
            (Method::POST, "/api/collections/users/records".into()),
            (Method::GET, "/api/admins".into()),
            (Method::GET, "/api/admins/auth-with-password".into()),
            (Method::POST, "/api/superusers".into()),
            (Method::GET, "/api/files/a/b/c".into()),
            (Method::GET, "/api/realtime".into()),
            (Method::POST, "/api/batch".into()),
            (Method::GET, "/api/backups".into()),
            (Method::GET, "/api/logs".into()),
            (Method::GET, "/api/settings".into()),
            (Method::GET, "/api/health".into()),
            (Method::GET, "/api".into()),
            (Method::GET, "/api/md".into()),
            (Method::GET, "/health".into()),
            // dot segments and spellings
            (Method::GET, "/api/md/x/../../_/".into()),
            (Method::GET, "/api/md/x/../../_".into()),
            (Method::GET, "/ui/./status".into()),
            (Method::GET, "/api/md/..%2F..%2F_".into()),
            (Method::GET, "/api/md/..%2f..%2f_".into()),
            (Method::GET, "/api/md/%2e%2e/%2e%2e/_".into()),
            (Method::GET, "/api/md/%2E%2E/status".into()),
            (Method::GET, "/api/md/%252e%252e/status".into()),
            (Method::GET, "/api/md/%252fstatus".into()),
            (Method::GET, "/api/md%5Cstatus".into()),
            (Method::GET, "/api%5Cmd/status".into()),
            (Method::GET, "/api/md/status%3Fx=1".into()),
            (Method::GET, "/api/md/status%23x".into()),
            (Method::GET, "/api//md/status".into()),
            (Method::GET, "//api/md/status".into()),
            (Method::GET, "///".into()),
            (Method::GET, "/api/md/status/".into()),
            (Method::GET, "/api/md/%C3%A9".into()),
            (Method::GET, "/api/md/status%00".into()),
            (Method::GET, "/api/md/status%20".into()),
            (Method::GET, "/api/md/%zz".into()),
            // wrong method on an allowed path
            (Method::POST, "/api/md/status".into()),
            (Method::DELETE, "/api/md/status".into()),
            (Method::PUT, "/api/md/devices".into()),
            (Method::GET, format!("/api/md/notices/{UUID}/enable_egress")),
            (Method::PUT, format!("/ui/notices/{UUID}/enable_egress")),
            (Method::POST, "/".into()),
            (Method::PUT, "/assets/site.css".into()),
            (Method::DELETE, "/ui/devices".into()),
            (Method::GET, "/ui/coverage".into()),
            (Method::GET, "/ui/export".into()),
            (Method::PATCH, "/api/md/preferences".into()),
            // bad segments
            (Method::PUT, "/api/md/switchboard/Example.com".into()),
            (Method::PUT, "/api/md/switchboard/a..b".into()),
            (Method::PUT, "/api/md/switchboard/a%2Fb".into()),
            (Method::PUT, "/api/md/switchboard/".into()),
            (Method::PUT, format!("/api/md/switchboard/{c254}")),
            (Method::PUT, format!("/ui/switchboard/{c254}")),
            (Method::POST, "/api/md/notices/not-a-uuid/enable_egress".into()),
            (Method::POST, format!("/api/md/notices/{UUID}/disable_egress")),
            (Method::POST, format!("/api/md/notices/{UUID}")),
            (Method::POST, "/api/md/activity/abc/undo".into()),
            (Method::POST, "/api/md/activity/123456789012345678901/undo".into()),
            (Method::POST, "/api/md/activity/-1/undo".into()),
            (Method::POST, "/ui/activity//undo".into()),
            (Method::DELETE, "/api/md/devices/ABC".into()),
            (Method::DELETE, "/api/md/devices/abc-1".into()),
            (Method::DELETE, format!("/api/md/devices/{d33}")),
            (Method::DELETE, "/ui/devices/a.b".into()),
            (Method::GET, "/assets/.env".into()),
            (Method::GET, "/assets/../x".into()),
            (Method::GET, "/assets/a/b".into()),
            (Method::GET, "/assets/UPPER.js".into()),
            (Method::GET, "/assets/a%20b".into()),
            (Method::GET, "/assets".into()),
            (Method::GET, "/assets/".into()),
            (Method::GET, format!("/assets/{f65}")),
            // queries
            (Method::GET, q513),
            (Method::GET, "/api/md/status?a=b+c".into()),
            (Method::GET, "/api/md/status?a=%2Fb".into()),
            (Method::GET, "/api/md/status?a=%252e".into()),
            (Method::GET, "/api/md/status?a=../b".into()),
            (Method::GET, "/api/md/status?a=%2e%2e".into()),
            (Method::GET, "/api/md/status?a=b;c".into()),
            (Method::POST, "/api/md/devices?x=1".into()),
            (Method::PUT, "/api/md/preferences?x=1".into()),
            (Method::DELETE, "/api/md/devices/abc?x=1".into()),
            (Method::POST, "/ui/devices?x=1".into()),
        ];
        for (method, rest) in &forbidden {
            let a = site_call(&h, &id, method.clone(), rest, None, "{}").await;
            assert_eq!(a.status, StatusCode::FORBIDDEN, "{method} {rest}: {}", a.text());
            assert_eq!(a.json()["error"], "not_relayed", "{method} {rest}");
        }
        assert!(fs.seen().is_empty(), "the site saw {:?}", fs.seen());
        assert_eq!(h.rt.specs().len(), 2);
    }

    #[test]
    fn validate_site_relay_unit_cases() {
        use crate::service::validate_site_relay;
        let ok = |m: Method, p: &str, q: Option<&str>| validate_site_relay(&m, p, q);
        assert_eq!(ok(Method::GET, "", None).expect("root").path_and_query(), "");
        assert_eq!(ok(Method::GET, "/", Some("a=1")).expect("root").path_and_query(), "?a=1");
        assert!(matches!(ok(Method::GET, "/api\\md/status", None), Err(ServiceError::NotRelayed)));
        assert!(matches!(ok(Method::GET, "/api/md/é", None), Err(ServiceError::NotRelayed)));
        assert!(matches!(ok(Method::GET, "api/md/status", None), Err(ServiceError::NotRelayed)));
        assert!(matches!(
            ok(Method::GET, &format!("/{}", "a/".repeat(600)), None),
            Err(ServiceError::NotRelayed)
        ));
        let t = ok(Method::GET, "/api/md/%73tatus", None).expect("decoded once");
        assert_eq!(t.segments, ["api", "md", "status"]);
        let uri: Uri = "/v1/customers/abc/site".parse().expect("uri");
        assert_eq!(crate::http::raw_site_target(&uri), Some(("abc", "")));
        let uri: Uri = "/v1/customers/abc/site/a/%2e".parse().expect("uri");
        assert_eq!(crate::http::raw_site_target(&uri), Some(("abc", "/a/%2e")));
        let uri: Uri = "/v1/customers/abc/sites".parse().expect("uri");
        assert_eq!(crate::http::raw_site_target(&uri), None);
    }

    // ---- relay: limits and failures ---------------------------------------

    #[tokio::test]
    async fn site_body_and_response_limits() {
        let h = harness_with(site_config());
        let (_, fs, _, id) = provision_full(&h, "user-1").await;
        let over = "x".repeat(MAX_BODY_BYTES + 1);
        let a = site_call(&h, &id, Method::POST, "/api/md/devices", Some("application/json"), &over).await;
        assert_eq!(a.status, StatusCode::PAYLOAD_TOO_LARGE);
        assert!(fs.seen().is_empty());
        let exact = "x".repeat(MAX_BODY_BYTES);
        let a = site_call(&h, &id, Method::POST, "/api/md/devices", Some("application/json"), &exact).await;
        assert_eq!(a.status, StatusCode::CREATED);
        assert_eq!(fs.seen()[0].body.len(), MAX_BODY_BYTES);
        let a = site_call(&h, &id, Method::GET, "/?big=1", None, "").await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_response_too_large");
    }

    #[tokio::test]
    async fn site_down_is_502_site_unavailable() {
        let h = harness_with(site_config());
        let (_, box_url) = spawn_fake_box(h.journal.clone()).await;
        h.rt.push_mgmt_base_url(&box_url);
        h.rt.push_mgmt_base_url(&dead_url().await);
        let (status, v) = h.provision("user-1").await;
        assert_eq!(status, StatusCode::CREATED);
        let a = site_call(&h, &id_of(&v), Method::GET, "/api/md/status", None, "").await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_unavailable");
        assert!(!a.text().contains("127.0.0.1"), "no address in the body");
    }

    #[tokio::test]
    async fn site_that_does_not_answer_within_ten_seconds_is_502() {
        let h = harness_with(site_config());
        let (_, _, _, id) = provision_full(&h, "user-1").await;
        let started = std::time::Instant::now();
        let a = site_call(&h, &id, Method::GET, "/?slow=1", None, "").await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_unavailable");
        assert!(started.elapsed() < std::time::Duration::from_secs(12));
    }

    // ---- secrets ----------------------------------------------------------

    #[derive(Clone, Default)]
    struct LogBuf(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for LogBuf {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A process-wide subscriber (the callsite cache of a thread-local one is
    /// not reliable while other tests run); it also collects the other tests'
    /// lines, which is fine: tests search for their own unique text.
    fn log_buf() -> LogBuf {
        static LOG: std::sync::OnceLock<LogBuf> = std::sync::OnceLock::new();
        LOG.get_or_init(|| {
            let buf = LogBuf::default();
            let writer = buf.clone();
            let sub = tracing_subscriber::fmt()
                .with_writer(move || writer.clone())
                .with_ansi(false)
                .with_max_level(tracing::Level::TRACE)
                .finish();
            tracing::subscriber::set_global_default(sub).expect("no other global subscriber");
            buf
        })
        .clone()
    }

    #[tokio::test]
    async fn neither_token_appears_in_any_response_or_log_line() {
        let buf = log_buf();
        let h = harness_with(site_config());
        let (_, _, v, id) = provision_full(&h, "user-1").await;
        let row = row_of(&h, &id);
        let (site_token, mgmt) = (row.site_token.clone().expect("t"), row.mgmt_token.clone());
        let mut bodies = vec![v.to_string()];
        for (m, rest) in [
            (Method::GET, "/api/md/status"),
            (Method::GET, "/_/"),
            (Method::GET, "/api/md/..%2F_"),
            (Method::GET, "/?big=1"),
        ] {
            bodies.push(site_call(&h, &id, m, rest, None, "").await.text());
        }
        let (_, st, raw) = h.call(Method::GET, &format!("/v1/customers/{id}?reveal=true"), Some(TOKEN), None).await;
        bodies.push(st.to_string());
        bodies.push(String::from_utf8_lossy(&raw).into_owned());
        // A lazy creation that fails, and a provision that fails, are logged too.
        h.rt.fail_create_for("-site", "refused");
        bodies.push(h.provision("user-2").await.1.to_string());
        let (_, _, _) = h.call(Method::POST, &format!("/v1/customers/{id}/purge"), Some(TOKEN), None).await;
        for b in &bodies {
            assert!(!b.contains(&site_token) && !b.contains(&mgmt), "token in a response");
        }
        let log = String::from_utf8_lossy(&buf.0.lock().expect("log")).into_owned();
        assert!(log.contains("customer provisioned"), "logs were captured: {log:?}");
        assert!(!log.contains(&site_token), "site token in a log line");
        assert!(!log.contains(&mgmt), "management token in a log line");
    }

    // ---- capacity ---------------------------------------------------------

    async fn capacity(h: &Harness) -> Value {
        let a = send(&h.state, Method::GET, "/v1/capacity", Some(TOKEN), None, vec![]).await;
        assert_eq!(a.status, StatusCode::OK);
        a.json()
    }

    #[tokio::test]
    async fn capacity_guard_warns_then_refuses_without_creating_anything() {
        let h = harness_with(Config {
            max_customers: Some(2),
            warn_customers: Some(1),
            ..site_config()
        });
        assert_eq!(capacity(&h).await, json!({ "customers": 0, "max": 2, "warn": 1, "state": "ok" }));
        let (status, _) = h.provision("user-1").await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(capacity(&h).await, json!({ "customers": 1, "max": 2, "warn": 1, "state": "warn" }));
        let (_, _, b, _) = provision_full(&h, "user-2").await;
        assert_eq!(capacity(&h).await["state"], "full");
        let issued = h.admin.issued().len();
        let (status, v) = h.provision("user-3").await;
        assert_eq!(status, StatusCode::CONFLICT, "{v}");
        assert_eq!(v["error"], "at_capacity");
        assert!(!v.to_string().contains("user-3"));
        assert_eq!(h.rt.specs().len(), 4, "nothing created for the refused customer");
        assert_eq!(h.admin.issued().len(), issued, "no setup code spent");
        assert_eq!(h.state.store.customers().expect("rows").len(), 2);
        // An existing reference is still answered.
        let (status, again) = h.provision("user-2").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(again["customer_id"], b["customer_id"]);
        // After a purge a new customer fits.
        let (status, _, _) = h
            .call(Method::POST, &format!("/v1/customers/{}/purge", id_of(&b)), Some(TOKEN), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(capacity(&h).await["state"], "warn");
        let (status, v) = h.provision("user-3").await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
    }

    #[tokio::test]
    async fn concurrent_provisions_cannot_exceed_the_maximum() {
        let h = harness_with(Config {
            max_customers: Some(1),
            ..site_config()
        });
        let (a, b) = tokio::join!(h.provision("user-a"), h.provision("user-b"));
        let mut codes = [a.0.as_u16(), b.0.as_u16()];
        codes.sort_unstable();
        assert_eq!(codes, [201, 409]);
        assert_eq!(h.state.store.customers().expect("rows").len(), 1);
    }

    // ---- purge and status -------------------------------------------------

    #[tokio::test]
    async fn purge_removes_the_site_as_well_and_is_idempotent() {
        let h = harness_with(site_config());
        let (fb, _, _, id) = provision_full(&h, "user-1").await;
        assert_eq!(h.rt.live_container_names().len(), 2);
        assert_eq!(h.rt.live_volume_names().len(), 2);
        let path = format!("/v1/customers/{id}/purge");
        let (status, v, _) = h.call(Method::POST, &path, Some(TOKEN), None).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(fb.purges(), 1);
        assert!(h.rt.live_container_names().is_empty());
        assert!(h.rt.live_volume_names().is_empty());
        assert!(h.rt.is_removed(&format!("md-customer-{id}-site")));
        assert!(h.rt.volume_removed(&format!("md-customer-{id}-site")));
        let entries = h.journal.lock().expect("journal").clone();
        let pos = |needle: String| entries.iter().position(|e| *e == needle).expect(&needle);
        assert!(pos("box.purge".into()) < pos(format!("runtime.stop_and_remove:md-customer-{id}")));
        assert!(entries.contains(&format!("runtime.stop_and_remove:md-customer-{id}-site")));
        assert_eq!(row_of(&h, &id).site_token.as_deref(), Some(""), "site token blanked");
        let (status, v2, _) = h.call(Method::POST, &path, Some(TOKEN), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(v2["purged_at"], v["purged_at"]);
        let (_, st, _) = h.call(Method::GET, &format!("/v1/customers/{id}"), Some(TOKEN), None).await;
        assert_eq!(st["site"]["status"], "absent");
    }

    #[tokio::test]
    async fn purging_a_customer_without_a_site_works() {
        let h = harness();
        let (fb, v) = h.provision_with_box("user-1").await;
        let id = id_of(&v);
        let (status, _, _) = h
            .call(Method::POST, &format!("/v1/customers/{id}/purge"), Some(TOKEN), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fb.purges(), 1);
        assert!(h.rt.live_container_names().is_empty());
        // The site purge step can be retried after a failed removal.
        let h = harness_with(site_config());
        let (_, _, _, id) = provision_full(&h, "user-2").await;
        let path = format!("/v1/customers/{id}/purge");
        h.rt.fail_next_remove("nope");
        let (status, _, _) = h.call(Method::POST, &path, Some(TOKEN), None).await;
        assert_eq!(status, StatusCode::BAD_GATEWAY);
        let (status, _, _) = h.call(Method::POST, &path, Some(TOKEN), None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(h.rt.live_container_names().is_empty());
    }

    #[tokio::test]
    async fn status_reports_the_site_in_each_state() {
        let h = harness_with(site_config());
        let (_, _, v, id) = provision_full(&h, "user-1").await;
        assert_eq!(v["site"], json!({ "status": "starting" }));
        let path = format!("/v1/customers/{id}");
        let mut seen = Vec::new();
        for _ in 0..3 {
            let (_, st, _) = h.call(Method::GET, &path, Some(TOKEN), None).await;
            seen.push(st["site"]["status"].as_str().expect("site status").to_owned());
        }
        assert_eq!(seen, ["starting", "starting", "healthy"]);
        let handle = row_of(&h, &id).site_handle.expect("handle");
        h.rt.stop_and_remove(handle, false).await.expect("remove");
        let (_, st, _) = h.call(Method::GET, &path, Some(TOKEN), None).await;
        assert_eq!(st["site"], json!({ "status": "unhealthy" }));
        assert_eq!(row_of(&h, &id).site_status.as_deref(), Some("unhealthy"));
        // Without a site: absent.
        let off = harness();
        let (_, v) = off.provision_with_box("user-2").await;
        let (_, st, _) = off.call(Method::GET, &format!("/v1/customers/{}", id_of(&v)), Some(TOKEN), None).await;
        assert_eq!(st["site"], json!({ "status": "absent" }));
    }

    #[test]
    fn migration_two_is_additive_and_old_rows_have_no_site() {
        use md_core::migrations::{apply, Migration};
        md_core::migrations::check_additive(2, crate::store::MIGRATION_2).expect("additive");
        let conn = rusqlite::Connection::open_in_memory().expect("db");
        apply(&conn, &[Migration::new(1, MIGRATION_1)]).expect("m1");
        conn.execute(
            "INSERT INTO customers (id, customer_ref, status, container_name, volume_name, handle,
                proxy_port, proxy_username, proxy_password, mgmt_token, setup_code_used, created_at)
             VALUES ('o', 'r', 'healthy', 'c', 'v', NULL, 20000, 'u', 'p', 't', 1, 'now')",
            [],
        )
        .expect("old row");
        apply(&conn, &crate::store::migrations()).expect("m1+m2");
        let (name, tok, status): (Option<String>, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT site_container_name, site_token, site_status FROM customers WHERE id='o'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .expect("row");
        assert_eq!((name, tok, status), (None, None, None));
    }

    // ---- chunked response limit, boundary, default-config capacity ---------

    /// A hand-rolled HTTP/1.1 server answering every request with a chunked
    /// body of `total` bytes and no `Content-Length`; returns its URL and the
    /// number of body bytes it managed to write before the client went away.
    async fn spawn_chunked_site(total: usize) -> (String, Arc<AtomicUsize>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let written = Arc::new(AtomicUsize::new(0));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let w = written.clone();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else { return };
                let w = w.clone();
                tokio::spawn(async move {
                    let mut buf = Vec::new();
                    let mut tmp = [0u8; 1024];
                    while !buf.windows(4).any(|x| x == b"\r\n\r\n") {
                        match sock.read(&mut tmp).await {
                            Ok(0) | Err(_) => return,
                            Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        }
                    }
                    let head = "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ntransfer-encoding: chunked\r\n\r\n";
                    if sock.write_all(head.as_bytes()).await.is_err() {
                        return;
                    }
                    let mut left = total;
                    while left > 0 {
                        let n = left.min(64 * 1024);
                        let mut frame = format!("{n:x}\r\n").into_bytes();
                        frame.extend(std::iter::repeat_n(b'x', n));
                        frame.extend_from_slice(b"\r\n");
                        if sock.write_all(&frame).await.is_err() {
                            return;
                        }
                        w.fetch_add(n, Ordering::SeqCst);
                        left -= n;
                    }
                    let _ = sock.write_all(b"0\r\n\r\n").await;
                });
            }
        });
        (format!("http://{addr}"), written)
    }

    async fn chunked_customer(h: &Harness, total: usize) -> (String, Arc<AtomicUsize>) {
        let (url, written) = spawn_chunked_site(total).await;
        h.rt.push_mgmt_base_url("http://127.0.0.1:1");
        h.rt.push_mgmt_base_url(&url);
        let (status, v) = h.provision("user-1").await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        (id_of(&v), written)
    }

    #[tokio::test]
    async fn chunked_site_response_is_cut_at_the_cap_without_buffering_it_all() {
        const CAP: usize = 2 * 1024 * 1024;
        let h = harness_with(site_config());
        let (id, written) = chunked_customer(&h, 256 * 1024 * 1024).await;
        let a = site_call(&h, &id, Method::GET, "/", None, "").await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_response_too_large");
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let w = written.load(Ordering::SeqCst);
        assert!(w > CAP, "the site did send past the cap ({w})");
        assert!(w < 128 * 1024 * 1024, "hosting stopped reading near the cap, site wrote {w}");
    }

    #[tokio::test]
    async fn chunked_site_response_exactly_at_the_cap_passes_and_one_more_byte_fails() {
        const CAP: usize = 2 * 1024 * 1024;
        let h = harness_with(site_config());
        let (id, _) = chunked_customer(&h, CAP).await;
        let a = site_call(&h, &id, Method::GET, "/", None, "").await;
        assert_eq!(a.status, StatusCode::OK);
        assert_eq!(a.bytes.len(), CAP);
        let h = harness_with(site_config());
        let (id, _) = chunked_customer(&h, CAP + 1).await;
        let a = site_call(&h, &id, Method::GET, "/", None, "").await;
        assert_eq!(a.status, StatusCode::BAD_GATEWAY);
        assert_eq!(a.json()["error"], "site_response_too_large");
    }

    #[tokio::test]
    async fn default_config_exhausted_range_is_503_no_ports_while_capacity_says_full() {
        let h = harness_with(Config {
            proxy_port_range: (20000, 20001),
            ..site_config()
        });
        h.provision("user-1").await;
        assert_eq!(capacity(&h).await["state"], "warn");
        h.provision("user-2").await;
        assert_eq!(capacity(&h).await, json!({ "customers": 2, "max": 2, "warn": 1, "state": "full" }));
        let (status, v) = h.provision("user-3").await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
        assert_eq!(v["error"], "no_ports");
        assert_eq!(h.rt.specs().len(), 4);
    }

    #[tokio::test]
    async fn warn_threshold_is_logged_in_the_default_configuration_too() {
        let buf = log_buf();
        // Defaults: max = range size = 5, warn = 80 % = 4; no MD_MAX_CUSTOMERS.
        let h = harness_with(Config {
            proxy_port_range: (21000, 21004),
            ..site_config()
        });
        assert!(h.state.cfg.max_customers.is_none() && h.state.cfg.warn_customers.is_none());
        for i in 1..=4 {
            let (status, _) = h.provision(&format!("user-{i}")).await;
            assert_eq!(status, StatusCode::CREATED);
        }
        let log = String::from_utf8_lossy(&buf.0.lock().expect("log")).into_owned();
        assert!(
            log.lines().any(|l| l.contains("WARN")
                && l.contains("customer capacity warning threshold reached")
                && l.contains("customers=4")
                && l.contains("warn=4")
                && l.contains("max=5")),
            "no warn line in {log}"
        );
    }
}
