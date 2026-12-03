//! Post-quantum primitives (R27 "every encryption scheme must be
//! quantum-resistant", REQ-SEC-04).
//!
//! * Signatures: ML-DSA-65 (FIPS 204, `ml-dsa` crate) — [`SigningKey`],
//!   [`VerifyingKey`], [`Signature`], and the JSON [`SignatureBlock`]
//!   `{ "alg": "ML-DSA-65", "key_id": <sha3-256 hex of the verifying key>, "sig": <base64> }`.
//! * Key establishment + content encryption: ML-KEM-768 (FIPS 203, `ml-kem`)
//!   with AES-256-GCM — [`seal`] / [`open`] and the JSON [`Sealed`]
//!   `{ "alg": "ML-KEM-768+AES-256-GCM", "kem_ct", "nonce", "ct" }`.
//!   The AES key is `SHA3-256(shared_secret || "md-seal-v1")`.
//! * Symmetric content encryption under a caller-held 256-bit key:
//!   AES-256-GCM — [`seal_symmetric`] / [`open_symmetric`] and the JSON
//!   [`SymmetricSealed`] `{ "alg": "AES-256-GCM", "nonce", "ct" }` (the I11
//!   migration bundle, R116 stand-in A-15; R27 allows 256-bit symmetric
//!   constructions). Additive, build increment 2.
//! * Hashing: SHA3-256 — [`sha3_256`], [`sha3_256_hex`].
//! * Randomness: the operating-system RNG (`rand::rngs::SysRng`) for every
//!   seed, nonce and pseudonym; `rand::rng()` (OS-seeded CSPRNG) feeds the
//!   KEM encapsulation.
//!
//! Nothing classical is used anywhere (no Ed25519, RSA, SHA-1 or MD5).
//! Assumption A-6: the algorithm choice is a Phase 1 stand-in pending the
//! Q40/Q88 study; the type names keep the scheme behind this one module so it
//! can be swapped.
//!
//! Serialisation: keys and signatures (de)serialise as base64 strings. A
//! signing key serialises as its 32-byte seed, a KEM keypair as its 64-byte
//! seed, public keys as their FIPS encodings.

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit as _};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use ml_dsa::{KeyExport as _, Keypair as _, MlDsa65, Signer as _, Verifier as _};
use ml_kem::{Decapsulate as _, Encapsulate as _, MlKem768, TryKeyInit as _};
use rand::TryRng as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha3::{Digest, Sha3_256};
use std::fmt;

/// Signature algorithm name carried in every `signature` / `head_signature`.
pub const SIG_ALG: &str = "ML-DSA-65";
/// KEM algorithm name (informational; the sealed payload names the combination).
pub const KEM_ALG: &str = "ML-KEM-768";
/// Algorithm name carried in every `sealed_payload.alg`.
pub const SEAL_ALG: &str = "ML-KEM-768+AES-256-GCM";
/// Domain-separation string mixed into the AES key derivation.
pub const SEAL_DOMAIN: &[u8] = b"md-seal-v1";
/// Algorithm name carried in every [`SymmetricSealed`] payload.
pub const SYMMETRIC_SEAL_ALG: &str = "AES-256-GCM";
/// Size in bytes of a [`seal_symmetric`] key (the I11 migration key).
pub const SYMMETRIC_KEY_BYTES: usize = 32;

/// Size in bytes of an ML-DSA-65 signing-key seed.
pub const SIG_SEED_BYTES: usize = 32;
/// Size in bytes of an ML-KEM-768 keypair seed (d || z).
pub const KEM_SEED_BYTES: usize = 64;
/// AES-GCM nonce size.
pub const NONCE_BYTES: usize = 12;

