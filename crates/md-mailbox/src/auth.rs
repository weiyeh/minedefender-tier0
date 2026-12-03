//! Bearer-token authentication for the three security schemes of
//! `contracts/I19/openapi.yaml`: `boxToken` (one per mailbox, rotated, R67),
//! `layer1Token` (the deployment's service token) and `adminToken` (the
//! hosting controller's token for setup-code allocation, R116; A-4).
//!
//! R67: a token is 32 random bytes, base64url, handed out once at setup or
//! rotation; the store keeps only its SHA3-256, so authentication hashes the
//! presented token and looks the hash up. Expired, unknown and rotated-out
//! (past grace) tokens answer 401; a token for another mailbox answers 403.

use crate::error::ApiError;
use crate::store::{self, TokenRow};
use crate::AppState;
use axum::http::{header, HeaderMap};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use md_core::pq::{random_bytes, sha3_256_hex};
use md_core::time::{now, to_rfc3339};

/// A freshly issued token and when it expires.
#[derive(Clone, Debug)]
pub struct IssuedToken {
    /// The bearer token (base64url of 32 random bytes); shown once.
    pub token: String,
    /// RFC 3339 UTC.
    pub expires_at: String,
}

/// Extract the token from `Authorization: Bearer <token>`.
pub fn bearer(headers: &HeaderMap) -> Result<&str, ApiError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .ok_or_else(|| ApiError::unauthorized("missing_token", "Authorization: Bearer <token> is required"))?;
    let text = value.to_str().map_err(|_| ApiError::unauthorized("malformed_token", "Authorization header is not ASCII"))?;
    let token = text
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ApiError::unauthorized("malformed_token", "Authorization scheme must be Bearer"))?;
    Ok(token)
}

/// The stored form of a token: lowercase hex SHA3-256 of its text (R67).
pub fn token_hash(token: &str) -> String {
    sha3_256_hex(token.as_bytes())
}

/// Mint a token for `mailbox_id`, record its hash and return it with its
/// expiry (`now + MD_TOKEN_TTL_SECS`).
pub fn issue_token(state: &AppState, conn: &rusqlite::Connection, mailbox_id: &str) -> Result<IssuedToken, ApiError> {
    let bytes = random_bytes::<32>().map_err(|e| {
        tracing::error!(error = %e, "os rng failure");
        ApiError::internal("rng failure")
    })?;
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let issued = now();
    let ttl = chrono::Duration::seconds(i64::try_from(state.config().token_ttl_secs).unwrap_or(i64::MAX));
    let expires = issued.checked_add_signed(ttl).unwrap_or(chrono::DateTime::<chrono::Utc>::MAX_UTC);
    let row = TokenRow {
        mailbox_id: mailbox_id.to_string(),
        issued_at: to_rfc3339(&issued),
        expires_at: to_rfc3339(&expires),
        superseded_at: None,
    };
    store::insert_token(conn, &token_hash(&token), &row)?;
    Ok(IssuedToken { token, expires_at: row.expires_at })
}

/// `boxToken`: resolve the bearer token to the mailbox it is bound to.
/// Unknown, expired or rotated-out tokens → 401 (R67 @refuses).
pub fn authenticate_box(state: &AppState, conn: &rusqlite::Connection, headers: &HeaderMap) -> Result<String, ApiError> {
    let token = bearer(headers)?;
    let row = store::token(conn, &token_hash(token))?
        .ok_or_else(|| ApiError::unauthorized("unknown_token", "token is not known"))?;
    if !row.is_valid_at(&now(), state.config().token_grace_secs) {
        return Err(ApiError::unauthorized("expired_token", "token has expired or was rotated out"));
    }
    Ok(row.mailbox_id)
}

/// `boxToken` bound to the mailbox in the path: a valid token for another
/// mailbox → 403 (R67).
pub fn authenticate_box_for(
    state: &AppState,
    conn: &rusqlite::Connection,
    headers: &HeaderMap,
    mailbox_id: &str,
) -> Result<(), ApiError> {
    let bound = authenticate_box(state, conn, headers)?;
    if bound != mailbox_id {
        return Err(ApiError::forbidden("token is bound to another mailbox"));
    }
    Ok(())
}

/// `layer1Token`: the bearer must equal `MD_LAYER1_TOKEN` (constant-time);
/// an empty configured token disables the Layer-1 side entirely.
pub fn authenticate_layer1(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let token = bearer(headers)?;
    let expected = state.config().layer1_token.as_str();
    if expected.is_empty() || !constant_time_eq(token.as_bytes(), expected.as_bytes()) {
        return Err(ApiError::unauthorized("unknown_token", "layer1 token is not valid"));
    }
    Ok(())
}

/// `adminToken`: the bearer must equal `MD_ADMIN_TOKEN` (constant-time);
/// an empty configured token closes the admin side entirely (R116: only the
/// hosting controller allocates setup codes; A-4).
pub fn authenticate_admin(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let token = bearer(headers)?;
    let expected = state.config().admin_token.as_str();
    if expected.is_empty() || !constant_time_eq(token.as_bytes(), expected.as_bytes()) {
        return Err(ApiError::unauthorized("unknown_token", "admin token is not valid"));
    }
    Ok(())
}

/// A fresh one-time setup code: 16 random bytes, base64url without padding
/// (A-4: one-shot codes stand in for factory-pressed keys, R68).
pub fn fresh_setup_code() -> Result<String, ApiError> {
    let bytes = random_bytes::<16>().map_err(|e| {
        tracing::error!(error = %e, "os rng failure");
        ApiError::internal("rng failure")
    })?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Length-independent-timing comparison (no early exit on the first
/// mismatching byte).
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn bearer_extraction() {
        let mut h = HeaderMap::new();
        assert_eq!(bearer(&h).expect_err("missing").code, "missing_token");
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Basic abc"));
        assert_eq!(bearer(&h).expect_err("scheme").code, "malformed_token");
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Bearer "));
        assert_eq!(bearer(&h).expect_err("empty").code, "malformed_token");
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Bearer abc"));
        assert_eq!(bearer(&h).expect("ok"), "abc");
    }

    #[test]
    fn constant_time_eq_compares_whole_slices() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
        assert!(!constant_time_eq(b"", b"a"));
    }

    #[test]
    fn fresh_setup_codes_are_22_chars_of_base64url_and_distinct() {
        let a = fresh_setup_code().expect("code");
        let b = fresh_setup_code().expect("code");
        assert_eq!(a.len(), 22, "16 bytes, base64url, no padding");
        assert!(a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
        assert_ne!(a, b);
    }

    #[test]
    fn token_hash_is_sha3_256_hex() {
        let h = token_hash("t");
        assert_eq!(h.len(), 64);
        assert_eq!(h, md_core::pq::sha3_256_hex(b"t"));
    }
}
