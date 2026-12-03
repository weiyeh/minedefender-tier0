//! Unit tests of `md-layer1` against the in-memory mailbox fake with real
//! `md_core` keys and envelopes (R27). Each test names the ruling it covers.

use crate::client::{ClientError, InMemoryMailboxClient};
use crate::dispatch::{process_envelope, Dispatched, Refusal};
use crate::http::{router, TransactionDetail, TransactionSummary};
use crate::poller::poll_once;
use crate::store::{MIGRATION_1, MIGRATION_2};
use crate::{in_memory_state, AppState, Config};
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use md_core::identity::BoxIdentity;
use md_core::messages::{AnchorRecord, Metric};
use md_core::pq::{self, SignatureBlock, SigningKey};
use md_core::{Envelope, MessageType, Sender};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

const MBX: &str = "mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7";
/// A second registered box (F4: pseudonym binding tests).
const MBX2: &str = "mbx_1b4e28ba-2fa1-4d3b-9c6e-0a1f5e3d2c7b";
/// A mailbox URL as reqwest would quote it in an error (F1 leak probe).
const FAKE_URL: &str = "http://127.0.0.1:8100/v1/layer1/drop/mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7";
const L1: &str = "layer1-test-token";
const L2: &str = "layer2-test-token";
const TS: &str = "2026-11-12T03:04:05.123Z";

struct Harness {
    state: AppState,
    fake: Arc<InMemoryMailboxClient>,
    boxid: BoxIdentity,
}

fn harness() -> Harness {
    let fake = Arc::new(InMemoryMailboxClient::new());
    let cfg = Config {
        layer1_token: L1.into(),
        layer2_token: L2.into(),
        ..Default::default()
    };
    let state = in_memory_state(cfg, fake.clone()).expect("state");
    let boxid = BoxIdentity::generate().expect("box identity");
    fake.register_box(MBX, boxid.verifying_key(), boxid.kem_public_key());
    Harness { state, fake, boxid }
}

impl Harness {
    fn pseudonym(&self) -> &str {
        &self.boxid.pseudonym_hex
    }

    /// A valid, box-signed envelope sealed to Layer-1.
    fn envelope(&self, t: MessageType, payload: &Value) -> Envelope {
        self.envelope_from(MBX, &self.boxid.sig, t, payload)
    }

    /// A valid envelope from `mailbox_id` signed by `signer` (another box).
    fn envelope_from(
        &self,
        mailbox_id: &str,
        signer: &SigningKey,
        t: MessageType,
        payload: &Value,
    ) -> Envelope {
        Envelope::build(
            mailbox_id,
            t,
            Sender::Box,
            payload,
            &self.state.keys.kem_public_key(),
            signer,
        )
        .expect("build")
    }

    /// Register a second box under [`MBX2`] with its own identity.
    fn second_box(&self) -> BoxIdentity {
        let other = BoxIdentity::generate().expect("box identity");
        self.fake
            .register_box(MBX2, other.verifying_key(), other.kem_public_key());
        other
    }

    /// An envelope built by hand (no payload validation) so a test can send
    /// a schema-invalid payload, a wrong sender or a foreign signature.
    fn raw_envelope(
        &self,
        t: MessageType,
        sender: Sender,
        payload: &Value,
        signer: &SigningKey,
    ) -> Envelope {
        let sealed = pq::seal(
            &self.state.keys.kem_public_key(),
            &md_core::canon::canonical_bytes(payload),
        )
        .expect("seal");
        let mut env = Envelope {
            envelope_version: 1,
            mailbox_id: MBX.to_owned(),
            message_type: t,
            idempotency_key: uuid::Uuid::new_v4().to_string(),
            sent_at: md_core::time::now_rfc3339(),
            sender,
            sealed_payload: sealed,
            signature: SignatureBlock {
                alg: String::new(),
                key_id: String::new(),
                sig: String::new(),
            },
        };
        env.signature =
            SignatureBlock::sign(signer, &env.signing_bytes().expect("bytes")).expect("sign");
        env
    }

    async fn process(&self, env: &Envelope) -> Result<Dispatched, Refusal> {
        process_envelope(&self.state, "rcpt_test", env).await
    }

    fn consent(&self, seq: u64, class: &str, egress: bool) -> Value {
        json!({
            "pseudonym": self.pseudonym(),
            "consent_seq": seq,
            "tier": 0,
            "switches": { class: { "egress": egress, "capture": false, "refine_and_sell": false } },
            "changed_at": TS
        })
    }

    fn anchor(&self, chain_length: u64, signer: &SigningKey) -> Value {
        let head = pq::sha3_256_hex(format!("head-{chain_length}").as_bytes());
        let rec = AnchorRecord::sign(signer, self.pseudonym(), chain_length, &head, TS)
            .expect("sign head");
        serde_json::to_value(rec).expect("value")
    }

    fn agent(&self, n: u32) -> Value {
        json!({ "pseudonym": self.pseudonym(), "product_ref": "connection-metadata", "body": { "n": n, "question": "hi" } })
    }