/// Typed errors of this module. No `unwrap` on anything that arrived over an
/// interface: malformed keys, signatures and ciphertexts all land here.
#[derive(Debug, thiserror::Error)]
pub enum PqError {
    /// Base64 text could not be decoded.
    #[error("invalid base64: {0}")]
    Base64(#[from] base64::DecodeError),
    /// A key had the wrong length or encoding.
    #[error("invalid {0} key")]
    InvalidKey(&'static str),
    /// A signature had the wrong length or encoding.
    #[error("malformed {}", SIG_ALG)]
    InvalidSignature,
    /// The signature does not verify under the given key.
    #[error("{} signature does not verify", SIG_ALG)]
    VerifyFailed,
    /// The `alg` field names another scheme.
    #[error("algorithm mismatch: expected {expected}, got {got}")]
    AlgorithmMismatch { expected: &'static str, got: String },
    /// The `key_id` field names another verifying key.
    #[error("key_id mismatch: expected {expected}, got {got}")]
    KeyIdMismatch { expected: String, got: String },
    /// The KEM ciphertext or nonce had the wrong length.
    #[error("invalid sealed payload: {0}")]
    InvalidCiphertext(&'static str),
    /// AES-GCM authentication failed (tampered or wrong recipient).
    #[error("sealed payload does not open (wrong key or tampered)")]
    OpenFailed,
    /// The operating-system RNG failed.
    #[error("os rng failure: {0}")]
    Rng(String),
    /// Signing failed (never expected with ML-DSA deterministic signing).
    #[error("signing failed: {0}")]
    Sign(String),
}

// ---------------------------------------------------------------------------
// Hashing and randomness
// ---------------------------------------------------------------------------

/// SHA3-256 of `data`.
pub fn sha3_256(data: &[u8]) -> [u8; 32] {
    let digest = Sha3_256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(digest.as_slice());
    out
}

/// Lowercase hex SHA3-256 of `data`.
pub fn sha3_256_hex(data: &[u8]) -> String {
    hex::encode(sha3_256(data))
}

/// `N` bytes from the operating-system RNG.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], PqError> {
    let mut out = [0u8; N];
    rand::rngs::SysRng
        .try_fill_bytes(&mut out)
        .map_err(|e| PqError::Rng(e.to_string()))?;
    Ok(out)
}

fn b64_fixed<const N: usize>(s: &str, what: &'static str) -> Result<[u8; N], PqError> {
    let bytes = B64.decode(s)?;
    let arr: [u8; N] = bytes.try_into().map_err(|_| PqError::InvalidKey(what))?;
    Ok(arr)
}

fn serialize_b64<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&B64.encode(bytes))
}

// ---------------------------------------------------------------------------
// ML-DSA-65 signatures
// ---------------------------------------------------------------------------

/// An ML-DSA-65 signing key (R27). Serialises as the base64 of its 32-byte seed.
#[derive(Clone)]
pub struct SigningKey {
    inner: ml_dsa::SigningKey<MlDsa65>,
    seed: [u8; SIG_SEED_BYTES],
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningKey").field("key_id", &self.verifying_key().key_id()).finish()
    }
}

impl SigningKey {
    /// Generate a fresh key from the OS RNG.
    pub fn generate() -> Result<Self, PqError> {
        Ok(Self::from_seed(&random_bytes::<SIG_SEED_BYTES>()?))
    }

    /// Rebuild the key from its 32-byte seed.
    pub fn from_seed(seed: &[u8; SIG_SEED_BYTES]) -> Self {
        let inner = ml_dsa::SigningKey::<MlDsa65>::from_seed(&ml_dsa::Seed::from(*seed));
        Self { inner, seed: *seed }
    }

    /// The 32-byte seed (the key's canonical secret encoding).
    pub fn seed(&self) -> &[u8; SIG_SEED_BYTES] {
        &self.seed
    }

    /// The matching verifying key.
    pub fn verifying_key(&self) -> VerifyingKey {
        VerifyingKey { inner: self.inner.verifying_key() }
    }

    /// `key_id` of the matching verifying key.
    pub fn key_id(&self) -> String {
        self.verifying_key().key_id()
    }

    /// Sign `msg` (deterministic ML-DSA-65, empty context).
    pub fn sign(&self, msg: &[u8]) -> Result<Signature, PqError> {
        let sig = self.inner.try_sign(msg).map_err(|e| PqError::Sign(e.to_string()))?;
        Ok(Signature { inner: sig })
    }

    /// Base64 of the seed.
    pub fn to_base64(&self) -> String {
        B64.encode(self.seed)
    }

    /// Parse a base64 seed.
    pub fn from_base64(s: &str) -> Result<Self, PqError> {
        Ok(Self::from_seed(&b64_fixed::<SIG_SEED_BYTES>(s, "ML-DSA-65 signing")?))
    }
}

impl Serialize for SigningKey {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serialize_b64(&self.seed, s)
    }
}

impl<'de> Deserialize<'de> for SigningKey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_base64(&s).map_err(serde::de::Error::custom)
    }
}

