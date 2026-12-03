//! Passwords, sessions and CSRF for the portal (R116: sign-up, log-in; R24: the identified
//! side lives here and nowhere else).
//!
//! * Passwords: argon2id (the `argon2` crate's `PasswordHasher` / `PasswordVerifier`;
//!   PHC strings). Memory and time cost come from [`Argon2Params`].
//! * Sessions: 32 random bytes (hex) from the OS RNG in the `md_session` cookie —
//!   `HttpOnly`, `SameSite=Lax`, `Path=/`, 7-day `Max-Age`, `Secure` when
//!   `MD_COOKIE_SECURE=true`. The store keeps only the SHA3-256 of the value.
//! * CSRF: a per-session random token that every state-changing form carries and every
//!   POST checks in constant time.

use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use axum_extra::extract::cookie::{Cookie, SameSite};
use md_core::pq::random_bytes;

/// The session cookie name.
pub const SESSION_COOKIE: &str = "md_session";
/// Session lifetime: 7 days.
pub const SESSION_TTL_SECS: u64 = 7 * 24 * 60 * 60;
/// Minimum password length (BRIEF2 §5: "password ≥ 12 chars").
pub const MIN_PASSWORD_CHARS: usize = 12;

/// argon2id cost parameters. The defaults are the crate's (OWASP: m = 19 MiB, t = 2, p = 1);
/// tests lower them. Not read from the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Argon2Params {
    /// Memory in KiB.
    pub m_cost_kib: u32,
    /// Iterations.
    pub t_cost: u32,
    /// Lanes.
    pub p_cost: u32,
}

impl Default for Argon2Params {
    fn default() -> Self {
        Self { m_cost_kib: Params::DEFAULT_M_COST, t_cost: Params::DEFAULT_T_COST, p_cost: Params::DEFAULT_P_COST }
    }
}

impl Argon2Params {
    /// Cheap parameters for unit tests (never for production).
    pub const FAST_FOR_TESTS: Argon2Params = Argon2Params { m_cost_kib: 1024, t_cost: 1, p_cost: 1 };

    /// Build the hasher; falls back to the crate defaults when the values are out of range.
    pub fn hasher(self) -> Argon2<'static> {
        match Params::new(self.m_cost_kib, self.t_cost, self.p_cost, None) {
            Ok(params) => Argon2::new(Algorithm::Argon2id, Version::V0x13, params),
            Err(_) => Argon2::default(),
        }
    }
}

/// Typed auth errors.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// The OS RNG failed.
    #[error("rng failure")]
    Rng,
    /// Hashing failed.
    #[error("password hashing failed")]
    Hash,
}

/// 32 random bytes from the OS RNG as lowercase hex (session ids, CSRF tokens).
pub fn random_hex_32() -> Result<String, crate::store::StoreError> {
    random_bytes::<32>().map(hex::encode).map_err(|_| crate::store::StoreError::Poisoned)
}

/// Hash a password to an argon2id PHC string.
pub fn hash_password(hasher: &Argon2<'static>, password: &str) -> Result<String, AuthError> {
    hasher.hash_password(password.as_bytes()).map(|h| h.to_string()).map_err(|_| AuthError::Hash)
}

/// Verify a password against a PHC string; any malformed hash is simply "wrong".
pub fn verify_password(hasher: &Argon2<'static>, password: &str, phc: &str) -> bool {
    hasher.verify_password(password.as_bytes(), phc).is_ok()
}

/// Constant-time equality (CSRF tokens, bearer tokens).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    crate::hmac::constant_time_eq(a, b)
}

/// The session cookie for `value`: `HttpOnly; SameSite=Lax; Path=/; Max-Age=7d` and
/// `Secure` when `MD_COOKIE_SECURE=true`. Built from an attribute string because the
/// `cookie` crate's `time::Duration` is not reachable from this crate's dependency list.
pub fn session_cookie(value: &str, secure: bool) -> Cookie<'static> {
    let secure_attr = if secure { "; Secure" } else { "" };
    let text = format!("{SESSION_COOKIE}={value}; Max-Age={SESSION_TTL_SECS}; Path=/; HttpOnly; SameSite=Lax{secure_attr}");
    Cookie::parse(text).unwrap_or_else(|_| {
        Cookie::build((SESSION_COOKIE, value.to_owned())).http_only(true).same_site(SameSite::Lax).secure(secure).path("/").build()
    })
}

/// A cookie that removes the session cookie from the browser.
pub fn clear_session_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, ""))
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .path("/")
        .removal()
        .build()
}

/// Validate a sign-up email: trimmed, lower-cased, one `@` with something on each side,
/// at most 254 chars.
pub fn normalise_email(raw: &str) -> Option<String> {
    let e = raw.trim().to_ascii_lowercase();
    let (local, domain) = e.split_once('@')?;
    if local.is_empty() || domain.is_empty() || !domain.contains('.') || e.len() > 254 || e.chars().any(char::is_whitespace) {
        return None;
    }
    Some(e)
}

/// Whether a password meets the policy.
pub fn password_ok(password: &str) -> bool {
    password.chars().count() >= MIN_PASSWORD_CHARS && password.len() <= 1024
}

/// A safe local redirect target: starts with a single `/`, no scheme, no `//`.
pub fn safe_next(next: Option<&str>) -> Option<String> {
    let n = next?.trim();
    if n.starts_with('/') && !n.starts_with("//") && !n.contains("\\") && !n.contains(':') && n.len() <= 512 {
        Some(n.to_owned())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_and_verify_round_trip() {
        let h = Argon2Params::FAST_FOR_TESTS.hasher();
        let phc = hash_password(&h, "correct horse battery").expect("hash");
        assert!(phc.starts_with("$argon2id$"));
        assert!(verify_password(&h, "correct horse battery", &phc));
        assert!(!verify_password(&h, "correct horse batter", &phc));
        assert!(!verify_password(&h, "anything", "not a phc string"));
        // Two hashes of the same password differ (random salt).
        assert_ne!(phc, hash_password(&h, "correct horse battery").expect("hash"));
    }

    #[test]
    fn email_and_password_policy() {
        assert_eq!(normalise_email("  Alice@Example.COM "), Some("alice@example.com".to_owned()));
        assert_eq!(normalise_email("alice"), None);
        assert_eq!(normalise_email("@example.com"), None);
        assert_eq!(normalise_email("alice@localhost"), None);
        assert!(password_ok("twelve chars!"));
        assert!(!password_ok("elevenchars"));
    }

    #[test]
    fn safe_next_rejects_open_redirects() {
        assert_eq!(safe_next(Some("/checkout/0")), Some("/checkout/0".to_owned()));
        assert_eq!(safe_next(Some("//evil.test")), None);
        assert_eq!(safe_next(Some("https://evil.test")), None);
        assert_eq!(safe_next(Some("checkout")), None);
        assert_eq!(safe_next(None), None);
    }

    #[test]
    fn cookies_carry_the_flags() {
        let c = session_cookie("abc", true);
        assert_eq!(c.name(), SESSION_COOKIE);
        assert_eq!(c.http_only(), Some(true));
        assert_eq!(c.same_site(), Some(SameSite::Lax));
        assert_eq!(c.secure(), Some(true));
        assert_eq!(c.path(), Some("/"));
        assert_eq!(c.max_age().map(|d| d.whole_seconds()), Some(SESSION_TTL_SECS as i64));
        let c = session_cookie("abc", false);
        assert_ne!(c.secure(), Some(true));
        let gone = clear_session_cookie(false);
        assert_eq!(gone.max_age().map(|d| d.whole_seconds()), Some(0));
    }
}
