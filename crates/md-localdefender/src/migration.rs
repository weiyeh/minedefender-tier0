//! The I11 migration bundle (R116: "all data gathered will be held in a
//! separate container which can be easily migrated to the LocalDefender";
//! R6; `contracts/I11/README.md`, `bundle/migration_bundle.schema.json`).
//!
//! * [`export_bundle`] (`POST /v1/account/export`): appends
//!   `bundle.exported { bundle_id, chain_length }` (so the exported chain
//!   ends with the record of its own export), snapshots the three SQLite
//!   stores with the SQLite backup API (WAL content included, each under its
//!   store's lock), packs identity, mailbox session and switchboard with them
//!   into the closed manifest, validates it against the schema and seals it
//!   with AES-256-GCM under a fresh random 32-byte **migration key** from
//!   the OS RNG (`md_core::pq::seal_symmetric`, R27). The key is returned
//!   once and kept by nobody (R26 zero-knowledge; stand-in A-15). The
//!   manifest carries `sha3-256(pseudonym)`, never the pseudonym (R24);
//!   the pseudonym travels only inside the sealed `identity.json`.
//! * [`import_bundle`] (`POST /v1/account/import`): allowed only on a box
//!   without an identity (`MD_AWAIT_IMPORT=true`, R81); opens the bundle,
//!   validates the manifest, stages the files, opens the audit chain and
//!   **verifies every hash and link** and the declared head, moves the
//!   files into `MD_DATA_DIR`, swaps the live stores, identity, session and
//!   switchboard (same identity + same mailbox ⇒ Layer-1's pseudonym binding
//!   holds) and appends `restore { restored_from_head, chain_length_before,
//!   bundle_id }` so the same chain continues (R81): the restored chain is
//!   exactly one event longer than the imported one. The `consent_seq`
//!   continues from the imported value with the next switch change (R25:
//!   Layer-1's projection is unchanged by a migration — same pseudonym,
//!   same switches). Nothing is written to the data directory before the
//!   chain verified.
//!
//! * **Migration check.** Export and import each compute a short
//!   [`Verification`] code over what they exported / what actually arrived
//!   (bundle id, the imported chain head and length, the number of stored
//!   connections and of connection classes). The importing box keeps it in
//!   `migration_verification.json` and shows it (`GET
//!   /v1/account/verification`); the customer types it into the portal,
//!   which holds the exporting side's code. Equal codes mean this box holds
//!   that export, whole. The code is not a credential and derives from no
//!   secret; it carries no host name, pseudonym or key.
//!
//! No `unwrap` on anything that arrived in a request body; every refusal is
//! a typed [`MigrationError`] and the box's state is untouched by a refused
//! import.

use crate::outbox::Outbox;
use crate::session::MailboxSession;
use crate::state::{lock, AppError, AppState, SwitchboardFile};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use md_core::audit::{AuditChain, EventType, Head, GENESIS_HASH};
use md_core::identity::BoxIdentity;
use md_core::orecart::OreCart;
use md_core::pq::{self, sha3_256_hex, SymmetricSealed, SYMMETRIC_KEY_BYTES};
use md_core::schemas;
use md_core::time::now_rfc3339;
use rusqlite::backup::{Backup, StepResult};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The only bundle format of Phase 1.
pub const BUNDLE_VERSION: u32 = 1;