/// An ML-DSA-65 verifying key. Serialises as base64 of its FIPS 204 encoding
/// (1952 bytes); [`VerifyingKey::key_id`] is the hex SHA3-256 of that encoding.
#[derive(Clone, PartialEq)]
pub struct VerifyingKey {
    inner: ml_dsa::VerifyingKey<MlDsa65>,
}

impl fmt::Debug for VerifyingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerifyingKey").field("key_id", &self.key_id()).finish()
    }
}

impl VerifyingKey {
    /// FIPS 204 encoding of the key.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.inner.encode().as_slice().to_vec()
    }

    /// Decode a FIPS 204 encoded key.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, PqError> {
        let inner = ml_dsa::VerifyingKey::<MlDsa65>::new_from_slice(bytes)
            .map_err(|_| PqError::InvalidKey("ML-DSA-65 verifying"))?;
        Ok(Self { inner })
    }

    /// Hex SHA3-256 of the encoded key; the `key_id` of every signature block.
    pub fn key_id(&self) -> String {
        sha3_256_hex(&self.to_bytes())
    }

    /// Verify `sig` over `msg`.
    pub fn verify(&self, msg: &[u8], sig: &Signature) -> Result<(), PqError> {
        self.inner.verify(msg, &sig.inner).map_err(|_| PqError::VerifyFailed)
    }

    /// Base64 of the encoded key.
    pub fn to_base64(&self) -> String {
        B64.encode(self.to_bytes())
    }

    /// Parse a base64 encoded key.
    pub fn from_base64(s: &str) -> Result<Self, PqError> {
        Self::from_bytes(&B64.decode(s)?)
    }
}

impl Serialize for VerifyingKey {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serialize_b64(&self.to_bytes(), s)
    }
}

impl<'de> Deserialize<'de> for VerifyingKey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_base64(&s).map_err(serde::de::Error::custom)
    }
}

/// An ML-DSA-65 signature (3309 bytes). Serialises as base64.
#[derive(Clone, PartialEq)]
pub struct Signature {
    inner: ml_dsa::Signature<MlDsa65>,
}

impl fmt::Debug for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Signature({}…)", &self.to_base64()[..16])
    }
}

impl Signature {
    /// FIPS 204 encoding of the signature.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.inner.encode().as_slice().to_vec()
    }

    /// Decode a FIPS 204 encoded signature.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, PqError> {
        let inner = ml_dsa::Signature::<MlDsa65>::try_from(bytes).map_err(|_| PqError::InvalidSignature)?;
        Ok(Self { inner })
    }

    /// Base64 of the encoded signature.
    pub fn to_base64(&self) -> String {
        B64.encode(self.to_bytes())
    }

    /// Parse a base64 encoded signature.
    pub fn from_base64(s: &str) -> Result<Self, PqError> {
        Self::from_bytes(&B64.decode(s)?)
    }
}

impl Serialize for Signature {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serialize_b64(&self.to_bytes(), s)
    }
}

impl<'de> Deserialize<'de> for Signature {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_base64(&s).map_err(serde::de::Error::custom)
    }
}

/// The JSON signature block `{ "alg", "key_id", "sig" }` used by the envelope
/// (`signature`) and the anchor record (`head_signature`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureBlock {
    /// Always [`SIG_ALG`].
    pub alg: String,
    /// Hex SHA3-256 of the signer's encoded verifying key.
    pub key_id: String,
    /// Base64 ML-DSA-65 signature.
    pub sig: String,
}

impl SignatureBlock {
    /// Sign `msg` with `key` and fill in `alg` and `key_id`.
    pub fn sign(key: &SigningKey, msg: &[u8]) -> Result<Self, PqError> {
        Ok(Self { alg: SIG_ALG.to_string(), key_id: key.key_id(), sig: key.sign(msg)?.to_base64() })
    }

    /// Verify the block over `msg` with `key`: `alg` must be ML-DSA-65,
    /// `key_id` must be `key`'s, and the signature must verify.
    pub fn verify(&self, key: &VerifyingKey, msg: &[u8]) -> Result<(), PqError> {
        if self.alg != SIG_ALG {
            return Err(PqError::AlgorithmMismatch { expected: SIG_ALG, got: self.alg.clone() });
        }
        let expected = key.key_id();
        if self.key_id != expected {
            return Err(PqError::KeyIdMismatch { expected, got: self.key_id.clone() });
        }
        key.verify(msg, &Signature::from_base64(&self.sig)?)
    }
}

// ---------------------------------------------------------------------------
// ML-KEM-768 + AES-256-GCM sealing
// ---------------------------------------------------------------------------

