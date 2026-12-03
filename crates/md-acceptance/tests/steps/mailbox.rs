//! I19 steps: boxes the suite registers itself, their tokens (R67),
//! envelope drops with every kind of tampering (R27), the mailbox's
//! contents and the box-side pickup (R106). Every seal / sign / verify runs
//! on the blocking pool (`md_acceptance::offload`).

use super::{assert_status, lookup, on, parse_value, W};
use anyhow::{anyhow, ensure, Context, Result};
use cucumber::gherkin::Step;
use md_acceptance::services::{setup_code_for, L1_TOKEN};
use md_acceptance::simbox::{self, foreign_key, fresh_identity, setup_request, RegisteredBox};
use md_acceptance::Deadline;
use md_core::time::{now, parse_rfc3339, to_rfc3339};
use md_core::{Envelope, MessageType, Sender};
use md_mailbox::store::Direction;
use serde_json::{json, Value};
use std::time::Duration;

/// Parse a dotted message type.
pub fn message_type(s: &str) -> Result<MessageType> {
    s.parse::<MessageType>().map_err(|e| anyhow!(e))
}

async fn register(w: &mut W, alias: &str) -> Result<()> {
    let base = w.mailbox()?.base.clone();
    let b = RegisteredBox::register(&w.http, &base, alias, &setup_code_for(alias)).await?;
    w.boxes.insert(alias.to_string(), b);
    Ok(())
}

/// POST raw envelope bytes as the box of `alias` with `token`; records the
/// response and the receipt it carries.
async fn post_drop(w: &mut W, alias: &str, bytes: Vec<u8>, token: &str) -> Result<()> {
    let base = w.mailbox()?.base.clone();
    let b = w.registered(alias)?;
    let resp = w
        .http
        .post(format!("{base}/v1/mailboxes/{}/drop", b.mailbox_id))
        .bearer_auth(token)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(bytes)
        .send()
        .await
        .context("drop request")?;
    w.record(resp).await?;
    w.previous_receipt = w.last_receipt.take();
    w.last_receipt = w.last.json.get("receipt_id").and_then(Value::as_str).map(str::to_owned);
    Ok(())
}

/// Drop `env` as the box of `alias` (its current token unless `token` is given).
pub async fn drop_env(w: &mut W, alias: &str, env: Envelope, token: Option<&str>) -> Result<()> {
    let token = match token {
        Some(t) => t.to_string(),
        None => w.registered(alias)?.token.clone(),
    };
    let bytes = serde_json::to_vec(&env)?;
    w.last_envelope = Some(env);
    post_drop(w, alias, bytes, &token).await
}

/// A valid envelope of `t` with a default payload.
async fn valid_env(w: &mut W, alias: &str, t: MessageType) -> Result<Envelope> {
    let n = w.next_counter();
    let b = w.registered(alias)?;
    let payload = b.default_payload_off(t, n).await?;
    b.envelope_off(t, payload).await
}

/// A consent.update payload with one class and one switch set.
pub fn consent_payload(b: &RegisteredBox, seq: u64, class: &str, switch: &str, value: bool) -> Value {
    let mut switches = json!({ "egress": false, "capture": false, "refine_and_sell": false });
    switches[switch] = Value::Bool(value);
    json!({
        "pseudonym": b.pseudonym(),
        "consent_seq": seq,
        "tier": 0,
        "switches": { class: switches },
        "changed_at": md_core::time::now_rfc3339(),
    })
}

// ----- registration and setup codes ---------------------------------------

any_step!(r#"^a registered box with mailbox "([^"]+)"$"# =>
    async fn registered_box(w: &mut W, alias: String) -> Result<()> {
        register(w, &alias).await
    });

any_step!(r#"^a registered box with mailbox "([^"]+)" and pseudonym "([^"]+)"$"# =>
    async fn registered_box_with_pseudonym(w: &mut W, alias: String, pseudonym: String) -> Result<()> {
        register(w, &alias).await?;
        let hex = w.registered(&alias)?.pseudonym().to_string();
        w.pseudonyms.insert(pseudonym, hex);
        Ok(())
    });