    fn feed(metrics: Vec<Metric>) -> Value {
        json!({ "window_start": TS, "window_end": TS, "metrics": metrics })
    }

    fn router(&self) -> Router {
        router(self.state.clone())
    }
}

async fn call(
    app: Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let req = match body {
        Some(v) => req
            .header("content-type", "application/json")
            .body(Body::from(v.to_string())),
        None => req.body(Body::empty()),
    }
    .expect("request");
    let resp = app.oneshot(req).await.expect("router answers");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json, text)
}

// ---- config / store ---------------------------------------------------------

#[test]
fn config_defaults_match_the_brief() {
    let c = Config::default();
    assert_eq!(c.bind, "0.0.0.0:8101");
    assert_eq!(c.data_dir, std::path::PathBuf::from("/data"));
    assert_eq!(c.mailbox_url, "http://mailbox:8100");
    assert_eq!(
        c.layer1_keys_path,
        std::path::PathBuf::from("/data/layer1_keys.json")
    );
    assert_eq!(c.poll_interval_ms, 1000);
    assert_eq!(c.pickup_limit, 100);
    assert_eq!(c.db_path(), std::path::PathBuf::from("/data/layer1.db"));
    assert!(c.layer1_token.is_empty() && c.layer2_token.is_empty());
}

#[test]
fn store_migration_is_additive_and_idempotent() {
    md_core::migrations::check_additive(1, MIGRATION_1).expect("additive");
    md_core::migrations::check_additive(2, MIGRATION_2).expect("additive");
    let s = crate::Store::open_in_memory().expect("store");
    assert!(s.counters().expect("counters").is_empty());
    assert!(s.refused(10).expect("refused").is_empty());
    assert!(s.binding("p").expect("binding").is_none());
    assert!(s.bind_pseudonym("p", "k", "m").expect("bind"));
    assert!(!s.bind_pseudonym("p", "k2", "m2").expect("bind again"), "first binding wins");
    assert_eq!(s.binding("p").expect("binding").map(|b| (b.key_id, b.mailbox_id)), Some(("k".into(), "m".into())));
}

// ---- consent projection (I15, R25) -------------------------------------------

#[tokio::test]
async fn consent_newer_is_applied_older_and_equal_are_ignored_and_recorded() {
    let h = harness();
    let p = h.pseudonym().to_owned();
    // seq 1 applied
    let d = h
        .process(&h.envelope(MessageType::ConsentUpdate, &h.consent(1, "echo.test", true)))
        .await
        .expect("applied");
    assert_eq!(
        d,
        Dispatched::ConsentApplied {
            pseudonym: p.clone(),
            consent_seq: 1
        }
    );
    // seq 5 applied
    h.process(&h.envelope(MessageType::ConsentUpdate, &h.consent(5, "echo.test", true)))
        .await
        .expect("applied");
    // seq 3 (older) ignored
    let r = h
        .process(&h.envelope(
            MessageType::ConsentUpdate,
            &h.consent(3, "echo.test", false),
        ))
        .await
        .expect_err("older ignored");
    assert!(r.reason.contains("consent_seq"), "{}", r.reason);
    assert!(!r.transient);
    // seq 5 (equal) ignored
    let r = h
        .process(&h.envelope(
            MessageType::ConsentUpdate,
            &h.consent(5, "echo.test", false),
        ))
        .await
        .expect_err("equal ignored");
    assert!(r.reason.contains("consent_seq"), "{}", r.reason);
    let row = h.state.store.consent(&p).expect("ok").expect("row");
    assert_eq!(row.consent_seq, 5);
    assert!(
        row.switches["echo.test"].egress,
        "the box's seq-5 state wins (R25)"
    );
    assert_eq!(
        h.state
            .store
            .counters()
            .expect("counters")
            .get("consent_ignored"),
        Some(&2)
    );
}

#[tokio::test]
async fn consent_with_refine_and_sell_fails_schema_and_is_never_projected() {
    let h = harness();
    let mut payload = h.consent(1, "echo.test", true);
    payload["switches"]["echo.test"]["refine_and_sell"] = json!(true);
    let env = h.raw_envelope(
        MessageType::ConsentUpdate,
        Sender::Box,
        &payload,
        &h.boxid.sig,
    );
    let r = h.process(&env).await.expect_err("refused");
    assert!(r.reason.starts_with("schema:"), "{}", r.reason);
    assert!(h.state.store.consent(h.pseudonym()).expect("ok").is_none());
}

// ---- anchor sink (I10, R46, R27) ---------------------------------------------