/// An ML-KEM-768 keypair (decapsulation + encapsulation key). Serialises as the
/// base64 of its 64-byte seed; clone by re-deriving from the seed.
pub struct KemKeypair {
    seed: [u8; KEM_SEED_BYTES],
    dk: ml_kem::DecapsulationKey<MlKem768>,
}

impl Clone for KemKeypair {
    fn clone(&self) -> Self {
        Self::from_seed(&self.seed)
    }
}

impl fmt::Debug for KemKeypair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KemKeypair").field("public_key", &self.public_key()).finish()
    }
}

impl KemKeypair {
    /// Generate a fresh keypair from the OS RNG.
    pub fn generate() -> Result<Self, PqError> {
        Ok(Self::from_seed(&random_bytes::<KEM_SEED_BYTES>()?))
    }

    /// Rebuild the keypair from its 64-byte seed.
    pub fn from_seed(seed: &[u8; KEM_SEED_BYTES]) -> Self {
        let dk = ml_kem::DecapsulationKey::<MlKem768>::from_seed(ml_kem::Seed::from(*seed));
        Self { seed: *seed, dk }
    }

    /// The 64-byte seed (the keypair's canonical secret encoding).
    pub fn seed(&self) -> &[u8; KEM_SEED_BYTES] {
        &self.seed
    }

    /// The public (encapsulation) key.
    pub fn public_key(&self) -> KemPublicKey {
        KemPublicKey { inner: self.dk.encapsulation_key().clone() }
    }

    /// Base64 of the seed.
    pub fn to_base64(&self) -> String {
        B64.encode(self.seed)
    }

    /// Parse a base64 seed.
    pub fn from_base64(s: &str) -> Result<Self, PqError> {
        Ok(Self::from_seed(&b64_fixed::<KEM_SEED_BYTES>(s, "ML-KEM-768 decapsulation")?))
    }

    fn decapsulate(&self, ct: &[u8]) -> Result<[u8; 32], PqError> {
        let shared = self.dk.decapsulate_slice(ct).map_err(|_| PqError::InvalidCiphertext("kem_ct length"))?;
        let mut out = [0u8; 32];
        out.copy_from_slice(shared.as_slice());
        Ok(out)
    }
}

impl Serialize for KemKeypair {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serialize_b64(&self.seed, s)
    }
}

impl<'de> Deserialize<'de> for KemKeypair {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_base64(&s).map_err(serde::de::Error::custom)
    }
}

/// An ML-KEM-768 encapsulation (public) key. Serialises as base64 of its
/// FIPS 203 encoding (1184 bytes).
#[derive(Clone, PartialEq, Eq)]
pub struct KemPublicKey {
    inner: ml_kem::EncapsulationKey<MlKem768>,
}

impl fmt::Debug for KemPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "KemPublicKey({}…)", &self.to_base64()[..16])
    }
}

impl KemPublicKey {
    /// FIPS 203 encoding of the key.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.inner.to_bytes().as_slice().to_vec()
    }

    /// Decode a FIPS 203 encoded key.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, PqError> {
        let inner = ml_kem::EncapsulationKey::<MlKem768>::new_from_slice(bytes)
            .map_err(|_| PqError::InvalidKey("ML-KEM-768 encapsulation"))?;
        Ok(Self { inner })
    }

    /// Base64 of the encoded key.
    pub fn to_base64(&self) -> String {
        B64.encode(self.to_bytes())
    }

    /// Parse a base64 encoded key.
    pub fn from_base64(s: &str) -> Result<Self, PqError> {
        Self::from_bytes(&B64.decode(s)?)
    }

    /// Hex SHA3-256 of the encoded key (informational identifier).
    pub fn key_id(&self) -> String {
        sha3_256_hex(&self.to_bytes())
    }

    fn encapsulate(&self) -> (Vec<u8>, [u8; 32]) {
        let (ct, shared) = self.inner.encapsulate_with_rng(&mut rand::rng());
        let mut out = [0u8; 32];
        out.copy_from_slice(shared.as_slice());
        (ct.as_slice().to_vec(), out)
    }
}

impl Serialize for KemPublicKey {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serialize_b64(&self.to_bytes(), s)
    }
}

impl<'de> Deserialize<'de> for KemPublicKey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::from_base64(&s).map_err(serde::de::Error::custom)
    }
}