/// Typed errors of export and import; [`crate::mgmt`] maps them to statuses.
#[derive(Debug, thiserror::Error)]
pub enum MigrationError {
    /// Export on a box without an identity → 409 `awaiting_import`.
    #[error("awaiting_import: this box has no identity to export yet (R81)")]
    AwaitingImport,
    /// Import on a box that already has an identity → 409 `already_initialised`.
    #[error("already_initialised: this box already has an identity; a bundle is imported only into a fresh box (R81)")]
    AlreadyInitialised,
    /// The request or the bundle is not acceptable → 400 with a stable code.
    #[error("{code}: {reason}")]
    Invalid {
        /// `invalid_body`, `bad_migration_key`, `bundle_does_not_open`,
        /// `invalid_bundle`, `pseudonym_hash_mismatch`, `audit_chain_broken`,
        /// `audit_head_mismatch`.
        code: &'static str,
        /// Why (never quotes bundle content).
        reason: String,
    },
    /// Storage, crypto or filesystem failure → 500.
    #[error(transparent)]
    Internal(#[from] AppError),
}

fn invalid(code: &'static str, reason: impl Into<String>) -> MigrationError {
    MigrationError::Invalid { code, reason: reason.into() }
}

fn io(path: &Path, e: std::io::Error) -> MigrationError {
    MigrationError::Internal(AppError::io(path, e))
}

/// The `files` member of the manifest: the data directory, base64 each.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleFiles {
    /// `identity.json` (pseudonym and keys; the only place the pseudonym appears).
    #[serde(rename = "identity.json")]
    pub identity_json: String,
    /// `mailbox_session.json`, or `None` when the box never registered.
    #[serde(rename = "mailbox_session.json")]
    pub mailbox_session_json: Option<String>,
    /// `switchboard.json` (classes, notices, consent_seq).
    #[serde(rename = "switchboard.json")]
    pub switchboard_json: String,
    /// C01 OreCart snapshot.
    #[serde(rename = "orecart.db")]
    pub orecart_db: String,
    /// C02 audit chain snapshot.
    #[serde(rename = "audit.db")]
    pub audit_db: String,
    /// I15 retry queue snapshot.
    #[serde(rename = "outbox.db")]
    pub outbox_db: String,
}

/// The plaintext manifest, exactly `migration_bundle.schema.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Always [`BUNDLE_VERSION`].
    pub bundle_version: u32,
    /// UUID v4 of this export.
    pub bundle_id: String,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// `sha3-256(pseudonym)` hex — never the pseudonym (R24).
    pub pseudonym_hash: String,
    /// The data directory.
    pub files: BundleFiles,
    /// Head of the chain inside `audit.db`.
    pub audit_head: Head,
}

/// Domain tag of the migration check (bump on any change of the inputs).
const VERIFICATION_TAG: &str = "md-migration-verification-v1";
/// File in the data directory that keeps the importing box's check.
pub const VERIFICATION_FILE: &str = "migration_verification.json";
/// Crockford base32: no `I`, `L`, `O` or `U`, so a code survives being read aloud.
const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The migration check of one bundle: a short code and the counts it covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verification {
    /// `XXXX-XXXX-XXXX`, 60 bits of SHA3-256 in Crockford base32.
    pub code: String,
    /// Connection rows in the OreCart of the bundle.
    pub connections: u64,
    /// Connection classes on the switchboard of the bundle.
    pub classes: u64,
    /// Length of the audit chain inside the bundle.
    pub chain_length: u64,
}

impl Verification {
    /// The check of a bundle with this id, chain head and counts. Export and
    /// import call it with what each side really holds, so the codes are
    /// equal only when the whole bundle arrived.
    pub fn compute(bundle_id: &str, head: &Head, connections: u64, classes: u64) -> Self {
        let digest = sha3_256_hex(
            format!("{VERIFICATION_TAG}\n{bundle_id}\n{}\n{}\n{connections}\n{classes}", head.head_hash, head.chain_length).as_bytes(),
        );
        // 15 hex digits = 60 bits = 12 base32 characters.
        let bits = u64::from_str_radix(digest.get(..15).unwrap_or("0"), 16).unwrap_or(0);
        let mut code = String::with_capacity(14);
        for i in 0..12u32 {
            if i > 0 && i % 4 == 0 {
                code.push('-');
            }
            let index = ((bits >> (55 - 5 * i)) & 0x1f) as usize;
            code.push(char::from(CROCKFORD[index]));
        }
        Verification { code, connections, classes, chain_length: head.chain_length }
    }
}