async fn setup_with(w: &mut W, code: &str) -> Result<()> {
    let base = w.mailbox()?.base.clone();
    let identity = fresh_identity().await?;
    let (status, json) = setup_request(&w.http, &base, &identity, code).await?;
    w.last = md_acceptance::world::Response { status, text: json.to_string(), json };
    Ok(())
}

any_step!(r#"^a box performs mailbox setup with setup code "([^"]+)"$"# =>
    /// A-4: one-time setup codes.
    async fn box_setup(w: &mut W, code: String) -> Result<()> {
        setup_with(w, &code).await
    });

any_step!(r#"^another box performs mailbox setup with setup code "([^"]+)"$"# =>
    async fn another_box_setup(w: &mut W, code: String) -> Result<()> {
        setup_with(w, &code).await
    });

any_step!(r#"^the setup is accepted with status (\d+)$"# =>
    async fn setup_accepted(w: &mut W, status: u16) -> Result<()> {
        assert_status(w, status)
    });

any_step!(r#"^the setup is refused with status (\d+)$"# =>
    async fn setup_refused(w: &mut W, status: u16) -> Result<()> {
        assert_status(w, status)
    });

// ----- tokens (R67) ---------------------------------------------------------

any_step!(r#"^the box's token for mailbox "([^"]+)" has expired$"# =>
    /// R67: wait out the TTL for real.
    async fn token_expired(w: &mut W, alias: String) -> Result<()> {
        let b = w.registered(&alias)?;
        let expires = parse_rfc3339(&b.token_expires_at)?;
        let latest = expires + chrono::Duration::milliseconds(250);
        while now() < latest {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Ok(())
    });

any_step!(r#"^the box's token for mailbox "([^"]+)" is fresh$"# =>
    async fn token_fresh(w: &mut W, alias: String) -> Result<()> {
        let b = w.registered(&alias)?;
        let expires = parse_rfc3339(&b.token_expires_at)?;
        ensure!(now() < expires, "the token of mailbox {alias:?} already expired at {} ({})", b.token_expires_at, b.age());
        Ok(())
    });

any_step!(r#"^the box rotates its token for mailbox "([^"]+)"$"# =>
    /// R67 "rotated": the previous token survives only the grace period.
    /// The two envelopes the grace-period drops will use are sealed and
    /// signed here, before the rotation, so the grace window is spent on
    /// two HTTP round trips only (F3: the suite must not be wall-clock
    /// fragile on a loaded host).
    async fn rotate_token(w: &mut W, alias: String) -> Result<()> {
        let base = w.mailbox()?.base.clone();
        let first = valid_env(w, &alias, MessageType::AgentMessage).await?;
        let second = valid_env(w, &alias, MessageType::AgentMessage).await?;
        w.prebuilt = vec![first, second];
        w.previous_token_drop_delay = None;
        let b = w.registered(&alias)?;
        let resp = w.http.post(format!("{base}/v1/tokens/rotate")).bearer_auth(&b.token).send().await.context("rotate request")?;
        let rotated_at = std::time::Instant::now();
        w.record(resp).await?;
        if w.last.status == 200 {
            let token = w.last.json.get("token").and_then(Value::as_str).ok_or_else(|| anyhow!("rotate answered without a token"))?.to_string();
            let expires = w.last.json.get("token_expires_at").and_then(Value::as_str).unwrap_or_default().to_string();
            let entry = w.boxes.get_mut(&alias).ok_or_else(|| anyhow!("no box {alias:?}"))?;
            entry.previous_token = Some(std::mem::replace(&mut entry.token, token));
            entry.token_expires_at = expires;
            entry.rotated_at = Some(rotated_at);
        }
        Ok(())
    });

any_step!(r#"^the rotation is accepted with status (\d+)$"# =>
    async fn rotation_accepted(w: &mut W, status: u16) -> Result<()> {
        assert_drop_status(w, status)
    });

any_step!(r#"^the box re-authenticates mailbox "([^"]+)" with a signature made with its box key$"# =>
    /// R67 / R68: an expired token is recovered by signing a fresh nonce
    /// with the registered ML-DSA-65 key (`POST /v1/mailboxes/{id}/reauth`,
    /// no bearer); on 200 the box holds the new token.
    async fn reauth_with_box_key(w: &mut W, alias: String) -> Result<()> {
        let base = w.mailbox()?.base.clone();
        let b = w.registered(&alias)?;
        let body = b.reauth_body_off(b.identity.sig.clone()).await?;
        let resp = w
            .http
            .post(format!("{base}/v1/mailboxes/{}/reauth", b.mailbox_id))
            .json(&body)
            .send()
            .await
            .context("reauth request")?;
        w.record(resp).await?;
        if w.last.status == 200 {
            let token = w.last.json.get("token").and_then(Value::as_str).ok_or_else(|| anyhow!("reauth answered without a token"))?.to_string();
            let expires = w.last.json.get("token_expires_at").and_then(Value::as_str).unwrap_or_default().to_string();
            let entry = w.boxes.get_mut(&alias).ok_or_else(|| anyhow!("no box {alias:?}"))?;
            entry.token = token;
            entry.previous_token = None;
            entry.token_expires_at = expires;
            entry.rotated_at = Some(std::time::Instant::now());
        }
        Ok(())
    });

any_step!(r#"^the re-authentication is accepted with status (\d+)$"# =>
    async fn reauth_accepted(w: &mut W, status: u16) -> Result<()> {
        assert_drop_status(w, status)
    });

// ----- drops (R27, R67) -----------------------------------------------------

any_step!(r#"^the box drops a valid envelope of type "([^"]+)" into mailbox "([^"]+)"$"# =>
    async fn drop_valid(w: &mut W, t: String, alias: String) -> Result<()> {
        let env = valid_env(w, &alias, message_type(&t)?).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "([^"]+)" into mailbox "([^"]+)" using token "([^"]+)"$"# =>
    async fn drop_with_token(w: &mut W, t: String, alias: String, token: String) -> Result<()> {
        let env = valid_env(w, &alias, message_type(&t)?).await?;
        drop_env(w, &alias, env, Some(&token)).await
    });