/// A sealed payload exactly as the envelope carries it (BRIEF "The envelope").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sealed {
    /// Always [`SEAL_ALG`].
    pub alg: String,
    /// Base64 ML-KEM-768 ciphertext (1088 bytes).
    pub kem_ct: String,
    /// Base64 AES-GCM nonce (12 bytes).
    pub nonce: String,
    /// Base64 AES-256-GCM ciphertext with the 16-byte tag appended.
    pub ct: String,
}

/// Derive the AES-256-GCM key from the KEM shared secret:
/// `SHA3-256(shared_secret || "md-seal-v1")`.
fn derive_aes_key(shared: &[u8; 32]) -> [u8; 32] {
    let mut input = Vec::with_capacity(32 + SEAL_DOMAIN.len());
    input.extend_from_slice(shared);
    input.extend_from_slice(SEAL_DOMAIN);
    sha3_256(&input)
}

/// Seal `plaintext` to `recipient` (R27): fresh ML-KEM-768 encapsulation, AES
/// key derived from the shared secret, random 96-bit nonce, no associated data.
pub fn seal(recipient: &KemPublicKey, plaintext: &[u8]) -> Result<Sealed, PqError> {
    let (kem_ct, shared) = recipient.encapsulate();
    let key = derive_aes_key(&shared);
    let nonce_bytes = random_bytes::<NONCE_BYTES>()?;
    let cipher = Aes256Gcm::new(&aes_gcm::Key::<Aes256Gcm>::from(key));
    let nonce = aes_gcm::Nonce::from(nonce_bytes);
    let ct = cipher
        .encrypt(&nonce, Payload { msg: plaintext, aad: b"" })
        .map_err(|_| PqError::Sign("aes-gcm encrypt".into()))?;
    Ok(Sealed { alg: SEAL_ALG.to_string(), kem_ct: B64.encode(kem_ct), nonce: B64.encode(nonce_bytes), ct: B64.encode(ct) })
}

/// Open a [`Sealed`] payload with the recipient's keypair. Any tampering with
/// `kem_ct`, `nonce` or `ct`, or a different recipient key, yields
/// [`PqError::OpenFailed`] (or an earlier decoding error).
pub fn open(recipient: &KemKeypair, sealed: &Sealed) -> Result<Vec<u8>, PqError> {
    if sealed.alg != SEAL_ALG {
        return Err(PqError::AlgorithmMismatch { expected: SEAL_ALG, got: sealed.alg.clone() });
    }
    let kem_ct = B64.decode(&sealed.kem_ct)?;
    let nonce_vec = B64.decode(&sealed.nonce)?;
    let nonce_bytes: [u8; NONCE_BYTES] =
        nonce_vec.try_into().map_err(|_| PqError::InvalidCiphertext("nonce length"))?;
    let ct = B64.decode(&sealed.ct)?;
    let shared = recipient.decapsulate(&kem_ct)?;
    let key = derive_aes_key(&shared);
    let cipher = Aes256Gcm::new(&aes_gcm::Key::<Aes256Gcm>::from(key));
    let nonce = aes_gcm::Nonce::from(nonce_bytes);
    cipher.decrypt(&nonce, Payload { msg: &ct, aad: b"" }).map_err(|_| PqError::OpenFailed)
}

// ---------------------------------------------------------------------------
// AES-256-GCM under a caller-held key (I11 migration bundle, A-15)
// ---------------------------------------------------------------------------

/// A payload sealed under a caller-held 256-bit key
/// (`{ "alg": "AES-256-GCM", "nonce", "ct" }`): the encrypted I11
/// migration bundle (R116; R26 stand-in A-15: the key is random, shown once
/// to the customer and kept by nobody else). Closed shape.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SymmetricSealed {
    /// Always [`SYMMETRIC_SEAL_ALG`].
    pub alg: String,
    /// Base64 AES-GCM nonce (12 bytes, fresh from the OS RNG per call).
    pub nonce: String,
    /// Base64 AES-256-GCM ciphertext with the 16-byte tag appended.
    pub ct: String,
}

