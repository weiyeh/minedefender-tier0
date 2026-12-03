//! The box side of the I19 mailbox exchange (R67: box and Layer-1 talk only
//! through keyed mailboxes), behind the [`MailboxClient`] trait so the unit
//! tests and the acceptance suite run without a network
//! ([`crate::testing::FakeMailbox`]).
//!
//! Operations used by the box (BRIEF "I19 mailbox service"): setup (A-4
//! one-time code), token rotation (R67), re-authentication with the box key
//! when the token has expired (R67, R68), drop, pickup and ack.

use md_core::pq::SignatureBlock;
use md_core::Envelope;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

/// A boxed, sendable future; the trait is object-safe so the state can hold
/// an `Arc<dyn MailboxClient>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Typed errors of the mailbox client.
#[derive(Debug, thiserror::Error)]
pub enum MailboxError {
    /// Transport failure (connection refused, timeout): worth retrying.
    #[error("mailbox unreachable: {0}")]
    Unreachable(String),
    /// The mailbox refused the request with a non-2xx status.
    #[error("mailbox refused the request: {status} {body}")]
    Refused {
        /// HTTP status.
        status: u16,
        /// Response body, truncated.
        body: String,
    },
    /// The token was refused (401): rotate or re-register.
    #[error("mailbox token refused (401)")]
    Unauthorized,
    /// The response could not be decoded.
    #[error("mailbox answered with an unexpected body: {0}")]
    Decode(String),
}

impl MailboxError {
    /// True for failures a later retry may cure (transport, 5xx, 401).
    pub fn is_transient(&self) -> bool {
        match self {
            MailboxError::Unreachable(_) | MailboxError::Unauthorized => true,
            MailboxError::Refused { status, .. } => *status >= 500 || *status == 429,
            MailboxError::Decode(_) => false,
        }
    }

    /// A fixed category (`transport`, `refused:<status>`, `decode`) for
    /// stores and logs: never the error text, which for a transport failure
    /// quotes the request URL and with it the box's `mailbox_id`.
    pub fn category(&self) -> String {
        match self {
            MailboxError::Unreachable(_) => "transport".to_string(),
            MailboxError::Refused { status, .. } => format!("refused:{status}"),
            MailboxError::Unauthorized => "refused:401".to_string(),
            MailboxError::Decode(_) => "decode".to_string(),
        }
    }
}

/// `POST /v1/mailboxes/setup` → 201.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SetupResponse {
    /// `mbx_<uuid v4>`.
    pub mailbox_id: String,
    /// The box's bearer token for this mailbox.
    pub token: String,
    /// RFC 3339 expiry of the token.
    pub token_expires_at: String,
    /// Layer-1's ML-DSA-65 verifying key, base64.
    pub layer1_sig_pubkey: String,
    /// Layer-1's ML-KEM-768 public key, base64.
    pub layer1_kem_pubkey: String,
}

/// `POST /v1/tokens/rotate` → 200.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RotateResponse {
    /// The new bearer token.
    pub token: String,
    /// RFC 3339 expiry of the new token.
    pub token_expires_at: String,
}

/// Body of `POST /v1/mailboxes/{id}/reauth` (R67, R68): the box's ML-DSA-65
/// signature over the canonical `md_core::reauth` claim; no bearer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReauthRequest {
    /// RFC 3339 UTC, now.
    pub signed_at: String,
    /// Base64 of 16 fresh random bytes.
    pub nonce: String,
    /// Over `{ mailbox_id, nonce, purpose: "reauth", signed_at }`.
    pub signature: SignatureBlock,
}

/// `POST /v1/mailboxes/{id}/drop` → 202 (or 200 on an idempotent replay).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DropReceipt {
    /// The mailbox's receipt for the message.
    pub receipt_id: String,
    /// True when the mailbox answered 200 (same idempotency key seen before).
    #[serde(default)]
    pub replayed: bool,
}

