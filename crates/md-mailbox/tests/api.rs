//! HTTP-level tests of the I19 mailbox against `router(in_memory_state(..))`,
//! using real ML-DSA-65 / ML-KEM-768 envelopes from md-core. Each test cites
//! the ruling it exercises (R67 tokens, R27 signatures, R68/Q105 setup codes).

use axum::body::{to_bytes, Body};
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use md_core::identity::BoxIdentity;
use md_core::pq::{KemPublicKey, SignatureBlock, SigningKey, VerifyingKey};
use md_core::reauth;
use md_core::time::{now, to_rfc3339};
use md_core::{Envelope, MessageType, Sender, MAX_ENVELOPE_BYTES};
use md_mailbox::{in_memory_state, router, AppState, Config};
use serde_json::{json, Value};
use tower::ServiceExt as _;

const L1_TOKEN: &str = "test-layer1-token";
const ADMIN_TOKEN: &str = "test-admin-token";
const PSEUDONYM: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn config() -> Config {
    Config {
        setup_codes: vec!["code-a".into(), "code-b".into(), "one-shot".into()],
        layer1_token: L1_TOKEN.into(),
        admin_token: ADMIN_TOKEN.into(),
        ..Config::default()
    }
}

struct App {
    state: AppState,
    router: Router,
}

impl App {
    fn new(cfg: Config) -> Self {
        let state = in_memory_state(&cfg);
        Self { router: router(state.clone()), state }
    }

    async fn call(&self, method: Method, uri: &str, token: Option<&str>, body: Option<Vec<u8>>) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(b)),
            None => req.body(Body::empty()),
        }
        .expect("request");
        let resp = self.router.clone().oneshot(req).await.expect("response");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        let value = if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into())) };
        (status, value)
    }

    async fn json(&self, method: Method, uri: &str, token: Option<&str>, body: &Value) -> (StatusCode, Value) {
        self.call(method, uri, token, Some(serde_json::to_vec(body).expect("json"))).await
    }
}

/// A registered box: identity, mailbox, token and Layer-1's public keys.
struct RegisteredBox {
    id: BoxIdentity,
    mailbox_id: String,
    token: String,
    layer1_kem: KemPublicKey,
    layer1_sig: VerifyingKey,
}

async fn setup(app: &App, code: &str) -> (StatusCode, Value, BoxIdentity) {
    let id = BoxIdentity::generate().expect("identity");
    let body = json!({
        "setup_code": code,
        "box_sig_pubkey": id.verifying_key().to_base64(),
        "box_kem_pubkey": id.kem_public_key().to_base64(),
    });
    let (status, v) = app.json(Method::POST, "/v1/mailboxes/setup", None, &body).await;
    (status, v, id)
}

async fn register(app: &App, code: &str) -> RegisteredBox {
    let (status, v, id) = setup(app, code).await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    RegisteredBox {
        id,
        mailbox_id: v["mailbox_id"].as_str().expect("mailbox_id").to_string(),
        token: v["token"].as_str().expect("token").to_string(),
        layer1_kem: KemPublicKey::from_base64(v["layer1_kem_pubkey"].as_str().expect("kem")).expect("kem key"),
        layer1_sig: VerifyingKey::from_base64(v["layer1_sig_pubkey"].as_str().expect("sig")).expect("sig key"),
    }
}

fn agent_message() -> Value {
    json!({ "pseudonym": PSEUDONYM, "product_ref": "privacy-education", "body": { "question": "what can a tracker see?" } })
}

impl RegisteredBox {
    /// A valid box → Layer-1 `agent.message` envelope signed with this box's key.
    fn envelope(&self) -> Envelope {
        self.envelope_signed_by(&self.id.sig)
    }

    fn envelope_signed_by(&self, key: &SigningKey) -> Envelope {
        Envelope::build(&self.mailbox_id, MessageType::AgentMessage, Sender::Box, &agent_message(), &self.layer1_kem, key).expect("envelope")
    }

    fn drop_uri(&self) -> String {
        format!("/v1/mailboxes/{}/drop", self.mailbox_id)
    }

    async fn drop(&self, app: &App, env: &Envelope) -> (StatusCode, Value) {
        self.drop_with(app, env, &self.token).await
    }