/// What `migration_verification.json` holds and `GET /v1/account/verification` answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedVerification {
    /// The bundle this box was restored from.
    pub bundle_id: String,
    /// RFC 3339 UTC of the import.
    pub imported_at: String,
    /// The check computed from what arrived.
    pub verification: Verification,
}

/// The stored check of this box's import, or `None` on a box that was never
/// restored from a bundle (every hosted box).
pub fn imported_verification(state: &AppState) -> Result<Option<ImportedVerification>, AppError> {
    let path = state.cfg().data_dir.join(VERIFICATION_FILE);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes).map_err(AppError::from)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(AppError::io(&path, e)),
    }
}

/// Response of `POST /v1/account/export`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExportResponse {
    /// UUID v4 of this export (also in `bundle.exported` and inside the manifest).
    pub bundle_id: String,
    /// Base64 of the 32-byte migration key — shown once; the box does not keep it.
    pub migration_key: String,
    /// The sealed manifest `{ alg: "AES-256-GCM", nonce, ct }`.
    pub bundle: SymmetricSealed,
    /// Bytes of the AES-256-GCM ciphertext (tag included).
    pub size_bytes: u64,
    /// The migration check of this bundle; the importing box must show the same code.
    pub verification: Verification,
}

/// Body of `POST /v1/account/import` (closed).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportRequest {
    /// Base64 of the 32-byte migration key the export returned.
    pub migration_key: String,
    /// The bundle exactly as the export returned it.
    pub bundle: SymmetricSealed,
}

/// Response of `POST /v1/account/import`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportResponse {
    /// From the manifest.
    pub bundle_id: String,
    /// The imported chain's head, now `prev_hash` of the `restore` event.
    pub restored_from_head: String,
    /// Length of the imported chain.
    pub chain_length_before: u64,
    /// Length after the `restore` event (`chain_length_before + 1`).
    pub chain_length: u64,
    /// `seq` of the `restore` event.
    pub restore_seq: u64,
    /// The imported `consent_seq`; the next switch change uses the next one (R25).
    pub consent_seq: u64,
    /// The migration check computed from what arrived; equal to the export's
    /// when the whole bundle is on this box.
    pub verification: Verification,
}