/// One message picked up from the box's mailbox.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PickedMessage {
    /// Receipt to acknowledge, when the mailbox gives one.
    #[serde(default)]
    pub receipt_id: Option<String>,
    /// The envelope (sender = layer1).
    pub envelope: Envelope,
}

/// The box's view of the I19 mailbox (R67). Implemented by
/// [`ReqwestMailbox`] (real) and [`crate::testing::FakeMailbox`] (in-memory).
pub trait MailboxClient: Send + Sync + 'static {
    /// `POST /v1/mailboxes/setup` with the one-time code and the box's
    /// public keys (base64).
    fn setup<'a>(
        &'a self,
        setup_code: &'a str,
        box_sig_pubkey: &'a str,
        box_kem_pubkey: &'a str,
    ) -> BoxFuture<'a, Result<SetupResponse, MailboxError>>;

    /// `POST /v1/tokens/rotate` (bearer = current token).
    fn rotate<'a>(&'a self, token: &'a str) -> BoxFuture<'a, Result<RotateResponse, MailboxError>>;

    /// `POST /v1/mailboxes/{mailbox_id}/reauth` (no bearer): a fresh token
    /// in exchange for a signature with the registered box key (R67, R68).
    /// The mailbox answers 401 (`Unauthorized`) to any refused claim.
    fn reauth<'a>(&'a self, mailbox_id: &'a str, request: &'a ReauthRequest) -> BoxFuture<'a, Result<RotateResponse, MailboxError>>;

    /// `POST /v1/mailboxes/{mailbox_id}/drop` (bearer) with the envelope.
    fn drop_envelope<'a>(
        &'a self,
        mailbox_id: &'a str,
        token: &'a str,
        envelope: &'a Envelope,
    ) -> BoxFuture<'a, Result<DropReceipt, MailboxError>>;

    /// `GET /v1/mailboxes/{mailbox_id}/pickup` (bearer).
    fn pickup<'a>(&'a self, mailbox_id: &'a str, token: &'a str) -> BoxFuture<'a, Result<Vec<PickedMessage>, MailboxError>>;

    /// `POST /v1/mailboxes/{mailbox_id}/ack` (bearer) `{ "receipt_ids" }`.
    fn ack<'a>(&'a self, mailbox_id: &'a str, token: &'a str, receipt_ids: &'a [String]) -> BoxFuture<'a, Result<(), MailboxError>>;
}

/// The real client over HTTP (`MD_MAILBOX_URL`).
#[derive(Clone, Debug)]
pub struct ReqwestMailbox {
    base: String,
    http: reqwest::Client,
}

impl ReqwestMailbox {
    /// Build a client for `base_url` (e.g. `http://mailbox:8100`).
    pub fn new(base_url: &str) -> Result<Self, MailboxError> {
        // `no_proxy()`: the box dials the mailbox directly; an `HTTP(S)_PROXY` in its
        // environment (daemon-injected in a hosted container) is never honoured.
        let http = reqwest::Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| MailboxError::Unreachable(e.to_string()))?;
        Ok(Self { base: base_url.trim_end_matches('/').to_string(), http })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    /// Transport errors are kept without their URL (reqwest's `Display`
    /// would quote it, and the box's URLs carry its `mailbox_id`).
    async fn finish(resp: Result<reqwest::Response, reqwest::Error>) -> Result<(u16, Vec<u8>), MailboxError> {
        let resp = resp.map_err(|e| MailboxError::Unreachable(e.without_url().to_string()))?;
        let status = resp.status().as_u16();
        let body = resp.bytes().await.map_err(|e| MailboxError::Unreachable(e.without_url().to_string()))?.to_vec();
        if status == 401 {
            return Err(MailboxError::Unauthorized);
        }
        if !(200..300).contains(&status) {
            let text = String::from_utf8_lossy(&body);
            let short: String = text.chars().take(200).collect();
            return Err(MailboxError::Refused { status, body: short });
        }
        Ok((status, body))
    }

    fn decode<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, MailboxError> {
        serde_json::from_slice(body).map_err(|e| MailboxError::Decode(e.to_string()))
    }
}

