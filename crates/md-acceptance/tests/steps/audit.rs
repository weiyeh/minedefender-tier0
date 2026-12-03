//! Audit chain and anchoring steps (C02, I10; R46, R10): events by type,
//! hash recomputation, the local anchor file (removable-media stand-in) and
//! the consent outbox (I15 retry queue).

use super::{parse_value, W};
use anyhow::{anyhow, ensure, Result};
use md_acceptance::proxy_client::connect_through;
use md_acceptance::Deadline;
use md_core::audit::{EventType, GENESIS_HASH};
use md_core::canon::canonical_bytes;
use md_core::consent::SwitchPatch;
use md_core::pq::sha3_256_hex;
use md_core::MessageType;
use md_localdefender::audit_anchor::{anchor_once, read_local_anchors, AnchorOutcome};
use serde_json::Value;

/// A class the suite uses to append genuine audit events: every CONNECT to
/// it is refused (egress off) and appends exactly one `egress.refused`.
const PROBE_CLASS: &str = "probe.test";

fn event_type(s: &str) -> Result<EventType> {
    s.parse::<EventType>().map_err(|e| anyhow!("{e}"))
}

any_step!(r#"^(\d+) audit events are appended on the box$"# =>
    /// Appends `n` real events through the proxy: refused CONNECTs to a
    /// probe class (created once, silently, so no notice is raised).
    async fn audit_events_appended(w: &mut W, n: u64) -> Result<()> {
        let state = w.ldef()?.state.clone();
        if !w.probe_class_ready {
            // An unchanged patch inserts the class with every gate off and
            // appends nothing (R41: the class exists, capture stays off).
            let outcome = state.apply_patch(PROBE_CLASS, SwitchPatch { capture: Some(false), ..SwitchPatch::default() }, "acceptance")?;
            ensure!(!outcome.changed, "creating the probe class changed a switch");
            w.probe_class_ready = true;
        }
        let proxy = w.ldef()?.proxy_addr;
        let before = w.ldef()?.events()?.len() as u64;
        for _ in 0..n {
            let (status, _) = connect_through(proxy, &format!("{PROBE_CLASS}:1"), b"").await?;
            ensure!(status == 403, "the probe CONNECT was answered {status}, expected 403 (egress off)");
        }
        let after = w.ldef()?.events()?.len() as u64;
        ensure!(after >= before + n, "only {} events were appended, expected {n}", after - before);
        Ok(())
    });

any_step!(r#"^the box has just anchored$"# =>
    /// R46: an anchor was sent a moment ago (the bounded interval starts now).
    async fn box_just_anchored(w: &mut W) -> Result<()> {
        let state = w.ldef()?.state.clone();
        // Signs the head (ML-DSA-65) and seals the record: on a worker task,
        // not the runner thread (see `md_acceptance::offload`).
        let outcome = tokio::spawn(async move { anchor_once(&state, "acceptance").await }).await.map_err(|e| anyhow!("anchor task failed: {e}"))??;
        ensure!(matches!(outcome, AnchorOutcome::Sent { .. }), "the anchor was not sent: {outcome:?}");
        Ok(())
    });

fn count_events(w: &W, t: EventType, field: Option<(&str, &Value)>) -> Result<usize> {
    Ok(w.ldef()?
        .events_of(t)?
        .iter()
        .filter(|e| match field {
            Some((name, value)) => e.payload.get(name) == Some(value),
            None => true,
        })
        .count())
}

any_step!(r#"^the audit chain contains (\d+) events? of type "([^"]+)"$"# =>
    async fn chain_contains(w: &mut W, n: usize, t: String) -> Result<()> {
        let t = event_type(&t)?;
        let got = count_events(w, t, None)?;
        ensure!(got == n, "the audit chain contains {got} events of type {t}, expected {n}");
        Ok(())
    });

any_step!(r#"^the audit chain still contains (\d+) events? of type "([^"]+)"$"# =>
    /// R46 / R40: an undo appends, nothing is ever deleted.
    async fn chain_still_contains(w: &mut W, n: usize, t: String) -> Result<()> {
        let t = event_type(&t)?;
        let got = count_events(w, t, None)?;
        ensure!(got == n, "the audit chain still contains {got} events of type {t}, expected {n}");
        Ok(())
    });