#[tokio::test]
async fn anchor_good_is_stored_longer_and_equal_are_stored() {
    let h = harness();
    let p = h.pseudonym().to_owned();
    let d = h
        .process(&h.envelope(MessageType::AnchorRecord, &h.anchor(10, &h.boxid.sig)))
        .await
        .expect("stored");
    assert_eq!(
        d,
        Dispatched::AnchorStored {
            pseudonym: p.clone(),
            chain_length: 10
        }
    );
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(13, &h.boxid.sig)))
        .await
        .expect("longer stored");
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(13, &h.boxid.sig)))
        .await
        .expect("equal is a re-anchor");
    let rows = h.state.store.anchors(&p).expect("rows");
    assert_eq!(
        rows.iter().map(|r| r.chain_length).collect::<Vec<_>>(),
        [10, 13, 13]
    );
    assert_eq!(rows[0].head_signature.alg, "ML-DSA-65");
    assert_eq!(rows[0].head_signature.key_id, h.boxid.key_id());
}

#[tokio::test]
async fn anchor_with_foreign_head_signature_is_refused() {
    let h = harness();
    let other = SigningKey::generate().expect("key");
    let r = h
        .process(&h.envelope(MessageType::AnchorRecord, &h.anchor(10, &other)))
        .await
        .expect_err("refused");
    assert!(r.reason.contains("head_signature"), "{}", r.reason);
    assert!(h
        .state
        .store
        .anchors(h.pseudonym())
        .expect("rows")
        .is_empty());
}

#[tokio::test]
async fn anchor_with_regressed_chain_length_is_refused() {
    let h = harness();
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(10, &h.boxid.sig)))
        .await
        .expect("stored");
    let r = h
        .process(&h.envelope(MessageType::AnchorRecord, &h.anchor(7, &h.boxid.sig)))
        .await
        .expect_err("refused");
    assert!(r.reason.contains("chain_length"), "{}", r.reason);
    let rows = h.state.store.anchors(h.pseudonym()).expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].chain_length, 10);
}

// ---- anonymous message service (I14, R24, R105, R106) --------------------------

#[tokio::test]
async fn two_agent_messages_get_two_fresh_customer_ids_unrelated_to_the_box() {
    let h = harness();
    let a = h
        .process(&h.envelope(MessageType::AgentMessage, &h.agent(1)))
        .await
        .expect("tx");
    let b = h
        .process(&h.envelope(MessageType::AgentMessage, &h.agent(2)))
        .await
        .expect("tx");
    let (
        Dispatched::TransactionCreated {
            transaction_id: ta,
            customer_id: ca,
        },
        Dispatched::TransactionCreated {
            transaction_id: tb,
            customer_id: cb,
        },
    ) = (a, b)
    else {
        panic!("expected transactions");
    };
    assert_ne!(ca, cb, "fresh customer_id per transaction (R105)");
    assert_ne!(ta, tb);
    for id in [&ca, &cb, &ta, &tb] {
        uuid::Uuid::parse_str(id).expect("uuid v4");
        assert_ne!(id.as_str(), MBX);
        assert!(!MBX.contains(id.as_str()));
        assert_ne!(id.as_str(), h.pseudonym());
    }
    let row = h
        .state
        .store
        .transaction_by_customer(&ca)
        .expect("ok")
        .expect("row");
    assert_eq!(
        row.mailbox_id, MBX,
        "the mapping lives only in the lookup table"
    );
    assert_eq!(row.body["n"], 1);
}