impl MailboxClient for ReqwestMailbox {
    fn setup<'a>(
        &'a self,
        setup_code: &'a str,
        box_sig_pubkey: &'a str,
        box_kem_pubkey: &'a str,
    ) -> BoxFuture<'a, Result<SetupResponse, MailboxError>> {
        Box::pin(async move {
            let body = serde_json::json!({
                "setup_code": setup_code,
                "box_sig_pubkey": box_sig_pubkey,
                "box_kem_pubkey": box_kem_pubkey,
            });
            let resp = self.http.post(self.url("/v1/mailboxes/setup")).json(&body).send().await;
            let (_, bytes) = Self::finish(resp).await?;
            Self::decode(&bytes)
        })
    }

    fn rotate<'a>(&'a self, token: &'a str) -> BoxFuture<'a, Result<RotateResponse, MailboxError>> {
        Box::pin(async move {
            let resp = self.http.post(self.url("/v1/tokens/rotate")).bearer_auth(token).send().await;
            let (_, bytes) = Self::finish(resp).await?;
            Self::decode(&bytes)
        })
    }

    fn reauth<'a>(&'a self, mailbox_id: &'a str, request: &'a ReauthRequest) -> BoxFuture<'a, Result<RotateResponse, MailboxError>> {
        Box::pin(async move {
            let resp = self.http.post(self.url(&format!("/v1/mailboxes/{mailbox_id}/reauth"))).json(request).send().await;
            let (_, bytes) = Self::finish(resp).await?;
            Self::decode(&bytes)
        })
    }

    fn drop_envelope<'a>(
        &'a self,
        mailbox_id: &'a str,
        token: &'a str,
        envelope: &'a Envelope,
    ) -> BoxFuture<'a, Result<DropReceipt, MailboxError>> {
        Box::pin(async move {
            let resp = self
                .http
                .post(self.url(&format!("/v1/mailboxes/{mailbox_id}/drop")))
                .bearer_auth(token)
                .json(envelope)
                .send()
                .await;
            let (status, bytes) = Self::finish(resp).await?;
            let v: Value = Self::decode(&bytes)?;
            let receipt_id = v
                .get("receipt_id")
                .and_then(Value::as_str)
                .ok_or_else(|| MailboxError::Decode("drop response has no receipt_id".into()))?
                .to_string();
            Ok(DropReceipt { receipt_id, replayed: status == 200 })
        })
    }

    fn pickup<'a>(&'a self, mailbox_id: &'a str, token: &'a str) -> BoxFuture<'a, Result<Vec<PickedMessage>, MailboxError>> {
        Box::pin(async move {
            let resp = self.http.get(self.url(&format!("/v1/mailboxes/{mailbox_id}/pickup"))).bearer_auth(token).send().await;
            let (_, bytes) = Self::finish(resp).await?;
            let v: Value = Self::decode(&bytes)?;
            let items = v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                // Accept either a bare envelope or `{ "receipt_id", "envelope" }`.
                let picked = if item.get("envelope").is_some() {
                    serde_json::from_value::<PickedMessage>(item)
                } else {
                    serde_json::from_value::<Envelope>(item).map(|envelope| PickedMessage { receipt_id: None, envelope })
                };
                match picked {
                    Ok(p) => out.push(p),
                    Err(e) => tracing::warn!(error = %e, "pickup: skipping a message that is not an envelope"),
                }
            }
            Ok(out)
        })
    }

    fn ack<'a>(&'a self, mailbox_id: &'a str, token: &'a str, receipt_ids: &'a [String]) -> BoxFuture<'a, Result<(), MailboxError>> {
        Box::pin(async move {
            if receipt_ids.is_empty() {
                return Ok(());
            }
            let body = serde_json::json!({ "receipt_ids": receipt_ids });
            let resp = self
                .http
                .post(self.url(&format!("/v1/mailboxes/{mailbox_id}/ack")))
                .bearer_auth(token)
                .json(&body)
                .send()
                .await;
            Self::finish(resp).await.map(|_| ())
        })
    }
}