any_step!(r#"^the audit chain contains (\d+) events? of type "([^"]+)" with payload field "([^"]+)" equal to (.+)$"# =>
    async fn chain_contains_with_field(w: &mut W, n: usize, t: String, field: String, value: String) -> Result<()> {
        let t = event_type(&t)?;
        let value = parse_value(&value);
        let got = count_events(w, t, Some((&field, &value)))?;
        ensure!(got == n, "the audit chain contains {got} events of type {t} with {field} = {value}, expected {n}");
        Ok(())
    });

any_step!(r#"^every event in the audit chain has hash equal to sha3-256 of its prev_hash and its canonical JSON$"# =>
    /// C02: `hash = SHA3-256(prev_hash_hex || canonical_json(event without hash))`.
    async fn every_event_hash(w: &mut W) -> Result<()> {
        let events = w.ldef()?.events()?;
        ensure!(!events.is_empty(), "the audit chain is empty");
        let mut prev = GENESIS_HASH.to_string();
        for e in &events {
            ensure!(e.prev_hash == prev, "event {} has prev_hash {}, expected {prev}", e.seq, e.prev_hash);
            let mut without_hash = serde_json::to_value(e)?;
            if let Some(obj) = without_hash.as_object_mut() {
                obj.remove("hash");
            }
            let mut input = e.prev_hash.as_bytes().to_vec();
            input.extend_from_slice(&canonical_bytes(&without_hash));
            let recomputed = sha3_256_hex(&input);
            ensure!(recomputed == e.hash, "event {} has hash {}, recomputed {recomputed}", e.seq, e.hash);
            prev = e.hash.clone();
        }
        Ok(())
    });

any_step!(r#"^the first event in the audit chain has prev_hash of 64 zeros$"# =>
    async fn first_event_genesis(w: &mut W) -> Result<()> {
        let events = w.ldef()?.events()?;
        let first = events.first().ok_or_else(|| anyhow!("the audit chain is empty"))?;
        ensure!(first.prev_hash == GENESIS_HASH, "the first event has prev_hash {}", first.prev_hash);
        Ok(())
    });

fn local_anchor_count(w: &W) -> Result<usize> {
    let path = w.ldef()?.cfg.local_anchor_path();
    Ok(read_local_anchors(&path)?.len())
}

any_step!(r#"^within (\d+) seconds the local anchor file holds (\d+) anchor records?$"# =>
    /// R46: the local anchor (removable-media stand-in) when the sink is unreachable.
    async fn within_local_anchor_holds(w: &mut W, secs: u64, n: usize) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            let got = local_anchor_count(w)?;
            if got == n {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s the local anchor file holds {got} records, expected {n}");
        }
    });

any_step!(r#"^the local anchor file holds (\d+) anchor records?$"# =>
    /// The anchor task runs on its own cadence; as a precondition this gives
    /// it a moment to settle (a non-zero count is awaited for up to 3 s).
    async fn local_anchor_holds(w: &mut W, n: usize) -> Result<()> {
        let deadline = Deadline::secs(3);
        loop {
            let got = local_anchor_count(w)?;
            if got == n || n == 0 {
                ensure!(got == n, "the local anchor file holds {got} records, expected {n}");
                return Ok(());
            }
            ensure!(deadline.tick().await, "the local anchor file holds {got} records, expected {n}");
        }
    });

any_step!(r#"^the outbox holds (\d+) queued messages? of type "([^"]+)"$"# =>
    /// I15: a consent update the mailbox could not take is queued, never lost (R25).
    async fn outbox_holds(w: &mut W, n: u64, t: String) -> Result<()> {
        let t = t.parse::<MessageType>().map_err(|e| anyhow!(e))?;
        let got = w.ldef()?.state.outbox_count(Some(t))?;
        ensure!(got == n, "the outbox holds {got} queued messages of type {t}, expected {n}");
        Ok(())
    });