/// Copy the SQLite database at `src` into a new file at `dst` with the
/// online-backup API (a consistent snapshot through the pager, so committed
/// WAL content is included) and return the file's bytes. The caller holds
/// the store's lock, so no write races the copy.
fn snapshot_sqlite(src: &Path, dst: &Path) -> Result<Vec<u8>, MigrationError> {
    let source = Connection::open(src).map_err(|e| MigrationError::Internal(AppError::Other(format!("open {} for backup: {e}", src.display()))))?;
    {
        let mut target = Connection::open(dst).map_err(|e| MigrationError::Internal(AppError::Other(format!("open {} for backup: {e}", dst.display()))))?;
        let backup = Backup::new(&source, &mut target).map_err(|e| MigrationError::Internal(AppError::Other(format!("backup init: {e}"))))?;
        loop {
            match backup.step(-1).map_err(|e| MigrationError::Internal(AppError::Other(format!("backup step: {e}"))))? {
                StepResult::Done => break,
                // More / Busy / Locked (and any future variant): try again.
                _ => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    }
    drop(source);
    std::fs::read(dst).map_err(|e| io(dst, e))
}

/// Build the bundle (see the module doc). Lock order: `board` → `audit` →
/// `orecart` → `outbox`, one at a time.
pub fn export_bundle(state: &AppState) -> Result<ExportResponse, MigrationError> {
    let identity = state.identity().map_err(|_| MigrationError::AwaitingImport)?;
    let cfg = state.cfg();
    let bundle_id = uuid::Uuid::new_v4().to_string();
    let staging = cfg.data_dir.join(format!("export-{bundle_id}"));
    std::fs::create_dir_all(&staging).map_err(|e| io(&staging, e))?;
    let result = export_into(state, identity, &bundle_id, &staging);
    let _ = std::fs::remove_dir_all(&staging);
    result
}

fn export_into(state: &AppState, identity: &BoxIdentity, bundle_id: &str, staging: &Path) -> Result<ExportResponse, MigrationError> {
    let cfg = state.cfg();
    let created_at = now_rfc3339();
    let (switchboard_json, classes) = {
        let board = lock(&state.inner().board);
        (serde_json::to_vec_pretty(&*board).map_err(AppError::from)?, board.classes.len() as u64)
    };
    let (audit_db, audit_head) = {
        let chain = lock(&state.inner().audit);
        let chain_length = chain.len().map_err(AppError::from)? + 1;
        chain.append(EventType::BundleExported, json!({ "bundle_id": bundle_id, "chain_length": chain_length })).map_err(AppError::from)?;
        let head = chain.head().map_err(AppError::from)?.unwrap_or(Head { chain_length: 0, head_hash: GENESIS_HASH.to_string() });
        (snapshot_sqlite(&cfg.audit_path(), &staging.join("audit.db"))?, head)
    };
    state.inner().audit_notify.notify_one();
    let (orecart_db, connections) = {
        // Counted under the same lock as the snapshot, so the count is the snapshot's.
        let cart = lock(&state.inner().orecart);
        let connections = cart.count().map_err(AppError::from)?;
        (snapshot_sqlite(&cfg.orecart_path(), &staging.join("orecart.db"))?, connections)
    };
    let outbox_db = {
        let _outbox = lock(&state.inner().outbox);
        snapshot_sqlite(&cfg.outbox_path(), &staging.join("outbox.db"))?
    };
    let mailbox_session_json = match state.session() {
        Some(s) => Some(B64.encode(serde_json::to_vec_pretty(&s).map_err(AppError::from)?)),
        None => None,
    };
    let manifest = Manifest {
        bundle_version: BUNDLE_VERSION,
        bundle_id: bundle_id.to_string(),
        created_at,
        pseudonym_hash: sha3_256_hex(identity.pseudonym_hex.as_bytes()),
        files: BundleFiles {
            identity_json: B64.encode(serde_json::to_vec_pretty(identity).map_err(AppError::from)?),
            mailbox_session_json,
            switchboard_json: B64.encode(switchboard_json),
            orecart_db: B64.encode(orecart_db),
            audit_db: B64.encode(audit_db),
            outbox_db: B64.encode(outbox_db),
        },
        audit_head: audit_head.clone(),
    };
    let verification = Verification::compute(bundle_id, &audit_head, connections, classes);
    let value = serde_json::to_value(&manifest).map_err(AppError::from)?;
    schemas::validate_migration_bundle(&value).map_err(|e| AppError::Other(format!("export manifest fails its schema: {e}")))?;
    let plaintext = serde_json::to_vec(&value).map_err(AppError::from)?;
    let key = pq::random_bytes::<SYMMETRIC_KEY_BYTES>().map_err(AppError::from)?;
    let bundle = pq::seal_symmetric(&key, &plaintext).map_err(AppError::from)?;
    let size_bytes = B64.decode(&bundle.ct).map(|ct| ct.len() as u64).unwrap_or(0);
    tracing::info!(plaintext_bytes = plaintext.len(), ciphertext_bytes = size_bytes, "migration bundle exported");
    Ok(ExportResponse { bundle_id: bundle_id.to_string(), migration_key: B64.encode(key), bundle, size_bytes, verification })
}

/// What a verified bundle unpacks to, ready to move into the data directory.
struct Unpacked {
    manifest: Manifest,
    identity: BoxIdentity,
    session: Option<MailboxSession>,
    board: SwitchboardFile,
    audit_db: Vec<u8>,
    orecart_db: Vec<u8>,
    outbox_db: Vec<u8>,
}

fn decode_file(field: &str, b64: &str) -> Result<Vec<u8>, MigrationError> {
    B64.decode(b64).map_err(|_| invalid("invalid_bundle", format!("{field} is not base64")))
}

/// Open the bundle, validate the manifest against the schema and decode
/// every file into memory. Nothing touches the disk.
fn unpack(req: &ImportRequest) -> Result<Unpacked, MigrationError> {
    let key_bytes = B64.decode(req.migration_key.trim()).map_err(|_| invalid("bad_migration_key", "migration_key is not base64"))?;
    let key: [u8; SYMMETRIC_KEY_BYTES] =
        key_bytes.try_into().map_err(|_| invalid("bad_migration_key", "migration_key must be 32 bytes"))?;
    let plaintext = pq::open_symmetric(&key, &req.bundle)
        .map_err(|_| invalid("bundle_does_not_open", "the bundle does not open with this key (wrong key or tampered bundle)"))?;
    let value: Value = serde_json::from_slice(&plaintext).map_err(|_| invalid("invalid_bundle", "the bundle plaintext is not JSON"))?;
    schemas::validate_migration_bundle(&value).map_err(|e| {
        // Only the instance paths: a validator message would quote content.
        let schemas::SchemaError::Invalid { errors, .. } = &e;
        let paths = errors.iter().map(|line| line.split(": ").next().unwrap_or("").to_string()).collect::<Vec<_>>().join(", ");
        invalid("invalid_bundle", format!("the manifest fails migration_bundle.schema.json at {paths}"))
    })?;
    let manifest: Manifest = serde_json::from_value(value).map_err(|_| invalid("invalid_bundle", "the manifest does not parse"))?;
    if manifest.bundle_version != BUNDLE_VERSION {
        return Err(invalid("invalid_bundle", format!("bundle_version {} is not {BUNDLE_VERSION}", manifest.bundle_version)));
    }
    let identity: BoxIdentity = serde_json::from_slice(&decode_file("identity.json", &manifest.files.identity_json)?)
        .map_err(|_| invalid("invalid_bundle", "identity.json is not a box identity"))?;
    if sha3_256_hex(identity.pseudonym_hex.as_bytes()) != manifest.pseudonym_hash {
        return Err(invalid("pseudonym_hash_mismatch", "pseudonym_hash does not match identity.json"));
    }
    let session = match &manifest.files.mailbox_session_json {
        Some(b64) => Some(
            serde_json::from_slice::<MailboxSession>(&decode_file("mailbox_session.json", b64)?)
                .map_err(|_| invalid("invalid_bundle", "mailbox_session.json is not a mailbox session"))?,
        ),
        None => None,
    };
    let board: SwitchboardFile = serde_json::from_slice(&decode_file("switchboard.json", &manifest.files.switchboard_json)?)
        .map_err(|_| invalid("invalid_bundle", "switchboard.json is not a switchboard"))?;
    let audit_db = decode_file("audit.db", &manifest.files.audit_db)?;
    let orecart_db = decode_file("orecart.db", &manifest.files.orecart_db)?;
    let outbox_db = decode_file("outbox.db", &manifest.files.outbox_db)?;
    Ok(Unpacked { manifest, identity, session, board, audit_db, orecart_db, outbox_db })
}

/// Remove `path` and its SQLite side files, ignoring absence.
fn remove_sqlite_files(path: &Path) -> Result<(), MigrationError> {
    for candidate in [path.to_path_buf(), with_suffix(path, "-wal"), with_suffix(path, "-shm"), with_suffix(path, "-journal")] {
        match std::fs::remove_file(&candidate) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io(&candidate, e)),
        }
    }
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), MigrationError> {
    let tmp = path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    std::fs::write(&tmp, bytes).map_err(|e| io(&tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        io(path, e)
    })
}