    async fn drop_with(&self, app: &App, env: &Envelope, token: &str) -> (StatusCode, Value) {
        app.json(Method::POST, &self.drop_uri(), Some(token), &env.to_value().expect("value")).await
    }
}

impl RegisteredBox {
    fn reauth_uri(&self) -> String {
        format!("/v1/mailboxes/{}/reauth", self.mailbox_id)
    }

    /// A re-authentication body for this mailbox signed by `key` (the box's
    /// own key for a valid one) at `signed_at` with `nonce`.
    fn reauth_body(&self, key: &SigningKey, signed_at: &str, nonce: &str) -> Value {
        let sig = SignatureBlock::sign(key, &reauth::signing_bytes(&self.mailbox_id, nonce, signed_at)).expect("sign");
        json!({ "signed_at": signed_at, "nonce": nonce, "signature": sig })
    }

    /// A valid body: own key, now, fresh nonce.
    fn valid_reauth_body(&self) -> Value {
        self.reauth_body(&self.id.sig, &to_rfc3339(&now()), &reauth::fresh_nonce().expect("nonce"))
    }

    async fn reauth(&self, app: &App, body: &Value) -> (StatusCode, Value) {
        app.json(Method::POST, &self.reauth_uri(), None, body).await
    }
}

/// A `service.reply` from Layer-1 to `b`, signed with the state's Layer-1 key.
fn layer1_reply(app: &App, b: &RegisteredBox) -> Envelope {
    let payload = json!({ "transaction_id": uuid::Uuid::new_v4().to_string(), "body": { "answer": "only metadata" } });
    Envelope::build(&b.mailbox_id, MessageType::ServiceReply, Sender::Layer1, &payload, &b.id.kem_public_key(), &app.state.layer1_keys().sig).expect("reply")
}

async fn layer1_pending(app: &App) -> Vec<Value> {
    let (status, v) = app.call(Method::GET, "/v1/layer1/pickup?limit=100", Some(L1_TOKEN), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v["messages"].as_array().expect("messages").clone()
}

// ---------------------------------------------------------------------------
// Health and setup (R68 / Q105 stand-in A-4)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn healthz_reports_service_and_version() {
    let app = App::new(config());
    let (status, v) = app.call(Method::GET, "/healthz", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v, json!({ "status": "ok", "service": "md-mailbox", "version": md_core::VERSION }));
}

#[tokio::test]
async fn setup_once_returns_201_with_token_and_layer1_keys() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    assert!(b.mailbox_id.starts_with("mbx_"));
    uuid::Uuid::parse_str(&b.mailbox_id[4..]).expect("uuid");
    assert_eq!(b.layer1_sig, app.state.layer1_keys().verifying_key());
    assert_eq!(b.layer1_kem, app.state.layer1_keys().kem_public_key());
    assert!(!b.token.is_empty());
}

#[tokio::test]
async fn setup_code_is_consumed_once_second_use_409() {
    let app = App::new(config());
    let (first, _, _) = setup(&app, "one-shot").await;
    assert_eq!(first, StatusCode::CREATED);
    let (second, v, _) = setup(&app, "one-shot").await;
    assert_eq!(second, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["error"], "setup_code_unusable");
}