/// Seal `plaintext` under `key` with AES-256-GCM and a random 96-bit nonce,
/// no associated data (R27: a 256-bit symmetric construction; nothing
/// classical). The caller owns the key; this module never stores it.
pub fn seal_symmetric(key: &[u8; SYMMETRIC_KEY_BYTES], plaintext: &[u8]) -> Result<SymmetricSealed, PqError> {
    let nonce_bytes = random_bytes::<NONCE_BYTES>()?;
    let cipher = Aes256Gcm::new(&aes_gcm::Key::<Aes256Gcm>::from(*key));
    let nonce = aes_gcm::Nonce::from(nonce_bytes);
    let ct = cipher
        .encrypt(&nonce, Payload { msg: plaintext, aad: b"" })
        .map_err(|_| PqError::Sign("aes-gcm encrypt".into()))?;
    Ok(SymmetricSealed { alg: SYMMETRIC_SEAL_ALG.to_string(), nonce: B64.encode(nonce_bytes), ct: B64.encode(ct) })
}

/// Open a [`SymmetricSealed`] payload with `key`. A wrong key or any
/// tampering with `nonce` or `ct` yields [`PqError::OpenFailed`]; another
/// `alg` yields [`PqError::AlgorithmMismatch`]; a malformed nonce
/// [`PqError::InvalidCiphertext`]. No `unwrap` on the untrusted fields.
pub fn open_symmetric(key: &[u8; SYMMETRIC_KEY_BYTES], sealed: &SymmetricSealed) -> Result<Vec<u8>, PqError> {
    if sealed.alg != SYMMETRIC_SEAL_ALG {
        return Err(PqError::AlgorithmMismatch { expected: SYMMETRIC_SEAL_ALG, got: sealed.alg.clone() });
    }
    let nonce_vec = B64.decode(&sealed.nonce)?;
    let nonce_bytes: [u8; NONCE_BYTES] =
        nonce_vec.try_into().map_err(|_| PqError::InvalidCiphertext("nonce length"))?;
    let ct = B64.decode(&sealed.ct)?;
    let cipher = Aes256Gcm::new(&aes_gcm::Key::<Aes256Gcm>::from(*key));
    let nonce = aes_gcm::Nonce::from(nonce_bytes);
    cipher.decrypt(&nonce, Payload { msg: &ct, aad: b"" }).map_err(|_| PqError::OpenFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flip_bit_b64(s: &str) -> String {
        let mut bytes = B64.decode(s).expect("b64");
        let mid = bytes.len() / 2;
        bytes[mid] ^= 0x01;
        B64.encode(bytes)
    }

    #[test]
    fn sha3_known_answer() {
        assert_eq!(sha3_256_hex(b"abc"), "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532");
    }

    #[test]
    fn sign_verify_round_trip_and_key_id() {
        let sk = SigningKey::generate().expect("gen");
        let vk = sk.verifying_key();
        let sig = sk.sign(b"hello").expect("sign");
        vk.verify(b"hello", &sig).expect("verify");
        assert_eq!(vk.key_id(), sha3_256_hex(&vk.to_bytes()));
        assert_eq!(vk.key_id().len(), 64);
        assert_eq!(sk.key_id(), vk.key_id());
    }

    #[test]
    fn verify_fails_on_wrong_message_wrong_key_and_tampered_sig() {
        let sk = SigningKey::generate().expect("gen");
        let vk = sk.verifying_key();
        let sig = sk.sign(b"hello").expect("sign");
        assert!(matches!(vk.verify(b"hellp", &sig), Err(PqError::VerifyFailed)));
        let other = SigningKey::generate().expect("gen").verifying_key();
        assert!(matches!(other.verify(b"hello", &sig), Err(PqError::VerifyFailed)));
        let tampered = Signature::from_base64(&flip_bit_b64(&sig.to_base64())).expect("decode");
        assert!(vk.verify(b"hello", &tampered).is_err());
    }

    #[test]
    fn keys_and_signatures_round_trip_through_base64_and_serde() {
        let sk = SigningKey::generate().expect("gen");
        let sk2 = SigningKey::from_base64(&sk.to_base64()).expect("sk");
        assert_eq!(sk.seed(), sk2.seed());
        let vk = sk.verifying_key();
        let vk2 = VerifyingKey::from_base64(&vk.to_base64()).expect("vk");
        assert_eq!(vk, vk2);
        let sig = sk.sign(b"m").expect("sign");
        let sig_json = serde_json::to_string(&sig).expect("ser");
        let sig2: Signature = serde_json::from_str(&sig_json).expect("de");
        assert_eq!(sig, sig2);
        let vk_json = serde_json::to_string(&vk).expect("ser");
        assert!(vk_json.starts_with('"'));
        let vk3: VerifyingKey = serde_json::from_str(&vk_json).expect("de");
        vk3.verify(b"m", &sig2).expect("verify after serde");
        let sk_json = serde_json::to_string(&sk).expect("ser");
        let sk3: SigningKey = serde_json::from_str(&sk_json).expect("de");
        assert_eq!(sk3.key_id(), sk.key_id());
    }

    #[test]
    fn malformed_keys_and_signatures_are_typed_errors() {
        assert!(matches!(VerifyingKey::from_base64("not base64!"), Err(PqError::Base64(_))));
        assert!(matches!(VerifyingKey::from_bytes(&[1, 2, 3]), Err(PqError::InvalidKey(_))));
        assert!(matches!(Signature::from_bytes(&[0u8; 10]), Err(PqError::InvalidSignature)));
        assert!(matches!(SigningKey::from_base64(&B64.encode([0u8; 31])), Err(PqError::InvalidKey(_))));
        assert!(matches!(KemKeypair::from_base64(&B64.encode([0u8; 63])), Err(PqError::InvalidKey(_))));
        assert!(matches!(KemPublicKey::from_bytes(&[0u8; 5]), Err(PqError::InvalidKey(_))));
    }

    #[test]
    fn signature_block_signs_and_verifies() {
        let sk = SigningKey::generate().expect("gen");
        let block = SignatureBlock::sign(&sk, b"payload").expect("sign");
        assert_eq!(block.alg, SIG_ALG);
        assert_eq!(block.key_id, sk.key_id());
        block.verify(&sk.verifying_key(), b"payload").expect("verify");
        assert!(matches!(block.verify(&sk.verifying_key(), b"other"), Err(PqError::VerifyFailed)));
        let other = SigningKey::generate().expect("gen").verifying_key();
        assert!(matches!(block.verify(&other, b"payload"), Err(PqError::KeyIdMismatch { .. })));
        let mut bad_alg = block.clone();
        bad_alg.alg = "Ed25519".into();
        assert!(matches!(bad_alg.verify(&sk.verifying_key(), b"payload"), Err(PqError::AlgorithmMismatch { .. })));
        let json = serde_json::to_value(&block).expect("ser");
        assert_eq!(json["alg"], "ML-DSA-65");
        assert!(json.get("key_id").is_some() && json.get("sig").is_some());
    }

    #[test]
    fn seal_open_round_trip() {
        let kem = KemKeypair::generate().expect("gen");
        let sealed = seal(&kem.public_key(), b"secret plaintext").expect("seal");
        assert_eq!(sealed.alg, SEAL_ALG);
        assert_eq!(B64.decode(&sealed.kem_ct).expect("b64").len(), 1088);
        assert_eq!(B64.decode(&sealed.nonce).expect("b64").len(), NONCE_BYTES);
        assert_eq!(B64.decode(&sealed.ct).expect("b64").len(), 16 + 16);
        assert_eq!(open(&kem, &sealed).expect("open"), b"secret plaintext");
        // Serde shape is exactly the brief's JSON.
        let json = serde_json::to_value(&sealed).expect("ser");
        let keys: Vec<&String> = json.as_object().expect("obj").keys().collect();
        assert_eq!(keys, ["alg", "ct", "kem_ct", "nonce"]);
        let back: Sealed = serde_json::from_value(json).expect("de");
        assert_eq!(back, sealed);
    }

    #[test]
    fn seal_is_randomised_per_call() {
        let kem = KemKeypair::generate().expect("gen");
        let a = seal(&kem.public_key(), b"x").expect("seal");
        let b = seal(&kem.public_key(), b"x").expect("seal");
        assert_ne!(a.kem_ct, b.kem_ct);
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ct, b.ct);
    }

    #[test]
    fn open_fails_on_tamper_or_wrong_recipient() {
        let kem = KemKeypair::generate().expect("gen");
        let sealed = seal(&kem.public_key(), b"secret").expect("seal");
        let mut t = sealed.clone();
        t.ct = flip_bit_b64(&sealed.ct);
        assert!(matches!(open(&kem, &t), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.nonce = flip_bit_b64(&sealed.nonce);
        assert!(matches!(open(&kem, &t), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.kem_ct = flip_bit_b64(&sealed.kem_ct);
        assert!(matches!(open(&kem, &t), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.alg = "RSA-OAEP".into();
        assert!(matches!(open(&kem, &t), Err(PqError::AlgorithmMismatch { .. })));
        let mut t = sealed.clone();
        t.kem_ct = B64.encode([0u8; 7]);
        assert!(matches!(open(&kem, &t), Err(PqError::InvalidCiphertext(_))));
        let other = KemKeypair::generate().expect("gen");
        assert!(matches!(open(&other, &sealed), Err(PqError::OpenFailed)));
    }

    #[test]
    fn kem_keys_round_trip_through_base64_and_serde() {
        let kem = KemKeypair::generate().expect("gen");
        let kem2 = KemKeypair::from_base64(&kem.to_base64()).expect("kem");
        assert_eq!(kem.public_key(), kem2.public_key());
        let pk_json = serde_json::to_string(&kem.public_key()).expect("ser");
        let pk: KemPublicKey = serde_json::from_str(&pk_json).expect("de");
        assert_eq!(pk.to_bytes().len(), 1184);
        let sealed = seal(&pk, b"via serde").expect("seal");
        let kem3: KemKeypair = serde_json::from_str(&serde_json::to_string(&kem).expect("ser")).expect("de");
        assert_eq!(open(&kem3, &sealed).expect("open"), b"via serde");
        assert_eq!(open(&kem.clone(), &sealed).expect("open"), b"via serde");
    }

    #[test]
    fn random_bytes_differ() {
        let a = random_bytes::<32>().expect("rng");
        let b = random_bytes::<32>().expect("rng");
        assert_ne!(a, b);
    }

    #[test]
    fn symmetric_seal_open_round_trip_with_the_brief_shape() {
        let key = random_bytes::<SYMMETRIC_KEY_BYTES>().expect("rng");
        let sealed = seal_symmetric(&key, b"migration bundle plaintext").expect("seal");
        assert_eq!(sealed.alg, "AES-256-GCM");
        assert_eq!(B64.decode(&sealed.nonce).expect("b64").len(), NONCE_BYTES);
        assert_eq!(B64.decode(&sealed.ct).expect("b64").len(), 26 + 16, "ciphertext plus the 16-byte tag");
        assert_eq!(open_symmetric(&key, &sealed).expect("open"), b"migration bundle plaintext");
        let json = serde_json::to_value(&sealed).expect("ser");
        let keys: Vec<&String> = json.as_object().expect("obj").keys().collect();
        assert_eq!(keys, ["alg", "ct", "nonce"]);
        let back: SymmetricSealed = serde_json::from_value(json).expect("de");
        assert_eq!(back, sealed);
        assert!(serde_json::from_str::<SymmetricSealed>(r#"{"alg":"AES-256-GCM","nonce":"AA==","ct":"AA==","kem_ct":"x"}"#).is_err(), "closed shape");
    }

    #[test]
    fn symmetric_seal_is_randomised_per_call_and_empty_plaintext_works() {
        let key = random_bytes::<SYMMETRIC_KEY_BYTES>().expect("rng");
        let a = seal_symmetric(&key, b"x").expect("seal");
        let b = seal_symmetric(&key, b"x").expect("seal");
        assert_ne!(a.nonce, b.nonce);
        assert_ne!(a.ct, b.ct);
        let empty = seal_symmetric(&key, b"").expect("seal");
        assert_eq!(open_symmetric(&key, &empty).expect("open"), b"");
    }

    #[test]
    fn symmetric_open_fails_on_wrong_key_tamper_or_other_alg() {
        let key = random_bytes::<SYMMETRIC_KEY_BYTES>().expect("rng");
        let sealed = seal_symmetric(&key, b"secret").expect("seal");
        let other = random_bytes::<SYMMETRIC_KEY_BYTES>().expect("rng");
        assert!(matches!(open_symmetric(&other, &sealed), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.ct = flip_bit_b64(&sealed.ct);
        assert!(matches!(open_symmetric(&key, &t), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.nonce = flip_bit_b64(&sealed.nonce);
        assert!(matches!(open_symmetric(&key, &t), Err(PqError::OpenFailed)));
        let mut t = sealed.clone();
        t.nonce = B64.encode([0u8; 5]);
        assert!(matches!(open_symmetric(&key, &t), Err(PqError::InvalidCiphertext(_))));
        let mut t = sealed.clone();
        t.alg = "AES-128-CBC".into();
        assert!(matches!(open_symmetric(&key, &t), Err(PqError::AlgorithmMismatch { .. })));
        let mut t = sealed.clone();
        t.ct = "not base64!".into();
        assert!(matches!(open_symmetric(&key, &t), Err(PqError::Base64(_))));
    }
}