#[tokio::test]
async fn v2_responses_never_contain_mailbox_id_or_pseudonym() {
    let h = harness();
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(1)))
        .await
        .expect("tx");
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(2)))
        .await
        .expect("tx");
    // The view structs themselves (R24, R105).
    let rows = h.state.store.transactions(10).expect("rows");
    let summary = serde_json::to_string(
        &rows
            .iter()
            .map(TransactionSummary::from_row)
            .collect::<Vec<_>>(),
    )
    .expect("json");
    let detail = serde_json::to_string(&TransactionDetail::from_row(&rows[0])).expect("json");
    for text in [&summary, &detail] {
        assert!(!text.contains("mailbox_id"), "{text}");
        assert!(!text.contains("pseudonym"), "{text}");
        assert!(!text.contains(MBX), "{text}");
        assert!(!text.contains(h.pseudonym()), "{text}");
    }
    // Over HTTP.
    let (status, list, text) = call(h.router(), "GET", "/v2/transactions", Some(L2), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert!(
        !text.contains("mailbox_id")
            && !text.contains("pseudonym")
            && !text.contains(MBX)
            && !text.contains(h.pseudonym()),
        "{text}"
    );
    let first = &list[0];
    let keys: Vec<&String> = first.as_object().expect("obj").keys().collect();
    assert_eq!(
        keys,
        [
            "customer_id",
            "product_ref",
            "received_at",
            "transaction_id"
        ]
    );
    let cid = first["customer_id"].as_str().expect("cid");
    let (status, one, text) = call(
        h.router(),
        "GET",
        &format!("/v2/transactions/{cid}"),
        Some(L2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let keys: Vec<&String> = one.as_object().expect("obj").keys().collect();
    assert_eq!(
        keys,
        [
            "body",
            "customer_id",
            "product_ref",
            "received_at",
            "transaction_id"
        ]
    );
    assert!(
        !text.contains("mailbox_id") && !text.contains("pseudonym") && !text.contains(MBX),
        "{text}"
    );
    let (status, _, _) = call(
        h.router(),
        "GET",
        "/v2/transactions/cust_does_not_exist",
        Some(L2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // F1 (R24, R105): the error path. The mailbox client fails with a
    // transport error whose text quotes the mailbox URL (as reqwest's
    // Display does); the /v2 502 body must be a fixed string.
    h.fake.fail_next_drop_with(ClientError::Transport(format!(
        "error sending request for url ({FAKE_URL})"
    )));
    let (status, body, text) = call(
        h.router(),
        "POST",
        &format!("/v2/transactions/{cid}/reply"),
        Some(L2),
        Some(json!({ "body": { "answer": "hello" } })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{text}");
    assert_eq!(
        body,
        json!({ "error": "mailbox_unavailable", "message": "the mailbox service is unavailable" })
    );
    assert!(
        !text.contains("mbx_") && !text.contains(MBX) && !text.contains("http") && !text.contains(h.pseudonym()),
        "{text}"
    );
    // The same for a failing keys lookup (a permanent client error with a
    // URL in its text), which the poller records in the refused table.
    h.state.clear_key_cache();
    h.fake.enqueue(h.envelope(MessageType::AgentMessage, &h.agent(3)));
    h.fake.fail_next_keys_with(ClientError::Decode(format!(
        "expected value at line 1 for url ({FAKE_URL})"
    )));
    let s = poll_once(&h.state).await;
    assert_eq!((s.dispatched, s.refused, s.deferred), (0, 1, 0));
    let refused = h.state.store.refused(10).expect("refused");
    assert_eq!(refused.len(), 1);
    let stored = serde_json::to_string(&refused).expect("json");
    assert!(
        !stored.contains("mbx_") && !stored.contains("http") && !stored.contains(h.pseudonym()),
        "refused table leaks: {stored}"
    );
    assert!(refused[0].reason.starts_with("mailbox: "), "{}", refused[0].reason);
    // And a transport error on keys (transient, deferred) renders safely too.
    h.state.clear_key_cache();
    h.fake.fail_next_keys_with(ClientError::Transport(format!(
        "error sending request for url ({FAKE_URL})"
    )));
    h.fake.enqueue(h.envelope(MessageType::AgentMessage, &h.agent(4)));
    let r = process_envelope(&h.state, "rcpt_t", &h.envelope(MessageType::AgentMessage, &h.agent(5)))
        .await
        .expect_err("deferred");
    assert!(r.transient);
    assert!(!r.reason.contains("mbx_") && !r.reason.contains("http"), "{}", r.reason);
    let (_, body, text) = call(h.router(), "GET", "/internal/refused", Some(L1), None).await;
    assert_eq!(body.as_array().map(Vec::len), Some(1));
    assert!(!text.contains("mbx_") && !text.contains("http"), "{text}");
}

#[tokio::test]
async fn client_error_safe_reasons_never_quote_the_error_text() {
    for e in [
        ClientError::Transport(format!("boom for url ({FAKE_URL})")),
        ClientError::Status { status: 503, body: format!("down {FAKE_URL}") },
        ClientError::Decode(format!("bad json {FAKE_URL}")),
        ClientError::UnknownMailbox,
    ] {
        let r = e.safe_reason();
        assert!(!r.contains("mbx_") && !r.contains("http"), "{r}");
    }
    assert_eq!(ClientError::Status { status: 503, body: String::new() }.safe_reason(), "mailbox returned status 503");
    assert_eq!(ClientError::UnknownMailbox.safe_reason(), "unknown mailbox");
}

// ---- pseudonym binding (F4; R24, R27) ------------------------------------------------

#[tokio::test]
async fn pseudonym_is_bound_to_the_first_key_and_mailbox_that_used_it() {
    let h = harness();
    let p = h.pseudonym().to_owned();
    // Box A's first accepted message binds its pseudonym.
    h.process(&h.envelope(MessageType::ConsentUpdate, &h.consent(1, "echo.test", true)))
        .await
        .expect("applied");
    let b = h.state.store.binding(&p).expect("ok").expect("bound");
    assert_eq!(b.key_id, h.boxid.key_id());
    assert_eq!(b.mailbox_id, MBX);
    // Box B (its own registered key and mailbox) reuses A's pseudonym.
    let other = h.second_box();
    let consent = h.consent(9, "echo.test", false);
    let anchor = h.anchor(50, &other.sig);
    let agent = h.agent(1);
    for (t, payload) in [
        (MessageType::ConsentUpdate, &consent),
        (MessageType::AnchorRecord, &anchor),
        (MessageType::AgentMessage, &agent),
    ] {
        let r = h
            .process(&h.envelope_from(MBX2, &other.sig, t, payload))
            .await
            .expect_err("refused");
        assert!(!r.transient);
        assert!(r.reason.starts_with("pseudonym_bound_to_other_key"), "{t}: {}", r.reason);
        assert!(!r.reason.contains("mbx_"), "{}", r.reason);
    }
    // Nothing of B's got through: the projection, anchors and transactions are A's only.
    assert_eq!(h.state.store.consent(&p).expect("ok").expect("row").consent_seq, 1);
    assert!(h.state.store.anchors(&p).expect("rows").is_empty());
    assert!(h.state.store.transactions(10).expect("rows").is_empty());
    // A continues unhindered.
    h.process(&h.envelope(MessageType::ConsentUpdate, &h.consent(2, "echo.test", false)))
        .await
        .expect("applied");
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(3, &h.boxid.sig)))
        .await
        .expect("stored");
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(2)))
        .await
        .expect("tx");
    assert_eq!(h.state.store.consent(&p).expect("ok").expect("row").consent_seq, 2);
    // A refused binding is recorded (and acked) by the poller like any other refusal.
    h.fake.enqueue(h.envelope_from(MBX2, &other.sig, MessageType::AgentMessage, &agent));
    let s = poll_once(&h.state).await;
    assert_eq!((s.dispatched, s.refused, s.deferred), (0, 1, 0));
    assert_eq!(h.fake.pending(), 0);
    // B's own pseudonym binds to B.
    let own = json!({ "pseudonym": other.pseudonym_hex, "product_ref": "connection-metadata", "body": { "n": 1 } });
    h.process(&h.envelope_from(MBX2, &other.sig, MessageType::AgentMessage, &own))
        .await
        .expect("tx");
    let bb = h.state.store.binding(&other.pseudonym_hex).expect("ok").expect("bound");
    assert_eq!((bb.key_id.as_str(), bb.mailbox_id.as_str()), (other.key_id().as_str(), MBX2));
    // The operator view (layer1Token) shows the binding; /v2 shows nothing of it.
    let (status, body, _) = call(h.router(), "GET", &format!("/internal/bindings/{p}"), Some(L1), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["pseudonym"], p);
    assert_eq!(body["key_id"], h.boxid.key_id());
    assert_eq!(body["mailbox_id"], MBX);
    assert!(body["bound_at"].is_string());
    let (status, _, _) = call(h.router(), "GET", "/internal/bindings/unknown", Some(L1), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = call(h.router(), "GET", &format!("/internal/bindings/{p}"), Some(L2), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "the layer2 token does not open it");
    let (_, _, text) = call(h.router(), "GET", "/v2/transactions", Some(L2), None).await;
    assert!(!text.contains("key_id") && !text.contains("bound_at") && !text.contains(MBX2), "{text}");
}

#[tokio::test]
async fn reply_lands_in_the_box_mailbox_signed_by_layer1_and_sealed_to_the_box() {
    let h = harness();
    let Dispatched::TransactionCreated {
        transaction_id,
        customer_id,
    } = h
        .process(&h.envelope(MessageType::AgentMessage, &h.agent(1)))
        .await
        .expect("tx")
    else {
        panic!("expected transaction");
    };
    let (status, accepted, _) = call(
        h.router(),
        "POST",
        &format!("/v2/transactions/{customer_id}/reply"),
        Some(L2),
        Some(json!({ "body": { "answer": "hello box" } })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(accepted["transaction_id"], transaction_id);
    let dropped = h.fake.to_box(MBX);
    assert_eq!(dropped.len(), 1);
    let env = &dropped[0];
    assert_eq!(env.sender, Sender::Layer1);
    assert_eq!(env.message_type, MessageType::ServiceReply);
    assert_eq!(env.mailbox_id, MBX);
    env.verify(&h.state.keys.verifying_key())
        .expect("signed with Layer-1's key (R27, R106)");
    assert!(env.verify(&h.boxid.verifying_key()).is_err());
    let payload = env
        .open_payload(&h.boxid.kem)
        .expect("sealed to the box's KEM key");
    assert_eq!(payload["transaction_id"], transaction_id);
    assert_eq!(payload["body"]["answer"], "hello box");
    let keys: Vec<&String> = payload.as_object().expect("obj").keys().collect();
    assert_eq!(
        keys,
        ["body", "transaction_id"],
        "the reply carries no customer_id (R105)"
    );
}

#[tokio::test]
async fn reply_to_unknown_customer_is_404_and_bad_bodies_are_refused() {
    let h = harness();
    let (status, _, _) = call(
        h.router(),
        "POST",
        "/v2/transactions/cust_does_not_exist/reply",
        Some(L2),
        Some(json!({ "body": { "answer": "nobody" } })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(h.fake.to_box(MBX).is_empty());
    let Dispatched::TransactionCreated { customer_id, .. } = h
        .process(&h.envelope(MessageType::AgentMessage, &h.agent(1)))
        .await
        .expect("tx")
    else {
        panic!("expected transaction");
    };
    let path = format!("/v2/transactions/{customer_id}/reply");
    let (status, _, _) = call(
        h.router(),
        "POST",
        &path,
        Some(L2),
        Some(json!({ "nope": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let big = "x".repeat(md_core::messages::MAX_BODY_BYTES + 1);
    let (status, _, _) = call(
        h.router(),
        "POST",
        &path,
        Some(L2),
        Some(json!({ "body": big })),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(h.fake.to_box(MBX).is_empty());
}

// ---- telemetry (I8, R24, R43) ---------------------------------------------------

#[tokio::test]
async fn telemetry_aggregate_feed_is_accepted() {
    let h = harness();
    let feed = Harness::feed(vec![
        Metric::per_class("connections_total", "echo.test", 12.0),
        Metric::aggregate("bytes_total", 4096.0),
        Metric::per_class("egress_refused_total", "echo.test", 3.0),
    ]);
    let d = h
        .process(&h.envelope(MessageType::TelemetryFeed, &feed))
        .await
        .expect("accepted");
    assert_eq!(d, Dispatched::TelemetryStored { metrics: 3 });
    let rows = h
        .state
        .store
        .metrics(Some("connections_total"), 10)
        .expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]
            .labels
            .as_ref()
            .and_then(|l| l.class.clone())
            .as_deref(),
        Some("echo.test")
    );
    assert_eq!(
        h.state
            .store
            .metrics(Some("bytes_total"), 10)
            .expect("rows")
            .len(),
        1
    );
    assert_eq!(h.state.store.metrics(None, 10).expect("rows").len(), 3);
    assert!(h.state.store.refused(10).expect("refused").is_empty());
}

#[tokio::test]
async fn telemetry_feed_with_local_only_metric_is_refused_whole() {
    let h = harness();
    let mut local = Metric::aggregate("device_uptime_secs", 3600.0);
    local.privacy_class = md_core::messages::PrivacyClass::PerDeviceLocalOnly;
    let feed = Harness::feed(vec![
        Metric::per_class("connections_total", "echo.test", 12.0),
        local,
    ]);
    let r = h
        .process(&h.envelope(MessageType::TelemetryFeed, &feed))
        .await
        .expect_err("refused");
    assert!(r.reason.contains("per-device-local-only"), "{}", r.reason);
    assert!(h
        .state
        .store
        .metrics(Some("connections_total"), 10)
        .expect("rows")
        .is_empty());
    assert!(h
        .state
        .store
        .metrics(Some("device_uptime_secs"), 10)
        .expect("rows")
        .is_empty());
}

#[tokio::test]
async fn telemetry_metric_without_privacy_class_or_with_host_label_fails_schema() {
    let h = harness();
    let no_class = json!({ "window_start": TS, "window_end": TS, "metrics": [ { "name": "connections_total", "value": 12 } ] });
    let r = h
        .process(&h.raw_envelope(
            MessageType::TelemetryFeed,
            Sender::Box,
            &no_class,
            &h.boxid.sig,
        ))
        .await
        .expect_err("refused");
    assert!(r.reason.starts_with("schema:"), "{}", r.reason);
    let host_label = json!({ "window_start": TS, "window_end": TS, "metrics": [ { "name": "connections_total", "value": 12, "privacy_class": "per-class-count", "labels": { "dst_host": "echo.test" } } ] });
    let r = h
        .process(&h.raw_envelope(
            MessageType::TelemetryFeed,
            Sender::Box,
            &host_label,
            &h.boxid.sig,
        ))
        .await
        .expect_err("refused");
    assert!(r.reason.starts_with("schema:"), "{}", r.reason);
}

// ---- envelope checks (R24, R27, R106) --------------------------------------------

#[tokio::test]
async fn wrong_sender_and_wrong_direction_are_refused() {
    let h = harness();
    let env = h.raw_envelope(
        MessageType::ConsentUpdate,
        Sender::Layer1,
        &h.consent(1, "echo.test", true),
        &h.boxid.sig,
    );
    let r = h.process(&env).await.expect_err("refused");
    assert!(r.reason.starts_with("wrong_sender"), "{}", r.reason);
    let reply = json!({ "transaction_id": "t", "body": {} });
    let env = h.raw_envelope(MessageType::ServiceReply, Sender::Box, &reply, &h.boxid.sig);
    let r = h.process(&env).await.expect_err("refused");
    assert!(r.reason.starts_with("wrong_direction"), "{}", r.reason);
    assert!(h.state.store.consent(h.pseudonym()).expect("ok").is_none());
}

#[tokio::test]
async fn envelope_signed_with_a_foreign_key_or_tampered_is_refused() {
    let h = harness();
    let other = SigningKey::generate().expect("key");
    let env = h.raw_envelope(
        MessageType::ConsentUpdate,
        Sender::Box,
        &h.consent(1, "echo.test", true),
        &other,
    );
    let r = h.process(&env).await.expect_err("refused");
    assert!(r.reason.starts_with("signature:"), "{}", r.reason);
    let mut tampered = h.envelope(MessageType::ConsentUpdate, &h.consent(1, "echo.test", true));
    tampered.sent_at = "2026-11-12T03:04:06.000Z".into();
    let r = h.process(&tampered).await.expect_err("refused");
    assert!(r.reason.starts_with("signature:"), "{}", r.reason);
    assert!(h.state.store.consent(h.pseudonym()).expect("ok").is_none());
    // Sealed to someone else's KEM key: cannot open.
    let foreign_kem = md_core::pq::KemKeypair::generate().expect("kem");
    let env = Envelope::build(
        MBX,
        MessageType::ConsentUpdate,
        Sender::Box,
        &h.consent(1, "echo.test", true),
        &foreign_kem.public_key(),
        &h.boxid.sig,
    )
    .expect("build");
    let r = h.process(&env).await.expect_err("refused");
    assert!(r.reason.starts_with("open:"), "{}", r.reason);
}

#[tokio::test]
async fn unknown_mailbox_is_a_permanent_refusal() {
    let h = harness();
    let mut env = h.envelope(MessageType::AgentMessage, &h.agent(1));
    env.mailbox_id = "mbx_00000000-0000-4000-8000-000000000000".into();
    let r = h.process(&env).await.expect_err("refused");
    assert!(!r.transient);
    assert!(r.reason.contains("unknown mailbox"), "{}", r.reason);
}

// ---- poller -------------------------------------------------------------------------

#[tokio::test]
async fn poll_once_dispatches_records_refusals_and_acks_both() {
    let h = harness();
    let good = h
        .fake
        .enqueue(h.envelope(MessageType::AgentMessage, &h.agent(1)));
    let bad = h.fake.enqueue(h.raw_envelope(
        MessageType::ConsentUpdate,
        Sender::Layer1,
        &h.consent(1, "echo.test", true),
        &h.boxid.sig,
    ));
    let s = poll_once(&h.state).await;
    assert_eq!((s.dispatched, s.refused, s.deferred), (1, 1, 0));
    assert_eq!(h.fake.acked(), [good, bad.clone()]);
    assert_eq!(h.fake.pending(), 0);
    let refused = h.state.store.refused(10).expect("refused");
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].receipt_id, bad);
    assert_eq!(refused[0].message_type.as_deref(), Some("consent.update"));
    assert_eq!(h.state.store.transactions(10).expect("rows").len(), 1);
    // A second pass with nothing queued is a no-op.
    assert_eq!(poll_once(&h.state).await, crate::PollSummary::default());
}

#[tokio::test]
async fn transient_failures_defer_without_ack_and_pickup_outage_does_not_panic() {
    let h = harness();
    h.fake
        .enqueue(h.envelope(MessageType::AgentMessage, &h.agent(1)));
    h.fake.fail_next_pickup();
    assert_eq!(poll_once(&h.state).await, crate::PollSummary::default());
    h.fake.fail_next_keys();
    let s = poll_once(&h.state).await;
    assert_eq!((s.dispatched, s.refused, s.deferred), (0, 0, 1));
    assert!(h.fake.acked().is_empty());
    assert_eq!(h.fake.pending(), 1);
    let s = poll_once(&h.state).await;
    assert_eq!((s.dispatched, s.refused, s.deferred), (1, 0, 0));
    assert_eq!(h.fake.pending(), 0);
    assert!(h.state.store.refused(10).expect("refused").is_empty());
}

#[tokio::test]
async fn box_keys_are_cached_per_mailbox() {
    let h = harness();
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(1)))
        .await
        .expect("tx");
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(2)))
        .await
        .expect("tx");
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(1, &h.boxid.sig)))
        .await
        .expect("anchor");
    assert_eq!(h.fake.keys_requests(), 1);
    h.state.clear_key_cache();
    h.process(&h.envelope(MessageType::AgentMessage, &h.agent(3)))
        .await
        .expect("tx");
    assert_eq!(h.fake.keys_requests(), 2);
}

// ---- HTTP auth and internal side ----------------------------------------------------

#[tokio::test]
async fn healthz_is_open_and_reports_the_service() {
    let h = harness();
    let (status, body, _) = call(h.router(), "GET", "/healthz", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({ "status": "ok", "service": "md-layer1", "version": crate::VERSION })
    );
}

#[tokio::test]
async fn v2_requires_layer2_token_and_internal_requires_layer1_token() {
    let h = harness();
    for (path, token) in [
        ("/v2/transactions", None),
        ("/v2/transactions", Some("wrong")),
        ("/v2/transactions", Some(L1)),
        ("/v2/transactions/abc", None),
        ("/internal/consent/abc", None),
        ("/internal/consent/abc", Some(L2)),
        ("/internal/anchors/abc", Some(L2)),
        ("/internal/metrics", Some(L2)),
        ("/internal/refused", Some("wrong")),
        ("/internal/bindings/abc", None),
        ("/internal/bindings/abc", Some(L2)),
    ] {
        let (status, body, _) = call(h.router(), "GET", path, token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{path} {token:?}");
        assert_eq!(body["error"], "unauthorized");
    }
    let (status, _, _) = call(
        h.router(),
        "POST",
        "/v2/transactions/abc/reply",
        None,
        Some(json!({ "body": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = call(h.router(), "GET", "/internal/consent/abc", Some(L1), None).await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "right token, no projection yet"
    );
    let (status, _, _) = call(h.router(), "GET", "/v2/transactions", Some(L2), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn closed_sides_refuse_everything_when_a_token_is_empty() {
    let fake = Arc::new(InMemoryMailboxClient::new());
    let state = in_memory_state(Config::default(), fake).expect("state");
    let (status, _, _) = call(
        router(state.clone()),
        "GET",
        "/v2/transactions",
        Some(""),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = call(router(state), "GET", "/internal/refused", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn internal_views_render_consent_anchors_metrics_refused_and_counters() {
    let h = harness();
    let p = h.pseudonym().to_owned();
    h.process(&h.envelope(MessageType::ConsentUpdate, &h.consent(1, "echo.test", true)))
        .await
        .expect("applied");
    h.process(&h.envelope(
        MessageType::ConsentUpdate,
        &h.consent(1, "echo.test", false),
    ))
    .await
    .expect_err("equal ignored");
    h.process(&h.envelope(MessageType::AnchorRecord, &h.anchor(10, &h.boxid.sig)))
        .await
        .expect("anchor");
    h.process(&h.envelope(
        MessageType::TelemetryFeed,
        &Harness::feed(vec![Metric::per_class(
            "connections_total",
            "echo.test",
            12.0,
        )]),
    ))
    .await
    .expect("feed");
    h.state
        .store
        .record_refused("rcpt_x", Some("anchor.record"), "chain_length regressed")
        .expect("record");

    let (status, body, text) = call(
        h.router(),
        "GET",
        &format!("/internal/consent/{p}"),
        Some(L1),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["consent_seq"], 1);
    assert_eq!(body["switches"]["echo.test"]["egress"], true);
    assert_eq!(body["switches"]["echo.test"]["refine_and_sell"], false);
    assert!(
        !text.contains("mailbox_id"),
        "the projection never stores the mailbox_id (R25)"
    );

    let (status, body, _) = call(
        h.router(),
        "GET",
        &format!("/internal/anchors/{p}"),
        Some(L1),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map(Vec::len), Some(1));
    assert_eq!(body[0]["chain_length"], 10);
    assert_eq!(body[0]["head_signature"]["alg"], "ML-DSA-65");

    let (status, body, _) = call(
        h.router(),
        "GET",
        "/internal/metrics?name=connections_total",
        Some(L1),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map(Vec::len), Some(1));
    assert_eq!(body[0]["privacy_class"], "per-class-count");
    assert_eq!(body[0]["labels"]["class"], "echo.test");
    let (_, body, _) = call(
        h.router(),
        "GET",
        "/internal/metrics?name=device_uptime_secs",
        Some(L1),
        None,
    )
    .await;
    assert_eq!(body.as_array().map(Vec::len), Some(0));

    let (status, body, _) = call(h.router(), "GET", "/internal/refused", Some(L1), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map(Vec::len), Some(1));
    assert!(body[0]["reason"]
        .as_str()
        .expect("reason")
        .contains("chain_length"));

    let (status, body, _) = call(h.router(), "GET", "/internal/counters", Some(L1), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["consent_ignored"], 1);
}

// ---- contract (I14 openapi) -----------------------------------------------------------

#[test]
fn i14_openapi_names_every_v2_route_under_layer2token_and_leaks_no_identity() {
    let yaml = include_str!("../../../contracts/I14/openapi.yaml");
    assert!(yaml.starts_with("openapi: 3.1"));
    for route in [
        "/v2/transactions:",
        "/v2/transactions/{customer_id}:",
        "/v2/transactions/{customer_id}/reply:",
    ] {
        assert!(yaml.contains(route), "missing route {route}");
    }
    let ops = yaml.matches("operationId:").count();
    assert_eq!(ops, 3);
    assert_eq!(
        yaml.matches("        - layer2Token: []").count(),
        ops,
        "every operation names layer2Token"
    );
    assert!(yaml.contains("    layer2Token:\n      type: http\n      scheme: bearer"));
    let schemas = yaml
        .split("  schemas:\n")
        .nth(1)
        .expect("components.schemas section");
    assert!(
        !schemas.contains("mailbox_id"),
        "R24: no mailbox_id in any response schema"
    );
    assert!(
        !schemas.contains("pseudonym"),
        "R24: no pseudonym in any response schema"
    );
    assert_eq!(
        schemas.matches("type: object").count(),
        schemas.matches("additionalProperties: false").count(),
        "every schema is closed"
    );
    // Stronger than required: the words appear nowhere in the file.
    assert!(!yaml.contains("mailbox_id") && !yaml.contains("pseudonym"));
}