#[tokio::test]
async fn setup_unknown_code_409_and_bad_key_400() {
    let app = App::new(config());
    let (status, v, _) = setup(&app, "never-configured").await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let (status, v) = app
        .json(Method::POST, "/v1/mailboxes/setup", None, &json!({ "setup_code": "code-a", "box_sig_pubkey": "AQID", "box_kem_pubkey": "AQID" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "invalid_key");
    // The bad attempt did not consume the code.
    let (status, _, _) = setup(&app, "code-a").await;
    assert_eq!(status, StatusCode::CREATED);
}

// ---------------------------------------------------------------------------
// Setup-code allocation (R116; adminToken; A-4)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn admin_allocates_a_setup_code_that_sets_up_once_then_409() {
    let app = App::new(config());
    let (status, v) = app.call(Method::POST, "/v1/admin/setup-codes", Some(ADMIN_TOKEN), None).await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    assert_eq!(v.as_object().map(|o| o.len()), Some(1), "exactly setup_code");
    let code = v["setup_code"].as_str().expect("setup_code").to_string();
    assert_eq!(code.len(), 22, "16 random bytes, base64url, no padding");
    assert!(code.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
    // Every allocation is a fresh code.
    let (_, again) = app.call(Method::POST, "/v1/admin/setup-codes", Some(ADMIN_TOKEN), None).await;
    assert_ne!(again["setup_code"], v["setup_code"]);
    // The allocated code registers a box exactly once.
    let b = register(&app, &code).await;
    assert!(b.mailbox_id.starts_with("mbx_"));
    let (status, v, _) = setup(&app, &code).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["error"], "setup_code_unusable");
    // The registered box works like any other.
    let (status, _) = b.drop(&app, &b.envelope()).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn admin_route_refuses_wrong_missing_box_or_layer1_tokens_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    for token in [None, Some("wrong"), Some(L1_TOKEN), Some(a.token.as_str()), Some("")] {
        let (status, v) = app.call(Method::POST, "/v1/admin/setup-codes", token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "admin with {token:?}: {v}");
        assert!(v.get("setup_code").is_none());
    }
    // The admin token opens nothing else.
    let (status, _) = app.call(Method::GET, "/v1/layer1/pickup", Some(ADMIN_TOKEN), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = app.call(Method::POST, "/v1/tokens/rotate", Some(ADMIN_TOKEN), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // An empty MD_ADMIN_TOKEN closes the route entirely.
    let closed = App::new(Config { admin_token: String::new(), ..config() });
    for token in [Some(""), Some(ADMIN_TOKEN), None] {
        let (status, _) = closed.call(Method::POST, "/v1/admin/setup-codes", token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "closed admin side with {token:?}");
    }
}

// ---------------------------------------------------------------------------
// Drop (R27 signatures, R67 tokens, idempotency, 413 bound)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn drop_valid_envelope_202_with_receipt_and_layer1_can_pick_it_up() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    let env = b.envelope();
    let (status, v) = b.drop(&app, &env).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    let receipt = v["receipt_id"].as_str().expect("receipt_id");
    let pending = layer1_pending(&app).await;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["receipt_id"], receipt);
    assert_eq!(pending[0]["envelope"], env.to_value().expect("value"));
    // The mailbox stored the envelope verbatim: Layer-1 can verify and open it.
    let picked: Envelope = serde_json::from_value(pending[0]["envelope"].clone()).expect("envelope");
    picked.verify(&b.id.verifying_key()).expect("verify");
    assert_eq!(picked.open_payload(&app.state.layer1_keys().kem).expect("open"), agent_message());
}

#[tokio::test]
async fn drop_replay_returns_200_with_the_original_receipt_and_stores_nothing() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    let env = b.envelope();
    let (s1, v1) = b.drop(&app, &env).await;
    assert_eq!(s1, StatusCode::ACCEPTED);
    let (s2, v2) = b.drop(&app, &env).await;
    assert_eq!(s2, StatusCode::OK, "{v2}");
    assert_eq!(v1["receipt_id"], v2["receipt_id"]);
    assert_eq!(layer1_pending(&app).await.len(), 1);
    let count = md_mailbox::store::message_count(&app.state.db().expect("db"), &b.mailbox_id).expect("count");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn drop_signed_with_a_different_key_401_and_nothing_stored() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    let other = SigningKey::generate().expect("key");
    let (status, v) = b.drop(&app, &b.envelope_signed_by(&other)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "bad_signature");
    assert!(layer1_pending(&app).await.is_empty());
}

#[tokio::test]
async fn drop_altered_after_signing_401() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    let mut env = b.envelope();
    env.sent_at = "2026-11-12T00:00:00.000Z".into();
    let (status, v) = b.drop(&app, &env).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
}