/// Stage the stores under `staging`, open each one (migrations must apply
/// cleanly) and verify the audit chain against the declared head. Returns
/// the verified chain length.
fn stage_and_verify(unpacked: &Unpacked, staging: &Path, pragmas: &str) -> Result<u64, MigrationError> {
    std::fs::write(staging.join("audit.db"), &unpacked.audit_db).map_err(|e| io(&staging.join("audit.db"), e))?;
    std::fs::write(staging.join("orecart.db"), &unpacked.orecart_db).map_err(|e| io(&staging.join("orecart.db"), e))?;
    std::fs::write(staging.join("outbox.db"), &unpacked.outbox_db).map_err(|e| io(&staging.join("outbox.db"), e))?;
    let length = {
        let chain = AuditChain::open_with_pragmas(staging.join("audit.db"), pragmas)
            .map_err(|e| invalid("invalid_bundle", format!("audit.db does not open as an audit chain: {e}")))?;
        let length = chain.verify_chain().map_err(|e| invalid("audit_chain_broken", e.to_string()))?;
        let head = chain.head().map_err(AppError::from)?.unwrap_or(Head { chain_length: 0, head_hash: GENESIS_HASH.to_string() });
        if head != unpacked.manifest.audit_head {
            return Err(invalid("audit_head_mismatch", "audit_head does not match the chain inside audit.db"));
        }
        length
    };
    OreCart::open_with_pragmas(staging.join("orecart.db"), pragmas)
        .map_err(|e| invalid("invalid_bundle", format!("orecart.db does not open as an OreCart: {e}")))?;
    Outbox::open_with_pragmas(staging.join("outbox.db"), pragmas)
        .map_err(|e| invalid("invalid_bundle", format!("outbox.db does not open as an outbox: {e}")))?;
    // Every connection is closed: SQLite checkpointed and removed the WALs.
    Ok(length)
}

