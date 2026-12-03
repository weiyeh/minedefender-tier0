//! HMAC-SHA3-256 built by hand from `sha3` (BRIEF2 §3 and §5: `H((k⊕opad) ‖ H((k⊕ipad) ‖ m))`,
//! block size 136 bytes for SHA3-256), and a constant-time comparison.
//!
//! R27 allows 256-bit symmetric constructions; the webhook signature
//! `X-MD-Signature: <hex HMAC-SHA3-256(MD_PAYMENTS_WEBHOOK_SECRET, raw body)>` is
//! computed by `md-payments-sim` and verified here (`POST /webhooks/payments`) with the same
//! construction; the two crates do not depend on each other, so the 30 lines are repeated.

use sha3::{Digest, Sha3_256};

/// The SHA3-256 rate (block size) in bytes: 1600 − 2·256 bits.
pub const BLOCK_BYTES: usize = 136;

/// HMAC-SHA3-256 (RFC 2104 with SHA3-256; FIPS 198-1). A key longer than the
/// block is hashed first; a shorter one is zero-padded.
pub fn hmac_sha3_256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut k = [0u8; BLOCK_BYTES];
    if key.len() > BLOCK_BYTES {
        let digest = Sha3_256::digest(key);
        k[..32].copy_from_slice(&digest);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0u8; BLOCK_BYTES];
    let mut opad = [0u8; BLOCK_BYTES];
    for i in 0..BLOCK_BYTES {
        ipad[i] = k[i] ^ 0x36;
        opad[i] = k[i] ^ 0x5c;
    }
    let mut inner = Sha3_256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_hash = inner.finalize();
    let mut outer = Sha3_256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let mut out = [0u8; 32];
    out.copy_from_slice(&outer.finalize());
    out
}

/// Lowercase hex of [`hmac_sha3_256`]; the value of the `X-MD-Signature` header.
pub fn hmac_sha3_256_hex(key: &[u8], message: &[u8]) -> String {
    hex::encode(hmac_sha3_256(key, message))
}

/// Constant-time equality of two byte strings (length difference short-circuits,
/// which leaks only the length, never the content).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verify a hex signature over `message` under `secret` in constant time.
/// Malformed hex is a failure, never a panic.
pub fn verify_hex(secret: &[u8], message: &[u8], signature_hex: &str) -> bool {
    let Ok(given) = hex::decode(signature_hex.trim()) else {
        return false;
    };
    constant_time_eq(&given, &hmac_sha3_256(secret, message))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Known answers computed independently (Python `hmac` + `hashlib.sha3_256`):
    /// key = 0x00..0x1f, message = "Sample message for keylen<blocklen" (the NIST
    /// HMAC_SHA3-256 example), plus a short-key and an over-block-length-key case.
    #[test]
    fn known_answers() {
        let key: Vec<u8> = (0u8..32).collect();
        let msg = b"Sample message for keylen<blocklen";
        assert_eq!(hmac_sha3_256_hex(&key, msg), "4fe8e202c4f058e8dddc23d8c34e467343e23555e24fc2f025d598f558f67205");
        assert_eq!(
            hmac_sha3_256_hex(b"dev-webhook-secret", br#"{"type":"checkout.session.completed"}"#),
            "bda1c28f8ed2efb252f1a1f1780d182729bcbc8492c3ad28b4c8fad296a79c9e"
        );
        let long_key: Vec<u8> = (0u8..200).collect();
        assert_eq!(hmac_sha3_256_hex(&long_key, msg), "1090e1ea1f4d25ece8d19f0149348b304ed8f75f38caf52cf8b4653a7704f230");
    }

    #[test]
    fn verify_accepts_right_and_refuses_wrong_or_malformed() {
        let sig = hmac_sha3_256_hex(b"s", b"m");
        assert!(verify_hex(b"s", b"m", &sig));
        assert!(verify_hex(b"s", b"m", &format!(" {sig}\n")));
        assert!(!verify_hex(b"s", b"n", &sig));
        assert!(!verify_hex(b"t", b"m", &sig));
        assert!(!verify_hex(b"s", b"m", "zz"));
        assert!(!verify_hex(b"s", b"m", ""));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
        assert!(constant_time_eq(b"", b""));
    }
}
