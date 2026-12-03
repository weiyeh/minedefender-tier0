//! I19 re-authentication (R67, R68): how a box whose token has expired proves
//! it still holds the ML-DSA-65 key it registered at setup and gets a fresh
//! token — no shared secret, nothing classical (R27).
//!
//! The box signs the canonical JSON
//! `{ "mailbox_id", "nonce", "purpose": "reauth", "signed_at" }` with its
//! registered signing key; the mailbox checks that `signed_at` is within
//! [`MAX_SKEW_SECS`] of its clock, that the `(mailbox_id, nonce)` pair was
//! never seen before and that the signature verifies, then supersedes every
//! live token of the mailbox and issues a new one. This module is the one
//! place the message layout lives so the three parties (mailbox, box,
//! acceptance suite) cannot drift.

use crate::canon::canonical_bytes;
use crate::pq::{random_bytes, PqError};
use crate::time::parse_rfc3339;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use chrono::{DateTime, Utc};
use serde_json::json;

/// The `purpose` member of the signed message.
pub const PURPOSE: &str = "reauth";
/// How far `signed_at` may be from the mailbox's clock, either way, in seconds.
pub const MAX_SKEW_SECS: i64 = 120;
/// Length of a nonce in bytes (base64 on the wire).
pub const NONCE_BYTES: usize = 16;

/// The bytes the box signs and the mailbox verifies.
pub fn signing_bytes(mailbox_id: &str, nonce: &str, signed_at: &str) -> Vec<u8> {
    canonical_bytes(&json!({
        "mailbox_id": mailbox_id,
        "nonce": nonce,
        "purpose": PURPOSE,
        "signed_at": signed_at,
    }))
}

/// A fresh random nonce, base64 of [`NONCE_BYTES`] OS-random bytes.
pub fn fresh_nonce() -> Result<String, PqError> {
    Ok(B64.encode(random_bytes::<NONCE_BYTES>()?))
}

/// True when `nonce` is the base64 of exactly [`NONCE_BYTES`] bytes.
pub fn nonce_is_well_formed(nonce: &str) -> bool {
    B64.decode(nonce).map(|b| b.len() == NONCE_BYTES).unwrap_or(false)
}

/// True when `signed_at` parses and lies within [`MAX_SKEW_SECS`] of `now`
/// (compared in milliseconds: `num_seconds` truncates toward zero, which
/// would let 120.9 s pass as 120).
pub fn signed_at_is_fresh(signed_at: &str, now: DateTime<Utc>) -> bool {
    match parse_rfc3339(signed_at) {
        Ok(t) => (now - t).num_milliseconds().abs() <= MAX_SKEW_SECS * 1000,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pq::{SignatureBlock, SigningKey};
    use crate::time::{now, to_rfc3339};

    #[test]
    fn signing_bytes_are_canonical_and_key_ordered() {
        let b = signing_bytes("mbx_x", "n", "2026-11-12T03:04:05.123Z");
        assert_eq!(
            String::from_utf8(b).expect("utf8"),
            r#"{"mailbox_id":"mbx_x","nonce":"n","purpose":"reauth","signed_at":"2026-11-12T03:04:05.123Z"}"#
        );
    }

    #[test]
    fn nonce_shape_and_freshness_rules() {
        let n = fresh_nonce().expect("nonce");
        assert!(nonce_is_well_formed(&n));
        assert!(!nonce_is_well_formed("AQID"));
        assert!(!nonce_is_well_formed("not base64!"));
        let t = now();
        assert!(signed_at_is_fresh(&to_rfc3339(&t), t));
        assert!(signed_at_is_fresh(&to_rfc3339(&(t - chrono::Duration::seconds(MAX_SKEW_SECS))), t));
        assert!(!signed_at_is_fresh(&to_rfc3339(&(t - chrono::Duration::seconds(MAX_SKEW_SECS + 1))), t));
        assert!(!signed_at_is_fresh(&to_rfc3339(&(t + chrono::Duration::seconds(MAX_SKEW_SECS + 1))), t));
        assert!(!signed_at_is_fresh("yesterday", t));
    }

    #[test]
    fn a_signed_claim_verifies_only_for_its_fields() {
        let key = SigningKey::generate().expect("key");
        let n = fresh_nonce().expect("nonce");
        let at = to_rfc3339(&now());
        let block = SignatureBlock::sign(&key, &signing_bytes("mbx_a", &n, &at)).expect("sign");
        block.verify(&key.verifying_key(), &signing_bytes("mbx_a", &n, &at)).expect("verify");
        assert!(block.verify(&key.verifying_key(), &signing_bytes("mbx_b", &n, &at)).is_err());
        assert!(block.verify(&key.verifying_key(), &signing_bytes("mbx_a", "other", &at)).is_err());
    }
}
