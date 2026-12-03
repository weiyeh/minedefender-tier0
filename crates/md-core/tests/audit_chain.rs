//! Tamper tests for the audit chain (C02, R46). They live outside
//! `src/audit.rs` on purpose: that file must never contain an UPDATE or
//! DELETE against `events` (its unit test scans the source), while these
//! tests play the attacker with raw SQL on the database file.

use md_core::audit::{AuditChain, AuditError, EventType};
use rusqlite::Connection;
use serde_json::json;
use std::path::PathBuf;

/// A unique directory under `$S/tmp/md-core-tests` (hard rule 1: never
/// `/tmp`), removed when the guard drops — on a panic too.
struct TestDir(PathBuf);

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_db() -> (TestDir, PathBuf) {
    let base = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tmp/md-core-tests"));
    let dir = base.join(format!("audit-tamper-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("audit.db");
    (TestDir(dir), path)
}

fn seeded_chain(path: &PathBuf) -> AuditChain {
    let chain = AuditChain::open(path).expect("open");
    chain.append(EventType::NoticeRaised, json!({ "class": "example.com" })).expect("append");
    chain.append(EventType::SwitchChanged, json!({ "class": "example.com", "egress": true })).expect("append");
    chain.append(EventType::ConsentSent, json!({ "consent_seq": 1 })).expect("append");
    assert_eq!(chain.verify_chain().expect("verify"), 3);
    chain
}

/// The schema's triggers refuse UPDATE and DELETE even from raw SQL.
#[test]
fn triggers_refuse_update_and_delete() {
    let (_dir, path) = temp_db();
    let chain = seeded_chain(&path);
    drop(chain);
    let raw = Connection::open(&path).expect("raw");
    let upd = raw.execute("UPDATE events SET payload_json = '{}' WHERE seq = 2", []);
    assert!(upd.is_err(), "trigger must abort UPDATE");
    let del = raw.execute("DELETE FROM events WHERE seq = 3", []);
    assert!(del.is_err(), "trigger must abort DELETE");
    drop(raw);
    assert_eq!(AuditChain::open(&path).expect("open").verify_chain().expect("verify"), 3);
}

/// An attacker with file access who removes the triggers and edits a row is
/// caught by verify_chain.
#[test]
fn tampered_payload_breaks_verification() {
    let (_dir, path) = temp_db();
    drop(seeded_chain(&path));
    {
        let raw = Connection::open(&path).expect("raw");
        raw.execute_batch("DROP TRIGGER events_append_only_no_update; DROP TRIGGER events_append_only_no_delete;")
            .expect("drop triggers");
        raw.execute("UPDATE events SET payload_json = '{\"class\":\"example.com\",\"egress\":false}' WHERE seq = 2", [])
            .expect("tamper");
    }
    let chain = AuditChain::open(&path).expect("open");
    match chain.verify_chain() {
        Err(AuditError::ChainBroken { seq: 2, .. }) => {}
        other => panic!("expected ChainBroken at seq 2, got {other:?}"),
    }
}

/// Re-hashing a tampered row to look consistent breaks the next row's link.
#[test]
fn tampered_hash_breaks_the_next_link() {
    let (_dir, path) = temp_db();
    drop(seeded_chain(&path));
    {
        let raw = Connection::open(&path).expect("raw");
        raw.execute_batch("DROP TRIGGER events_append_only_no_update; DROP TRIGGER events_append_only_no_delete;")
            .expect("drop triggers");
        raw.execute("UPDATE events SET hash = ?1 WHERE seq = 1", ["f".repeat(64)]).expect("tamper");
    }
    let chain = AuditChain::open(&path).expect("open");
    assert!(matches!(chain.verify_chain(), Err(AuditError::ChainBroken { seq: 1, .. })));
}

/// Removing a middle row leaves a gap verify_chain reports.
#[test]
fn deleted_row_breaks_verification() {
    let (_dir, path) = temp_db();
    drop(seeded_chain(&path));
    {
        let raw = Connection::open(&path).expect("raw");
        raw.execute_batch("DROP TRIGGER events_append_only_no_update; DROP TRIGGER events_append_only_no_delete;")
            .expect("drop triggers");
        raw.execute("DELETE FROM events WHERE seq = 2", []).expect("tamper");
    }
    let chain = AuditChain::open(&path).expect("open");
    assert!(matches!(chain.verify_chain(), Err(AuditError::SeqGap { expected: 2, found: 3 })));
}
