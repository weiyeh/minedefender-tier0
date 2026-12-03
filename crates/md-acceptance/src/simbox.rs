//! A box the suite simulates itself for the layer1 features: a fresh
//! `BoxIdentity`, a mailbox session obtained through the real
//! `POST /v1/mailboxes/setup`, and envelope builders — the valid kind
//! (`Envelope::build`, R27) and a raw kind that seals and signs any payload
//! so a scenario can send a schema-invalid message or a foreign signature.

use crate::offload;
use anyhow::{anyhow, Context, Result};
use md_core::canon::canonical_bytes;
use md_core::identity::BoxIdentity;
use md_core::messages::AnchorRecord;
use md_core::pq::{self, sha3_256_hex, KemPublicKey, SignatureBlock, SigningKey, VerifyingKey};
use md_core::time::now_rfc3339;
use md_core::{Envelope, MessageType, Sender};
use serde_json::{json, Value};

/// A registered box: identity plus the session the mailbox handed out.
#[derive(Clone)]
pub struct RegisteredBox {
    /// The feature's name for it (`"A"`, `"B"`).
    pub alias: String,
    /// Pseudonym and PQ keys.
    pub identity: BoxIdentity,
    /// `mbx_<uuid v4>` (R105: shared only with the mailbox and Layer-1).
    pub mailbox_id: String,
    /// The current bearer token (R67).
    pub token: String,
    /// The token a rotation superseded, valid for the grace period (R67).
    pub previous_token: Option<String>,
    /// RFC 3339 expiry of `token`.
    pub token_expires_at: String,
    /// Layer-1's verifying key (verifies `service.reply`, R106).
    pub layer1_sig: VerifyingKey,
    /// Layer-1's KEM key (every payload is sealed to it, R27).
    pub layer1_kem: KemPublicKey,
    /// When the mailbox issued the first token (diagnostics for R67 timing).
    pub registered_at: std::time::Instant,
    /// When the token was last rotated.
    pub rotated_at: Option<std::time::Instant>,
}

impl RegisteredBox {
    /// Elapsed time since registration and since the last rotation, for
    /// failure messages of the token scenarios.
    pub fn age(&self) -> String {
        let since_reg = self.registered_at.elapsed().as_secs_f64();
        match self.rotated_at {
            Some(r) => format!("registered {since_reg:.2} s ago, rotated {:.2} s ago", r.elapsed().as_secs_f64()),
            None => format!("registered {since_reg:.2} s ago"),
        }
    }
}

impl std::fmt::Debug for RegisteredBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegisteredBox").field("alias", &self.alias).field("mailbox_id", &self.mailbox_id).finish_non_exhaustive()
    }
}

/// `POST /v1/mailboxes/setup` for `identity` with `setup_code`; returns the
/// status and body as the mailbox answered them (201 or 409, A-4).
pub async fn setup_request(http: &reqwest::Client, mailbox_base: &str, identity: &BoxIdentity, setup_code: &str) -> Result<(u16, Value)> {
    let resp = http
        .post(format!("{mailbox_base}/v1/mailboxes/setup"))
        .json(&json!({
            "setup_code": setup_code,
            "box_sig_pubkey": identity.verifying_key().to_base64(),
            "box_kem_pubkey": identity.kem_public_key().to_base64(),
        }))
        .send()
        .await
        .context("mailbox setup request")?;
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    Ok((status, body))
}

