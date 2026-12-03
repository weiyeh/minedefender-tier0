//! md-core — the shared core of MineDefender Phase 1.
//!
//! One crate holds everything the four services, the device software and the
//! acceptance suite agree on, so that no contract is implemented twice:
//!
//! * [`canon`] — canonical JSON for signing (sorted keys, no whitespace).
//! * [`pq`] — the post-quantum primitives (R27): ML-DSA-65 signatures,
//!   ML-KEM-768 + AES-256-GCM sealing, SHA3-256. The scheme sits behind this
//!   one module so it can be swapped after the Q88 study (assumption A-6).
//! * [`envelope`] — the I19 `mailbox-message` envelope (R67, R105).
//! * [`messages`] — the typed payloads of the five Phase 1 message types.
//! * [`schemas`] — the JSON schemas under `contracts/`, embedded and compiled.
//! * [`audit`] — the append-only, hash-chained audit log C02 (R46, R10).
//! * [`orecart`] / [`migrations`] — the Tier 0 OreCart C01 (R4, R21) and the
//!   additive-only migration runner every store uses.
//! * [`consent`] — the per-class switches (R7, R41, R48) and consent events.
//! * [`classify`] — registrable-domain heuristic and the class catalogue
//!   (stand-in for MDSS, R70, assumption A-5).
//! * [`identity`] — the box identity file and the Layer-1 key file (R68, A-4).
//! * [`reauth`] — the I19 re-authentication claim a box signs to recover
//!   from an expired token (R67, R68).
//! * [`time`] — RFC 3339 UTC timestamps.
//!
//! Authority: `docs/architecture/DECISIONS_LOG.md` (rulings R…), then the
//! architecture document, then `TOPOLOGY.md`; see `BRIEF.md` for the Phase 1
//! slice (R47).

pub mod audit;
pub mod canon;
pub mod classify;
pub mod consent;
pub mod envelope;
pub mod identity;
pub mod messages;
pub mod migrations;
pub mod orecart;
pub mod pq;
pub mod reauth;
pub mod schemas;
pub mod time;

pub use envelope::{Envelope, MessageType, Sender, MAX_ENVELOPE_BYTES};

/// The crate version; services report it from `GET /healthz` and the OreCart
/// miner manifest carries it as `miner_version`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Test fixtures of this crate's unit tests (hard rule 1: temp files go
/// under `$S/tmp`, never `/tmp`).
#[cfg(test)]
pub(crate) mod test_support {
    use std::path::{Path, PathBuf};

    /// A unique directory under `$S/tmp/md-core-tests`, removed when the
    /// guard drops (also when the test panics).
    pub(crate) struct TestDir(PathBuf);

    impl TestDir {
        /// Create `$S/tmp/md-core-tests/<tag>-<uuid>`.
        pub(crate) fn new(tag: &str) -> Self {
            let base = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tmp/md-core-tests"));
            let dir = base.join(format!("{tag}-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
            Self(dir)
        }
    }

    impl std::ops::Deref for TestDir {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