#[tokio::test]
async fn drop_oversize_413_and_exactly_at_bound_accepted() {
    let app = App::new(config());
    let b = register(&app, "code-a").await;
    let env = serde_json::to_vec(&b.envelope()).expect("json");
    assert!(env.len() < MAX_ENVELOPE_BYTES);
    // Trailing whitespace keeps the JSON valid, so only the size changes.
    let mut over = env.clone();
    over.resize(MAX_ENVELOPE_BYTES + 1, b' ');
    let (status, v) = app.call(Method::POST, &b.drop_uri(), Some(&b.token), Some(over)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{v}");
    assert_eq!(v["error"], "envelope_too_large");
    let mut at = env;
    at.resize(MAX_ENVELOPE_BYTES, b' ');
    let (status, v) = app.call(Method::POST, &b.drop_uri(), Some(&b.token), Some(at)).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    // Far over the bound (beyond axum's body cap) is still 413.
    let huge = vec![b' '; 3 * 1024 * 1024];
    let (status, _) = app.call(Method::POST, &b.drop_uri(), Some(&b.token), Some(huge)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn drop_schema_invalid_400_path_mismatch_400_wrong_sender_400() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let b = register(&app, "code-b").await;
    // Not JSON / not the closed schema.
    let (status, v) = app.call(Method::POST, &a.drop_uri(), Some(&a.token), Some(b"not json".to_vec())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    let mut extra = a.envelope().to_value().expect("value");
    extra["extra"] = json!(1);
    let (status, v) = app.json(Method::POST, &a.drop_uri(), Some(&a.token), &extra).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "invalid_envelope");
    // Envelope addressed to b, dropped on a's path with a's token.
    let (status, v) = app.json(Method::POST, &a.drop_uri(), Some(&a.token), &b.envelope().to_value().expect("value")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "mailbox_mismatch");
    // A box claiming to be layer1 (signed with its own key).
    let reply = json!({ "transaction_id": uuid::Uuid::new_v4().to_string(), "body": {} });
    let env = Envelope::build(&a.mailbox_id, MessageType::ServiceReply, Sender::Layer1, &reply, &a.layer1_kem, &a.id.sig).expect("env");
    let (status, v) = a.drop(&app, &env).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "wrong_sender");
    // sender box but a layer1-only message type.
    let env = Envelope::build(&a.mailbox_id, MessageType::ServiceReply, Sender::Box, &reply, &a.layer1_kem, &a.id.sig).expect("env");
    let (status, v) = a.drop(&app, &env).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "wrong_sender");
    assert!(layer1_pending(&app).await.is_empty());
}

