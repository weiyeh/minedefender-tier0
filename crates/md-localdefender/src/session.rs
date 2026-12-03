//! The box's mailbox session: `mailbox_id`, bearer token and Layer-1's
//! public keys, persisted in `$MD_DATA_DIR/mailbox_session.json`.
//!
//! R67: the mailbox is keyed and its token rotates; R105: the `mailbox_id`
//! is held only here, by the mailbox and by Layer-1 — it is never put into a
//! message payload, a telemetry label or an education prompt.

use md_core::pq::{KemPublicKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

/// Typed errors of session persistence.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// Filesystem failure.
    #[error("{path}: {source}")]
    Io {
        /// The path.
        path: String,
        /// The error.
        #[source]
        source: io::Error,
    },
    /// The file is not a session.
    #[error("session file {path} is not valid: {source}")]
    Json {
        /// The path.
        path: String,
        /// The error.
        #[source]
        source: serde_json::Error,
    },
}

/// The persisted session.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MailboxSession {
    /// `mbx_<uuid v4>` assigned at setup.
    pub mailbox_id: String,
    /// Current bearer token.
    pub token: String,
    /// RFC 3339 expiry of `token`.
    pub token_expires_at: String,
    /// Layer-1's ML-DSA-65 verifying key (verifies `service.reply` envelopes).
    pub layer1_sig_pubkey: VerifyingKey,
    /// Layer-1's ML-KEM-768 public key (every payload is sealed to it, R27).
    pub layer1_kem_pubkey: KemPublicKey,
    /// RFC 3339 time of setup.
    pub registered_at: String,
}

fn io_err(path: &Path, source: io::Error) -> SessionError {
    SessionError::Io { path: path.display().to_string(), source }
}

impl MailboxSession {
    /// Load the session at `path`; `Ok(None)` when the file does not exist.
    pub fn load(path: &Path) -> Result<Option<Self>, SessionError> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|source| SessionError::Json { path: path.display().to_string(), source }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_err(path, e)),
        }
    }

    /// Write the session atomically (temp file + rename, mode 0600). No
    /// fsync: a crash loses at most the latest rotation, which the next
    /// 401 repairs.
    pub fn save(&self, path: &Path) -> Result<(), SessionError> {
        use std::io::Write as _;
        let json = serde_json::to_vec_pretty(self).map_err(|source| SessionError::Json { path: path.display().to_string(), source })?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
            }
        }
        let tmp = path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
        {
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt as _;
                opts.mode(0o600);
            }
            let mut f = opts.open(&tmp).map_err(|e| io_err(&tmp, e))?;
            f.write_all(&json).map_err(|e| io_err(&tmp, e))?;
        }
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            io_err(path, e)
        })
    }
}