any_step!(r#"^the box drops a valid envelope of type "([^"]+)" into mailbox "([^"]+)" using the token of mailbox "([^"]+)"$"# =>
    async fn drop_with_other_mailbox_token(w: &mut W, t: String, alias: String, other: String) -> Result<()> {
        let token = w.registered(&other)?.token;
        let env = valid_env(w, &alias, message_type(&t)?).await?;
        drop_env(w, &alias, env, Some(&token)).await
    });

any_step!(r#"^the box drops a valid envelope of type "([^"]+)" into mailbox "([^"]+)" using the (new|previous) token$"# =>
    /// Uses an envelope prebuilt by the rotation step when one is left (so
    /// no sealing or signing happens inside the grace window); a drop with
    /// the previous token records how long after the rotation it went out.
    async fn drop_with_rotated_token(w: &mut W, t: String, alias: String, which: String) -> Result<()> {
        let t = message_type(&t)?;
        let b = w.registered(&alias)?;
        let token = if which == "new" {
            b.token.clone()
        } else {
            b.previous_token.clone().ok_or_else(|| anyhow!("mailbox {alias:?} has no previous token (no rotation yet)"))?
        };
        let prebuilt = if w.prebuilt.first().is_some_and(|e| e.message_type == t && e.mailbox_id == b.mailbox_id) {
            Some(w.prebuilt.remove(0))
        } else {
            None
        };
        let env = match prebuilt {
            Some(e) => e,
            None => valid_env(w, &alias, t).await?,
        };
        if which == "previous" {
            w.previous_token_drop_delay = b.rotated_at.map(|r| r.elapsed());
        }
        drop_env(w, &alias, env, Some(&token)).await
    });