impl RegisteredBox {
    /// Generate an identity (off the runner thread) and register it with
    /// the mailbox.
    pub async fn register(http: &reqwest::Client, mailbox_base: &str, alias: &str, setup_code: &str) -> Result<Self> {
        let identity = offload(|| Ok(BoxIdentity::generate()?)).await?;
        let (status, body) = setup_request(http, mailbox_base, &identity, setup_code).await?;
        if status != 201 {
            return Err(anyhow!("mailbox setup for box {alias:?} answered {status}: {body}"));
        }
        let field = |k: &str| body.get(k).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| anyhow!("setup response lacks {k}"));
        Ok(Self {
            alias: alias.to_string(),
            identity,
            mailbox_id: field("mailbox_id")?,
            token: field("token")?,
            previous_token: None,
            token_expires_at: field("token_expires_at")?,
            layer1_sig: VerifyingKey::from_base64(&field("layer1_sig_pubkey")?)?,
            layer1_kem: KemPublicKey::from_base64(&field("layer1_kem_pubkey")?)?,
            registered_at: std::time::Instant::now(),
            rotated_at: None,
        })
    }

    /// The pseudonym (64 lowercase hex).
    pub fn pseudonym(&self) -> &str {
        &self.identity.pseudonym_hex
    }

    /// A schema-valid default payload of `t` (`n` keeps bodies distinct).
    pub fn default_payload(&self, t: MessageType, n: u64) -> Result<Value> {
        let now = now_rfc3339();
        Ok(match t {
            MessageType::AgentMessage => json!({
                "pseudonym": self.pseudonym(),
                "product_ref": "connection-metadata",
                "body": { "hello": "layer1", "n": n },
            }),
            MessageType::ConsentUpdate => json!({
                "pseudonym": self.pseudonym(),
                "consent_seq": 1,
                "tier": 0,
                "switches": { "echo.test": { "egress": true, "capture": false, "refine_and_sell": false } },
                "changed_at": now,
            }),
            MessageType::AnchorRecord => serde_json::to_value(self.anchor_record(1, &self.identity.sig)?)?,
            MessageType::TelemetryFeed => json!({
                "window_start": now,
                "window_end": now,
                "metrics": [ { "name": "bytes_total", "value": 0, "privacy_class": "aggregate-k" } ],
            }),
            MessageType::ServiceReply => json!({ "transaction_id": format!("tx-{n}"), "body": { "answer": "hi" } }),
        })
    }

    /// A signed chain head for `chain_length` (R46), signed with `signer`
    /// (the box's own key for a valid record, another key to forge one).
    pub fn anchor_record(&self, chain_length: u64, signer: &SigningKey) -> Result<AnchorRecord> {
        let head_hash = sha3_256_hex(format!("acceptance-head-{chain_length}").as_bytes());
        Ok(AnchorRecord::sign(signer, self.pseudonym(), chain_length, &head_hash, &now_rfc3339())?)
    }

    /// A valid envelope: payload validated, sealed to Layer-1, signed with
    /// the box's registered key (R27).
    pub fn envelope(&self, t: MessageType, payload: &Value) -> Result<Envelope> {
        Ok(Envelope::build(&self.mailbox_id, t, Sender::Box, payload, &self.layer1_kem, &self.identity.sig)?)
    }

    /// An envelope sealed to Layer-1 and signed with `signer`, without
    /// payload validation (for schema-invalid payloads or a foreign key).
    pub fn raw_envelope(&self, t: MessageType, payload: &Value, signer: &SigningKey) -> Result<Envelope> {
        raw_envelope(&self.mailbox_id, t, Sender::Box, payload, &self.layer1_kem, signer)
    }

    /// The body of `POST /v1/mailboxes/{id}/reauth` (R67, R68): a fresh
    /// nonce and `signed_at` now, signed by `signer` over the canonical
    /// `md_core::reauth` claim for this mailbox (the box's own key for a
    /// valid claim, another key to forge one).
    pub fn reauth_body(&self, signer: &SigningKey) -> Result<Value> {
        let nonce = md_core::reauth::fresh_nonce()?;
        let signed_at = now_rfc3339();
        let signature = SignatureBlock::sign(signer, &md_core::reauth::signing_bytes(&self.mailbox_id, &nonce, &signed_at))?;
        Ok(json!({ "signed_at": signed_at, "nonce": nonce, "signature": signature }))
    }

    /// [`RegisteredBox::reauth_body`] on the blocking pool.
    pub async fn reauth_body_off(&self, signer: SigningKey) -> Result<Value> {
        let me = self.clone();
        offload(move || me.reauth_body(&signer)).await
    }

    // ----- the same, off the runner thread (see `crate::offload`) ---------

    /// [`RegisteredBox::default_payload`] on the blocking pool.
    pub async fn default_payload_off(&self, t: MessageType, n: u64) -> Result<Value> {
        let me = self.clone();
        offload(move || me.default_payload(t, n)).await
    }

    /// [`RegisteredBox::anchor_record`] on the blocking pool.
    pub async fn anchor_record_off(&self, chain_length: u64, signer: SigningKey) -> Result<AnchorRecord> {
        let me = self.clone();
        offload(move || me.anchor_record(chain_length, &signer)).await
    }

    /// [`RegisteredBox::envelope`] on the blocking pool.
    pub async fn envelope_off(&self, t: MessageType, payload: Value) -> Result<Envelope> {
        let me = self.clone();
        offload(move || me.envelope(t, &payload)).await
    }

    /// [`RegisteredBox::raw_envelope`] on the blocking pool.
    pub async fn raw_envelope_off(&self, t: MessageType, payload: Value, signer: SigningKey) -> Result<Envelope> {
        let me = self.clone();
        offload(move || me.raw_envelope(t, &payload, &signer)).await
    }

    /// Verify `env` against Layer-1's key and open it with the box's KEM
    /// key (R106), on the blocking pool.
    pub async fn verify_and_open_reply(&self, env: Envelope) -> Result<Value> {
        let me = self.clone();
        offload(move || {
            env.verify(&me.layer1_sig).map_err(|e| anyhow!("the reply does not verify with Layer-1's key: {e}"))?;
            env.open_payload(&me.identity.kem).map_err(|e| anyhow!("the reply does not open with the box's KEM key: {e}"))
        })
        .await
    }
}

/// A fresh ML-DSA-65 key that nobody registered, on the blocking pool.
pub async fn foreign_key() -> Result<SigningKey> {
    offload(|| Ok(SigningKey::generate()?)).await
}

/// A fresh identity, on the blocking pool.
pub async fn fresh_identity() -> Result<BoxIdentity> {
    offload(|| Ok(BoxIdentity::generate()?)).await
}

/// [`raw_envelope`] on the blocking pool.
pub async fn raw_envelope_off(
    mailbox_id: String,
    t: MessageType,
    sender: Sender,
    payload: Value,
    recipient: KemPublicKey,
    signer: SigningKey,
) -> Result<Envelope> {
    offload(move || raw_envelope(&mailbox_id, t, sender, &payload, &recipient, &signer)).await
}

/// Seal `payload` to `recipient` and sign the envelope with `signer`,
/// skipping payload validation. Mirrors `Envelope::build` otherwise.
pub fn raw_envelope(
    mailbox_id: &str,
    t: MessageType,
    sender: Sender,
    payload: &Value,
    recipient: &KemPublicKey,
    signer: &SigningKey,
) -> Result<Envelope> {
    let sealed_payload = pq::seal(recipient, &canonical_bytes(payload))?;
    let mut env = Envelope {
        envelope_version: 1,
        mailbox_id: mailbox_id.to_string(),
        message_type: t,
        idempotency_key: uuid::Uuid::new_v4().to_string(),
        sent_at: now_rfc3339(),
        sender,
        sealed_payload,
        signature: SignatureBlock { alg: String::new(), key_id: String::new(), sig: String::new() },
    };
    env.signature = SignatureBlock::sign(signer, &env.signing_bytes()?)?;
    Ok(env)
}