// ---------------------------------------------------------------------------
// Tokens (R67)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn token_for_another_mailbox_403() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let b = register(&app, "code-b").await;
    let (status, v) = a.drop_with(&app, &a.envelope(), &b.token).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
    assert_eq!(v["error"], "wrong_mailbox");
    let uri = format!("/v1/mailboxes/{}/pickup", a.mailbox_id);
    let (status, _) = app.call(Method::GET, &uri, Some(&b.token), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn unknown_missing_or_layer1_token_on_box_route_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let env = a.envelope();
    let (status, v) = a.drop_with(&app, &env, "not-a-token").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "unknown_token");
    let (status, v) = app.json(Method::POST, &a.drop_uri(), None, &env.to_value().expect("value")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "missing_token");
    // The service token is not a box token.
    let (status, _) = a.drop_with(&app, &env, L1_TOKEN).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = app.call(Method::POST, "/v1/tokens/rotate", Some("nope"), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn expired_token_401() {
    let app = App::new(Config { token_ttl_secs: 0, ..config() });
    let a = register(&app, "code-a").await;
    let (status, v) = a.drop(&app, &a.envelope()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "expired_token");
    // Rotation with an expired token is refused too: the box recovers by
    // re-authenticating with its registered key (R67, R68), never by
    // setting up again (the setup code is gone).
    let (status, _) = app.call(Method::POST, "/v1/tokens/rotate", Some(&a.token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, v) = a.reauth(&app, &a.valid_reauth_body()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_ne!(v["token"].as_str().expect("token"), a.token);
    assert!(v["token_expires_at"].is_string());
}

// ---------------------------------------------------------------------------
// Re-authentication (R67, R68)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn reauth_happy_path_issues_a_working_token_and_kills_the_old_ones() {
    // grace 0: a superseded token is refused at once, so "old tokens dead" is observable.
    let app = App::new(Config { token_grace_secs: 0, ..config() });
    let a = register(&app, "code-a").await;
    let (status, v) = app.call(Method::POST, "/v1/tokens/rotate", Some(&a.token), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let rotated = v["token"].as_str().expect("token").to_string();
    let (status, v) = a.reauth(&app, &a.valid_reauth_body()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let fresh = v["token"].as_str().expect("token").to_string();
    assert_ne!(fresh, a.token);
    assert_ne!(fresh, rotated);
    assert_eq!(v.as_object().expect("obj").len(), 2, "exactly token and token_expires_at");
    let (status, v) = a.drop_with(&app, &a.envelope(), &fresh).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    for old in [&a.token, &rotated] {
        let (status, v) = a.drop_with(&app, &a.envelope(), old).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
        assert_eq!(v["error"], "expired_token", "every earlier token is superseded");
    }
    // The fresh token rotates like any other.
    let (status, _) = app.call(Method::POST, "/v1/tokens/rotate", Some(&fresh), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn reauth_replayed_nonce_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let body = a.valid_reauth_body();
    let (status, v) = a.reauth(&app, &body).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let first = v["token"].as_str().expect("token").to_string();
    let (status, v) = a.reauth(&app, &body).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "reauth_refused");
    // The replay changed nothing: the first token still works and a fresh nonce is accepted.
    let (status, _) = a.drop_with(&app, &a.envelope(), &first).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let (status, _) = a.reauth(&app, &a.valid_reauth_body()).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn reauth_stale_signed_at_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    for skew in [-(reauth::MAX_SKEW_SECS + 1), reauth::MAX_SKEW_SECS + 1] {
        let at = to_rfc3339(&(now() + chrono::Duration::seconds(skew)));
        let (status, v) = a.reauth(&app, &a.reauth_body(&a.id.sig, &at, &reauth::fresh_nonce().expect("nonce"))).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "skew {skew}: {v}");
        assert_eq!(v["error"], "reauth_refused");
    }
    let (status, v) = a.reauth(&app, &a.reauth_body(&a.id.sig, "yesterday", &reauth::fresh_nonce().expect("nonce"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    // Inside the window it is fine.
    let at = to_rfc3339(&(now() - chrono::Duration::seconds(reauth::MAX_SKEW_SECS - 5)));
    let (status, v) = a.reauth(&app, &a.reauth_body(&a.id.sig, &at, &reauth::fresh_nonce().expect("nonce"))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

#[tokio::test]
async fn reauth_foreign_key_wrong_mailbox_bad_nonce_or_unknown_mailbox_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let b = register(&app, "code-b").await;
    let at = to_rfc3339(&now());
    // A key the mailbox never registered.
    let other = SigningKey::generate().expect("key");
    let (status, v) = a.reauth(&app, &a.reauth_body(&other, &at, &reauth::fresh_nonce().expect("nonce"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "reauth_refused");
    // B's key on A's mailbox (a registered key, the wrong box).
    let (status, v) = a.reauth(&app, &a.reauth_body(&b.id.sig, &at, &reauth::fresh_nonce().expect("nonce"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    // A valid claim for A presented on B's path (the mailbox_id is signed).
    let claim_for_a = a.valid_reauth_body();
    let (status, v) = app.json(Method::POST, &b.reauth_uri(), None, &claim_for_a).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    // Malformed nonce (4 bytes) and a tampered signature.
    let (status, v) = a.reauth(&app, &a.reauth_body(&a.id.sig, &at, "AQIDBA==")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    let mut tampered = a.valid_reauth_body();
    tampered["nonce"] = Value::String(reauth::fresh_nonce().expect("nonce"));
    let (status, v) = a.reauth(&app, &tampered).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    // Unknown mailbox and a body that is not the contract.
    let (status, v) = app
        .json(Method::POST, "/v1/mailboxes/mbx_00000000-0000-4000-8000-000000000000/reauth", None, &a.valid_reauth_body())
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    let (status, v) = app.json(Method::POST, &a.reauth_uri(), None, &json!({ "nonce": "x" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    // None of that touched A's token.
    let (status, _) = a.drop(&app, &a.envelope()).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn rotate_issues_new_token_and_old_one_survives_the_grace_period() {
    let app = App::new(config()); // grace 60 s
    let a = register(&app, "code-a").await;
    let (status, v) = app.call(Method::POST, "/v1/tokens/rotate", Some(&a.token), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let new_token = v["token"].as_str().expect("token").to_string();
    assert_ne!(new_token, a.token);
    assert!(v["token_expires_at"].is_string());
    let (status, _) = a.drop_with(&app, &a.envelope(), &new_token).await;
    assert_eq!(status, StatusCode::ACCEPTED, "new token works");
    let (status, _) = a.drop_with(&app, &a.envelope(), &a.token).await;
    assert_eq!(status, StatusCode::ACCEPTED, "previous token still valid inside grace");
    // The new token is bound to the same mailbox.
    let (status, _) = app.call(Method::POST, "/v1/tokens/rotate", Some(&new_token), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn rotated_out_token_is_refused_once_the_grace_period_is_over() {
    let app = App::new(Config { token_grace_secs: 0, ..config() });
    let a = register(&app, "code-a").await;
    let (status, v) = app.call(Method::POST, "/v1/tokens/rotate", Some(&a.token), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let new_token = v["token"].as_str().expect("token").to_string();
    let (status, v) = a.drop_with(&app, &a.envelope(), &a.token).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "expired_token");
    let (status, _) = a.drop_with(&app, &a.envelope(), &new_token).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

// ---------------------------------------------------------------------------
// Layer-1 side
// ---------------------------------------------------------------------------

#[tokio::test]
async fn layer1_pickup_and_ack_round_trip_across_mailboxes_with_limit() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let b = register(&app, "code-b").await;
    let (_, r1) = a.drop(&app, &a.envelope()).await;
    let (_, r2) = b.drop(&app, &b.envelope()).await;
    let (_, r3) = a.drop(&app, &a.envelope()).await;
    let (status, v) = app.call(Method::GET, "/v1/layer1/pickup?limit=2", Some(L1_TOKEN), None).await;
    assert_eq!(status, StatusCode::OK);
    let page = v["messages"].as_array().expect("messages");
    assert_eq!(page.len(), 2);
    assert_eq!(page[0]["receipt_id"], r1["receipt_id"]);
    assert_eq!(page[1]["receipt_id"], r2["receipt_id"]);
    let (status, v) = app
        .json(Method::POST, "/v1/layer1/ack", Some(L1_TOKEN), &json!({ "receipt_ids": [r1["receipt_id"], r2["receipt_id"], "unknown"] }))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["acked"], 2);
    let pending = layer1_pending(&app).await;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["receipt_id"], r3["receipt_id"]);
    // Ack is idempotent.
    let (_, v) = app.json(Method::POST, "/v1/layer1/ack", Some(L1_TOKEN), &json!({ "receipt_ids": [r1["receipt_id"]] })).await;
    assert_eq!(v["acked"], 0);
}

#[tokio::test]
async fn layer1_drop_reaches_box_pickup_and_box_ack_clears_it() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let b = register(&app, "code-b").await;
    let reply = layer1_reply(&app, &a);
    let uri = format!("/v1/layer1/drop/{}", a.mailbox_id);
    let (status, v) = app.json(Method::POST, &uri, Some(L1_TOKEN), &reply.to_value().expect("value")).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    let receipt = v["receipt_id"].as_str().expect("receipt").to_string();
    // Replay → 200, same receipt.
    let (status, v) = app.json(Method::POST, &uri, Some(L1_TOKEN), &reply.to_value().expect("value")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["receipt_id"], receipt);
    // Only a's box sees it; b's pickup is empty; layer1's pickup does not list it.
    let pickup_a = format!("/v1/mailboxes/{}/pickup", a.mailbox_id);
    let (status, v) = app.call(Method::GET, &pickup_a, Some(&a.token), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let msgs = v["messages"].as_array().expect("messages");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["receipt_id"], receipt);
    let picked: Envelope = serde_json::from_value(msgs[0]["envelope"].clone()).expect("envelope");
    picked.verify(&a.layer1_sig).expect("verify with layer1 key");
    assert_eq!(picked.open_payload(&a.id.kem).expect("open")["body"]["answer"], "only metadata");
    let pickup_b = format!("/v1/mailboxes/{}/pickup", b.mailbox_id);
    let (_, v) = app.call(Method::GET, &pickup_b, Some(&b.token), None).await;
    assert!(v["messages"].as_array().expect("messages").is_empty());
    assert!(layer1_pending(&app).await.is_empty());
    // b cannot ack a's receipt; a can, once.
    let ack_b = format!("/v1/mailboxes/{}/ack", b.mailbox_id);
    let (_, v) = app.json(Method::POST, &ack_b, Some(&b.token), &json!({ "receipt_ids": [receipt] })).await;
    assert_eq!(v["acked"], 0);
    let ack_a = format!("/v1/mailboxes/{}/ack", a.mailbox_id);
    let (status, v) = app.json(Method::POST, &ack_a, Some(&a.token), &json!({ "receipt_ids": [receipt] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["acked"], 1);
    let (_, v) = app.call(Method::GET, &pickup_a, Some(&a.token), None).await;
    assert!(v["messages"].as_array().expect("messages").is_empty());
}

#[tokio::test]
async fn layer1_drop_signed_with_another_key_401_wrong_sender_400_unknown_mailbox_404() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let uri = format!("/v1/layer1/drop/{}", a.mailbox_id);
    let payload = json!({ "transaction_id": uuid::Uuid::new_v4().to_string(), "body": {} });
    let other = SigningKey::generate().expect("key");
    let forged = Envelope::build(&a.mailbox_id, MessageType::ServiceReply, Sender::Layer1, &payload, &a.id.kem_public_key(), &other).expect("env");
    let (status, v) = app.json(Method::POST, &uri, Some(L1_TOKEN), &forged.to_value().expect("value")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v}");
    assert_eq!(v["error"], "bad_signature");
    // Layer-1 signing a box-sent type / claiming sender box.
    let wrong = Envelope::build(&a.mailbox_id, MessageType::AgentMessage, Sender::Box, &agent_message(), &a.id.kem_public_key(), &app.state.layer1_keys().sig).expect("env");
    let (status, v) = app.json(Method::POST, &uri, Some(L1_TOKEN), &wrong.to_value().expect("value")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"], "wrong_sender");
    let (status, _) = app
        .json(Method::POST, "/v1/layer1/drop/mbx_00000000-0000-4000-8000-000000000000", Some(L1_TOKEN), &layer1_reply(&app, &a).to_value().expect("value"))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let pickup_a = format!("/v1/mailboxes/{}/pickup", a.mailbox_id);
    let (_, v) = app.call(Method::GET, &pickup_a, Some(&a.token), None).await;
    assert!(v["messages"].as_array().expect("messages").is_empty());
}

#[tokio::test]
async fn layer1_keys_endpoint_returns_registered_box_keys_or_404() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    let uri = format!("/v1/layer1/mailboxes/{}/keys", a.mailbox_id);
    let (status, v) = app.call(Method::GET, &uri, Some(L1_TOKEN), None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["box_sig_pubkey"], a.id.verifying_key().to_base64());
    assert_eq!(v["box_kem_pubkey"], a.id.kem_public_key().to_base64());
    assert_eq!(v.as_object().expect("obj").len(), 2);
    let (status, _) = app.call(Method::GET, "/v1/layer1/mailboxes/mbx_00000000-0000-4000-8000-000000000000/keys", Some(L1_TOKEN), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn layer1_routes_refuse_wrong_missing_or_box_tokens_401() {
    let app = App::new(config());
    let a = register(&app, "code-a").await;
    for token in [None, Some("wrong"), Some(a.token.as_str())] {
        let (status, _) = app.call(Method::GET, "/v1/layer1/pickup", token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "pickup with {token:?}");
        let (status, _) = app.json(Method::POST, "/v1/layer1/ack", token, &json!({ "receipt_ids": [] })).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "ack with {token:?}");
        let uri = format!("/v1/layer1/mailboxes/{}/keys", a.mailbox_id);
        let (status, _) = app.call(Method::GET, &uri, token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "keys with {token:?}");
    }
    // An empty configured layer1 token disables the layer1 side entirely.
    let disabled = App::new(Config { layer1_token: String::new(), ..config() });
    let (status, _) = disabled.call(Method::GET, "/v1/layer1/pickup", Some(""), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn in_memory_states_are_independent_deployments() {
    let one = App::new(config());
    let two = App::new(config());
    assert_ne!(one.state.layer1_keys().key_id(), two.state.layer1_keys().key_id());
    let a = register(&one, "code-a").await;
    // The same code is still fresh in the other deployment, and a's token is unknown there.
    let (status, _, _) = setup(&two, "code-a").await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = a.drop_with(&two, &a.envelope(), &a.token).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