any_step!(r#"^the box drops an envelope of type "([^"]+)" into mailbox "([^"]+)" signed with a different key$"# =>
    /// R27 @refuses: a signature by a key the mailbox never registered.
    async fn drop_foreign_signature(w: &mut W, t: String, alias: String) -> Result<()> {
        let t = message_type(&t)?;
        let n = w.next_counter();
        let b = w.registered(&alias)?;
        let payload = b.default_payload_off(t, n).await?;
        let env = b.raw_envelope_off(t, payload, foreign_key().await?).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops an envelope of type "([^"]+)" into mailbox "([^"]+)" whose sent_at was altered after signing$"# =>
    /// R27 @refuses: the signature covers `sent_at`.
    async fn drop_altered_after_signing(w: &mut W, t: String, alias: String) -> Result<()> {
        let mut env = valid_env(w, &alias, message_type(&t)?).await?;
        let later = parse_rfc3339(&env.sent_at)? + chrono::Duration::seconds(1);
        env.sent_at = to_rfc3339(&later);
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops the same envelope into mailbox "([^"]+)" again$"# =>
    /// Idempotency: the same `idempotency_key` replays the original receipt.
    async fn drop_same_again(w: &mut W, alias: String) -> Result<()> {
        let env = w.last_envelope.clone().ok_or_else(|| anyhow!("no envelope was dropped before this step"))?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops an envelope of type "([^"]+)" into mailbox "([^"]+)" whose serialised size is (\d+) bytes$"# =>
    /// I19 size bound: the serialised envelope is padded to exactly `size` bytes.
    async fn drop_oversized(w: &mut W, t: String, alias: String, size: usize) -> Result<()> {
        let env = valid_env(w, &alias, message_type(&t)?).await?;
        let mut bytes = serde_json::to_vec(&env)?;
        ensure!(bytes.len() <= size, "a valid envelope already serialises to {} bytes, more than {size}", bytes.len());
        bytes.resize(size, b' ');
        let token = w.registered(&alias)?.token;
        w.last_envelope = Some(env);
        post_drop(w, &alias, bytes, &token).await
    });

any_step!(r#"^layer1 drops an envelope of type "([^"]+)" into mailbox "([^"]+)" signed with a different key$"# =>
    /// R27 @refuses: the layer1 side verifies against Layer-1's own key.
    async fn layer1_drop_foreign_signature(w: &mut W, t: String, alias: String) -> Result<()> {
        let t = message_type(&t)?;
        let n = w.next_counter();
        let base = w.mailbox()?.base.clone();
        let b = w.registered(&alias)?;
        let payload = b.default_payload_off(t, n).await?;
        let env = simbox::raw_envelope_off(b.mailbox_id.clone(), t, Sender::Layer1, payload, b.identity.kem_public_key(), foreign_key().await?).await?;
        let resp = w
            .http
            .post(format!("{base}/v1/layer1/drop/{}", b.mailbox_id))
            .bearer_auth(L1_TOKEN)
            .json(&env)
            .send()
            .await
            .context("layer1 drop request")?;
        w.last_envelope = Some(env);
        w.record(resp).await
    });

any_step!(r#"^the box drops a valid envelope of type "anchor.record" into mailbox "([^"]+)" with chain_length (\d+)$"# =>
    /// R46: a head signed with the box's key.
    async fn drop_anchor(w: &mut W, alias: String, chain_length: u64) -> Result<()> {
        let b = w.registered(&alias)?;
        let payload = serde_json::to_value(b.anchor_record_off(chain_length, b.identity.sig.clone()).await?)?;
        let env = b.envelope_off(MessageType::AnchorRecord, payload).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "anchor.record" into mailbox "([^"]+)" with chain_length (\d+) and a head_signature made with a different key$"# =>
    /// R46 / R27 @refuses: the envelope is fine, the head signature is not the box's.
    async fn drop_anchor_foreign_head(w: &mut W, alias: String, chain_length: u64) -> Result<()> {
        let b = w.registered(&alias)?;
        let payload = serde_json::to_value(b.anchor_record_off(chain_length, foreign_key().await?).await?)?;
        let env = b.envelope_off(MessageType::AnchorRecord, payload).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "agent.message" into mailbox "([^"]+)" with product_ref "([^"]+)"$"# =>
    /// R105: Layer-1 assigns the ids.
    async fn drop_agent_message(w: &mut W, alias: String, product_ref: String) -> Result<()> {
        let n = w.next_counter();
        let b = w.registered(&alias)?;
        let payload = json!({ "pseudonym": b.pseudonym(), "product_ref": product_ref, "body": { "question": "what do you offer?", "n": n } });
        let env = b.envelope_off(MessageType::AgentMessage, payload).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "consent.update" into mailbox "([^"]+)" with consent_seq (\d+) and class "([^"]+)" (egress|capture|refine_and_sell) (on|off)$"# =>
    /// R25 / R1: a consent event; `refine_and_sell on` is built raw because
    /// the closed schema (const false) refuses it at build time.
    async fn drop_consent(w: &mut W, alias: String, seq: u64, class: String, switch: String, value: String) -> Result<()> {
        let b = w.registered(&alias)?;
        let payload = consent_payload(&b, seq, &class, &switch, on(&value));
        let env = if switch == "refine_and_sell" && on(&value) {
            b.raw_envelope_off(MessageType::ConsentUpdate, payload, b.identity.sig.clone()).await?
        } else {
            b.envelope_off(MessageType::ConsentUpdate, payload).await?
        };
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "telemetry.feed" into mailbox "([^"]+)" with metrics:$"# =>
    /// R43: a feed built from the table (`| name | value | privacy_class | class |`);
    /// an empty privacy_class is omitted, an empty class means no labels.
    async fn drop_telemetry_table(w: &mut W, alias: String, step: &Step) -> Result<()> {
        let table = step.table.as_ref().ok_or_else(|| anyhow!("this step needs a metrics table"))?;
        let header = table.rows.first().ok_or_else(|| anyhow!("empty metrics table"))?;
        let col = |name: &str| header.iter().position(|h| h.trim() == name).ok_or_else(|| anyhow!("metrics table lacks column {name:?}"));
        let (ci_name, ci_value, ci_pc, ci_class) = (col("name")?, col("value")?, col("privacy_class")?, col("class")?);
        let mut metrics = Vec::new();
        for row in table.rows.iter().skip(1) {
            let cell = |i: usize| row.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
            let mut m = json!({ "name": cell(ci_name) });
            m["value"] = serde_json::from_str::<Value>(&cell(ci_value)).unwrap_or(Value::String(cell(ci_value)));
            if !cell(ci_pc).is_empty() {
                m["privacy_class"] = Value::String(cell(ci_pc));
            }
            if !cell(ci_class).is_empty() {
                m["labels"] = json!({ "class": cell(ci_class) });
            }
            metrics.push(m);
        }
        let now = md_core::time::now_rfc3339();
        let payload = json!({ "window_start": now, "window_end": now, "metrics": metrics });
        let b = w.registered(&alias)?;
        let env = b.raw_envelope_off(MessageType::TelemetryFeed, payload, b.identity.sig.clone()).await?;
        drop_env(w, &alias, env, None).await
    });

any_step!(r#"^the box drops a valid envelope of type "telemetry.feed" into mailbox "([^"]+)" with a metric labelled "([^"]+)" equal to "([^"]+)"$"# =>
    /// R24 @refuses: only `class` may ever be a label.
    async fn drop_telemetry_labelled(w: &mut W, alias: String, label: String, value: String) -> Result<()> {
        let now = md_core::time::now_rfc3339();
        let payload = json!({
            "window_start": now,
            "window_end": now,
            "metrics": [ { "name": "connections_total", "value": 1, "privacy_class": "per-class-count", "labels": { label: value } } ],
        });
        let b = w.registered(&alias)?;
        let env = b.raw_envelope_off(MessageType::TelemetryFeed, payload, b.identity.sig.clone()).await?;
        drop_env(w, &alias, env, None).await
    });

/// `assert_status` with the measured timings appended, so a short-TTL
/// failure shows how much time the scenario really took (R67): the token
/// ages of every registered box and, after a drop with the previous token,
/// how long after the rotation it was sent against the configured grace.
/// Skip-free: a host too slow to send that drop inside the grace fails with
/// the elapsed time named, never silently.
fn assert_drop_status(w: &W, status: u16) -> Result<()> {
    assert_status(w, status).map_err(|e| {
        let ages: Vec<String> = w.boxes.values().map(|b| format!("mailbox {}: {}", b.alias, b.age())).collect();
        let grace = w.mailbox_grace_secs;
        match w.previous_token_drop_delay {
            Some(d) if d.as_secs_f64() >= grace as f64 => anyhow!(
                "{e} ({}; the drop with the previous token was sent {:.2} s after the rotation, outside the {grace} s grace: the host was too slow for this scenario)",
                ages.join("; "),
                d.as_secs_f64()
            ),
            Some(d) => anyhow!("{e} ({}; the drop with the previous token was sent {:.2} s after the rotation, grace {grace} s)", ages.join("; "), d.as_secs_f64()),
            None => anyhow!("{e} ({})", ages.join("; ")),
        }
    })
}

any_step!(r#"^the drop is refused with status (\d+)$"# =>
    async fn drop_refused(w: &mut W, status: u16) -> Result<()> {
        assert_drop_status(w, status)
    });

any_step!(r#"^the drop is accepted with status (\d+)$"# =>
    async fn drop_accepted(w: &mut W, status: u16) -> Result<()> {
        assert_drop_status(w, status)
    });

any_step!(r#"^the second drop is answered with status (\d+) and the same receipt_id$"# =>
    async fn second_drop_same_receipt(w: &mut W, status: u16) -> Result<()> {
        assert_drop_status(w, status)?;
        let (first, second) = (w.previous_receipt.clone(), w.last_receipt.clone());
        ensure!(first.is_some() && first == second, "receipts differ: first {first:?}, second {second:?}");
        Ok(())
    });

// ----- what the mailbox holds ----------------------------------------------

/// Envelopes of `t` the mailbox holds from `from` (`the box` or `layer1`).
async fn mailbox_count(w: &W, t: MessageType, from: &str) -> Result<usize> {
    if w.device_feature() {
        ensure!(from == "the box", "the fake mailbox of a device feature only records what the box drops");
        return Ok(w.fake_mailbox()?.dropped_of_type(t).len());
    }
    let direction = if from == "the box" { Direction::ToLayer1 } else { Direction::ToBox };
    Ok(w.mailbox()?.envelopes(direction)?.iter().filter(|e| e.message_type == t).count())
}

any_step!(r#"^within (\d+) seconds the mailbox holds (\d+) envelopes? of type "([^"]+)" from (the box|layer1)$"# =>
    async fn within_mailbox_holds(w: &mut W, secs: u64, n: usize, t: String, from: String) -> Result<()> {
        let t = message_type(&t)?;
        let deadline = Deadline::secs(secs);
        loop {
            let count = mailbox_count(w, t, &from).await?;
            if count == n {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s the mailbox holds {count} envelopes of type {t} from {from}, expected {n}");
        }
    });

any_step!(r#"^the mailbox holds (\d+) envelopes? of type "([^"]+)" from (the box|layer1)$"# =>
    async fn mailbox_holds(w: &mut W, n: usize, t: String, from: String) -> Result<()> {
        let t = message_type(&t)?;
        let count = mailbox_count(w, t, &from).await?;
        ensure!(count == n, "the mailbox holds {count} envelopes of type {t} from {from}, expected {n}");
        Ok(())
    });

// ----- the box-side pickup (R106) ------------------------------------------

any_step!(r#"^within (\d+) seconds the box picks up (\d+) envelopes? of type "([^"]+)" from mailbox "([^"]+)"$"# =>
    async fn within_box_picks_up(w: &mut W, secs: u64, n: usize, t: String, alias: String) -> Result<()> {
        let t = message_type(&t)?;
        let base = w.mailbox()?.base.clone();
        let b = w.registered(&alias)?;
        let deadline = Deadline::secs(secs);
        loop {
            let resp = w.http.get(format!("{base}/v1/mailboxes/{}/pickup", b.mailbox_id)).bearer_auth(&b.token).send().await.context("pickup request")?;
            let status = resp.status().as_u16();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            let mut found: Vec<Envelope> = Vec::new();
            for m in body.get("messages").and_then(Value::as_array).cloned().unwrap_or_default() {
                if let Ok(env) = serde_json::from_value::<Envelope>(m.get("envelope").cloned().unwrap_or(Value::Null)) {
                    if env.message_type == t {
                        found.push(env);
                    }
                }
            }
            if status == 200 && found.len() == n {
                w.picked = found.into_iter().next();
                w.opened = None;
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s the pickup of mailbox {alias:?} answered {status} with {} envelopes of type {t}, expected {n}", found.len());
        }
    });

fn picked_box(w: &W) -> Result<(Envelope, RegisteredBox)> {
    let env = w.picked.clone().ok_or_else(|| anyhow!("no envelope was picked up before this step"))?;
    let b = w.boxes.values().find(|b| b.mailbox_id == env.mailbox_id).cloned().ok_or_else(|| anyhow!("the picked-up envelope names an unknown mailbox"))?;
    Ok((env, b))
}

/// Verify the picked-up reply with Layer-1's key and open it (cached).
async fn opened(w: &mut W) -> Result<Value> {
    if let Some(v) = &w.opened {
        return Ok(v.clone());
    }
    let (env, b) = picked_box(w)?;
    ensure!(env.sender == Sender::Layer1, "the envelope's sender is {}", env.sender);
    let v = b.verify_and_open_reply(env).await?;
    w.opened = Some(v.clone());
    Ok(v)
}

any_step!(r#"^the picked-up envelope is signed with Layer-1's key$"# =>
    /// R27 / R106: the box verifies replies with the Layer-1 key it got at setup.
    async fn picked_signed_by_layer1(w: &mut W) -> Result<()> {
        opened(w).await.map(|_| ())
    });

any_step!(r#"^the opened payload has "([^"]+)" equal to that transaction's transaction_id$"# =>
    async fn opened_has_that_transaction_id(w: &mut W, field: String) -> Result<()> {
        let v = opened(w).await?;
        let expected = w.that_transaction()?.get("transaction_id").cloned().ok_or_else(|| anyhow!("that transaction has no transaction_id"))?;
        let got = lookup(&v, &field).cloned().unwrap_or(Value::Null);
        ensure!(got == expected, "opened payload {field} is {got}, expected {expected}");
        Ok(())
    });

any_step!(r#"^the opened payload has "([^"]+)" equal to "([^"]+)"$"# =>
    async fn opened_has_value(w: &mut W, field: String, value: String) -> Result<()> {
        let v = opened(w).await?;
        let got = lookup(&v, &field).cloned().unwrap_or(Value::Null);
        ensure!(got == parse_value(&format!("\"{value}\"")), "opened payload {field} is {got}, expected {value:?}");
        Ok(())
    });