/// Import `body` (`{ migration_key, bundle }`) into this fresh box (see the
/// module doc). Serialised by `import_lock`; synchronous (file and SQLite
/// work), so the handler runs it on the blocking pool.
pub fn import_bundle(state: &AppState, body: &[u8]) -> Result<ImportResponse, MigrationError> {
    let _serialised = lock(&state.inner().import_lock);
    if !state.awaiting_import() {
        return Err(MigrationError::AlreadyInitialised);
    }
    let req: ImportRequest = serde_json::from_slice(body)
        .map_err(|_| invalid("invalid_body", "expected { migration_key, bundle: { alg, nonce, ct } }"))?;
    let unpacked = unpack(&req)?;
    let cfg = state.cfg();
    let pragmas = cfg.sqlite_synchronous.pragma();
    let staging = cfg.data_dir.join(format!("import-{}", unpacked.manifest.bundle_id));
    std::fs::create_dir_all(&staging).map_err(|e| io(&staging, e))?;
    let staged = stage_and_verify(&unpacked, &staging, &pragmas);
    let chain_length_before = match staged {
        Ok(n) => n,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(e);
        }
    };
    let result = move_into_place(state, &unpacked, &staging, &pragmas, chain_length_before);
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// Move the verified files into the data directory and swap them into the
/// live state; then append `restore` and set the identity (R81).
fn move_into_place(state: &AppState, unpacked: &Unpacked, staging: &Path, pragmas: &str, chain_length_before: u64) -> Result<ImportResponse, MigrationError> {
    let cfg = state.cfg();
    if cfg.identity_path().exists() {
        return Err(MigrationError::AlreadyInitialised);
    }
    // A clean slate: leftovers of an earlier, failed attempt go first.
    for p in [cfg.audit_path(), cfg.orecart_path(), cfg.outbox_path()] {
        remove_sqlite_files(&p)?;
    }
    for p in [cfg.switchboard_path(), cfg.session_path()] {
        let _ = std::fs::remove_file(&p);
    }
    for (name, dst) in [("audit.db", cfg.audit_path()), ("orecart.db", cfg.orecart_path()), ("outbox.db", cfg.outbox_path())] {
        std::fs::rename(staging.join(name), &dst).map_err(|e| io(&dst, e))?;
    }
    write_atomic(&cfg.switchboard_path(), &serde_json::to_vec_pretty(&unpacked.board).map_err(AppError::from)?)?;
    if let Some(session) = &unpacked.session {
        session.save(&cfg.session_path()).map_err(AppError::from)?;
    }
    unpacked.identity.save(cfg.identity_path()).map_err(AppError::from)?;

    // Swap the live stores (lock order: board → audit → orecart → outbox → session).
    *lock(&state.inner().board) = unpacked.board.clone();
    *lock(&state.inner().audit) = AuditChain::open_with_pragmas(cfg.audit_path(), pragmas).map_err(AppError::from)?;
    *lock(&state.inner().orecart) = OreCart::open_with_pragmas(cfg.orecart_path(), pragmas).map_err(AppError::from)?;
    *lock(&state.inner().outbox) = Outbox::open_with_pragmas(cfg.outbox_path(), pragmas).map_err(AppError::from)?;
    *lock(&state.inner().session) = unpacked.session.clone();
    let restored_from_head = unpacked.manifest.audit_head.head_hash.clone();
    let restore = state
        .append_audit(
            EventType::Restore,
            json!({
                "restored_from_head": restored_from_head,
                "chain_length_before": chain_length_before,
                "bundle_id": unpacked.manifest.bundle_id,
            }),
        )
        .map_err(MigrationError::Internal)?;
    state.set_identity(unpacked.identity.clone())?;
    // The check is computed from the stores now live on this box, not from the bundle's claims.
    let connections = lock(&state.inner().orecart).count().map_err(AppError::from)?;
    let classes = lock(&state.inner().board).classes.len() as u64;
    let verification = Verification::compute(&unpacked.manifest.bundle_id, &unpacked.manifest.audit_head, connections, classes);
    let stored = ImportedVerification { bundle_id: unpacked.manifest.bundle_id.clone(), imported_at: now_rfc3339(), verification: verification.clone() };
    write_atomic(&cfg.data_dir.join(VERIFICATION_FILE), &serde_json::to_vec_pretty(&stored).map_err(AppError::from)?)?;
    tracing::info!(chain_length_before, restore_seq = restore.seq, "migration bundle imported; the audit chain continues from a restore entry (R81)");
    Ok(ImportResponse {
        bundle_id: unpacked.manifest.bundle_id.clone(),
        restored_from_head,
        chain_length_before,
        chain_length: restore.seq,
        restore_seq: restore.seq,
        consent_seq: unpacked.board.consent_seq,
        verification,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head(hash: &str, chain_length: u64) -> Head {
        Head { chain_length, head_hash: hash.to_string() }
    }

    #[test]
    fn the_migration_check_is_stable_and_changes_with_every_input() {
        let base = Verification::compute("b-1", &head("aa", 7), 3, 2);
        assert_eq!(base, Verification::compute("b-1", &head("aa", 7), 3, 2), "same inputs, same code");
        assert_eq!((base.connections, base.classes, base.chain_length), (3, 2, 7));
        assert_eq!(base.code.len(), 14);
        assert_eq!(base.code.split('-').map(str::len).collect::<Vec<_>>(), [4, 4, 4]);
        assert!(base.code.bytes().all(|b| b == b'-' || CROCKFORD.contains(&b)), "{}", base.code);
        // One missing connection, one missing class, a different chain or another bundle: another code.
        for other in [
            Verification::compute("b-2", &head("aa", 7), 3, 2),
            Verification::compute("b-1", &head("ab", 7), 3, 2),
            Verification::compute("b-1", &head("aa", 8), 3, 2),
            Verification::compute("b-1", &head("aa", 7), 2, 2),
            Verification::compute("b-1", &head("aa", 7), 3, 1),
        ] {
            assert_ne!(other.code, base.code);
        }
    }
}
