//! Layer-1 steps: the `/internal` side (consent projection I15, anchor sink
//! I10, metrics I8, refused list) and the Layer-2-facing `/v2` side (I14:
//! R24, R105, R106), polled with 100 ms sleeps for the "within N seconds"
//! sentences.

use super::mailbox::{consent_payload, drop_env};
use super::{assert_has_keys, assert_status, list, on, W};
use anyhow::{anyhow, ensure, Result};
use cucumber::gherkin::Step;
use md_acceptance::services::L2_TOKEN;
use md_acceptance::Deadline;
use md_core::MessageType;
use serde_json::Value;

async fn l1_get(w: &mut W, path: &str) -> Result<()> {
    w.layer1_call("GET", path, None).await
}

/// Remember a listed `/v2/transactions` array and return the list length.
fn remember_list(w: &mut W, path: &str) -> usize {
    let arr = w.last.json.as_array().cloned().unwrap_or_default();
    if path.starts_with("/v2/transactions") {
        w.transactions = arr.clone();
    }
    arr.len()
}

fn docstring(step: &Step) -> Result<String> {
    step.docstring.clone().ok_or_else(|| anyhow!("this step needs a docstring body"))
}

// ----- lists ----------------------------------------------------------------

any_step!(r#"^within (\d+) seconds "GET ([^"]+)" on layer1 lists (\d+) (?:anchors?|metrics?|transactions?)$"# =>
    async fn within_lists(w: &mut W, secs: u64, path: String, n: usize) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            l1_get(w, &path).await?;
            let len = remember_list(w, &path);
            if w.last.status == 200 && len == n {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s GET {path} answered {} listing {len} items, expected {n}: {}", w.last.status, w.last.text);
        }
    });

any_step!(r#"^"GET ([^"]+)" on layer1 lists (\d+) (?:anchors?|metrics?|transactions?)$"# =>
    async fn lists(w: &mut W, path: String, n: usize) -> Result<()> {
        l1_get(w, &path).await?;
        assert_status(w, 200)?;
        let len = remember_list(w, &path);
        ensure!(len == n, "GET {path} lists {len} items, expected {n}: {}", w.last.text);
        Ok(())
    });

// ----- consent projection (I15, R25) ---------------------------------------

any_step!(r#"^within (\d+) seconds "GET ([^"]+)" on layer1 shows consent_seq (\d+)$"# =>
    async fn within_shows_seq(w: &mut W, secs: u64, path: String, seq: u64) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            l1_get(w, &path).await?;
            if w.last.status == 200 && w.last.json.get("consent_seq").and_then(Value::as_u64) == Some(seq) {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s GET {path} answered {}: {}, expected consent_seq {seq}", w.last.status, w.last.text);
        }
    });

any_step!(r#"^"GET ([^"]+)" on layer1 shows consent_seq (\d+)$"# =>
    async fn shows_seq(w: &mut W, path: String, seq: u64) -> Result<()> {
        l1_get(w, &path).await?;
        assert_status(w, 200)?;
        let got = w.last.json.get("consent_seq").and_then(Value::as_u64);
        ensure!(got == Some(seq), "GET {path} shows consent_seq {got:?}, expected {seq}");
        Ok(())
    });

fn class_switch(v: &Value, class: &str, switch: &str) -> Option<bool> {
    v.get("switches")?.get(class)?.get(switch)?.as_bool()
}

any_step!(r#"^within (\d+) seconds "GET ([^"]+)" on layer1 shows class "([^"]+)" with egress (on|off) and capture (on|off)$"# =>
    async fn within_shows_class(w: &mut W, secs: u64, path: String, class: String, egress: String, capture: String) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            l1_get(w, &path).await?;
            let v = &w.last.json;
            if w.last.status == 200 && class_switch(v, &class, "egress") == Some(on(&egress)) && class_switch(v, &class, "capture") == Some(on(&capture)) {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s GET {path} answered {}: {}, expected class {class} egress {egress} capture {capture}", w.last.status, w.last.text);
        }
    });

any_step!(r#"^within (\d+) seconds "GET ([^"]+)" on layer1 shows every class with egress off and capture off$"# =>
    /// R5: after the purge nothing stays opted in on the cloud side.
    async fn within_shows_all_off(w: &mut W, secs: u64, path: String) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            l1_get(w, &path).await?;
            let switches = w.last.json.get("switches").and_then(Value::as_object).cloned().unwrap_or_default();
            let all_off = !switches.is_empty()
                && switches.values().all(|s| s.get("egress").and_then(Value::as_bool) == Some(false) && s.get("capture").and_then(Value::as_bool) == Some(false));
            if w.last.status == 200 && all_off {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s GET {path} answered {}: {}, expected every class off", w.last.status, w.last.text);
        }
    });

any_step!(r#"^"GET ([^"]+)" on layer1 returns status (\d+)$"# =>
    async fn returns_status(w: &mut W, path: String, status: u16) -> Result<()> {
        l1_get(w, &path).await?;
        assert_status(w, status)
    });

any_step!(r#"^the consent projection for "([^"]+)" shows class "([^"]+)" with egress (on|off)$"# =>
    async fn projection_shows_class(w: &mut W, pseudonym: String, class: String, egress: String) -> Result<()> {
        let hex = w.pseudonym_of(&pseudonym)?;
        l1_get(w, &format!("/internal/consent/{hex}")).await?;
        assert_status(w, 200)?;
        let got = class_switch(&w.last.json, &class, "egress");
        ensure!(got == Some(on(&egress)), "projection of {pseudonym} shows class {class} egress {got:?}, expected {egress}: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the consent projection for the box's pseudonym shows refine_and_sell off for class "([^"]+)"$"# =>
    /// R1: refine_and_sell never reaches the projection as true.
    async fn projection_refine_off(w: &mut W, class: String) -> Result<()> {
        let hex = w.ldef()?.pseudonym().to_string();
        l1_get(w, &format!("/internal/consent/{hex}")).await?;
        assert_status(w, 200)?;
        let got = class_switch(&w.last.json, &class, "refine_and_sell");
        ensure!(got == Some(false), "projection shows class {class} refine_and_sell {got:?}, expected off: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the consent projection for "([^"]+)" holds consent_seq (\d+) with class "([^"]+)" egress (on|off)$"# =>
    /// Precondition: a consent event with that seq was applied.
    async fn projection_holds(w: &mut W, pseudonym: String, seq: u64, class: String, egress: String) -> Result<()> {
        let b = w.box_for_pseudonym(&pseudonym)?;
        let payload = consent_payload(&b, seq, &class, "egress", on(&egress));
        let env = b.envelope_off(MessageType::ConsentUpdate, payload).await?;
        let alias = b.alias.clone();
        drop_env(w, &alias, env, None).await?;
        assert_status(w, 202)?;
        let hex = b.pseudonym().to_string();
        let path = format!("/internal/consent/{hex}");
        let deadline = Deadline::secs(5);
        loop {
            l1_get(w, &path).await?;
            if w.last.status == 200 && w.last.json.get("consent_seq").and_then(Value::as_u64) == Some(seq) {
                return Ok(());
            }
            ensure!(deadline.tick().await, "the projection did not reach consent_seq {seq} within 5 s: {}", w.last.text);
        }
    });

// ----- anchor sink (I10, R46) ------------------------------------------------

async fn anchors_of(w: &mut W, pseudonym: &str) -> Result<Vec<Value>> {
    let hex = w.pseudonym_of(pseudonym)?;
    l1_get(w, &format!("/internal/anchors/{hex}")).await?;
    assert_status(w, 200)?;
    Ok(w.last.json.as_array().cloned().unwrap_or_default())
}

any_step!(r#"^the anchor sink holds an anchor for "([^"]+)" with chain_length (\d+)$"# =>
    /// Precondition: a signed head with that length was stored.
    async fn sink_holds_anchor(w: &mut W, pseudonym: String, chain_length: u64) -> Result<()> {
        let before = anchors_of(w, &pseudonym).await?.len();
        let b = w.box_for_pseudonym(&pseudonym)?;
        let payload = serde_json::to_value(b.anchor_record_off(chain_length, b.identity.sig.clone()).await?)?;
        let env = b.envelope_off(MessageType::AnchorRecord, payload).await?;
        let alias = b.alias.clone();
        drop_env(w, &alias, env, None).await?;
        assert_status(w, 202)?;
        let deadline = Deadline::secs(5);
        loop {
            let anchors = anchors_of(w, &pseudonym).await?;
            if anchors.len() == before + 1 {
                return Ok(());
            }
            ensure!(deadline.tick().await, "the anchor sink did not store the anchor within 5 s ({} anchors)", anchors.len());
        }
    });

any_step!(r#"^the latest anchor for "([^"]+)" has chain_length (\d+)$"# =>
    async fn latest_anchor_length(w: &mut W, pseudonym: String, chain_length: u64) -> Result<()> {
        let anchors = anchors_of(w, &pseudonym).await?;
        let latest = anchors.last().ok_or_else(|| anyhow!("no anchors stored for {pseudonym}"))?;
        let got = latest.get("chain_length").and_then(Value::as_u64);
        ensure!(got == Some(chain_length), "latest anchor has chain_length {got:?}, expected {chain_length}");
        Ok(())
    });

any_step!(r#"^the latest anchor for "([^"]+)" has head_signature alg "([^"]+)"$"# =>
    /// R27: the head signature is ML-DSA-65.
    async fn latest_anchor_alg(w: &mut W, pseudonym: String, alg: String) -> Result<()> {
        let anchors = anchors_of(w, &pseudonym).await?;
        let latest = anchors.last().ok_or_else(|| anyhow!("no anchors stored for {pseudonym}"))?;
        let got = latest.pointer("/head_signature/alg").and_then(Value::as_str);
        ensure!(got == Some(alg.as_str()), "latest anchor head_signature.alg is {got:?}, expected {alg}");
        Ok(())
    });

// ----- refused list ----------------------------------------------------------

async fn refused(w: &mut W) -> Result<Vec<Value>> {
    l1_get(w, "/internal/refused").await?;
    assert_status(w, 200)?;
    Ok(w.last.json.as_array().cloned().unwrap_or_default())
}

any_step!(r#"^within (\d+) seconds the refused list on layer1 contains (\d+) (?:entry|entries) with reason containing "([^"]+)"$"# =>
    async fn within_refused_contains(w: &mut W, secs: u64, n: usize, needle: String) -> Result<()> {
        let deadline = Deadline::secs(secs);
        loop {
            let entries = refused(w).await?;
            let matching = entries.iter().filter(|e| e.get("reason").and_then(Value::as_str).is_some_and(|r| r.contains(&needle))).count();
            if matching == n {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s the refused list has {matching} entries with reason containing {needle:?}, expected {n}: {}", w.last.text);
        }
    });

any_step!(r#"^the refused list on layer1 contains (\d+) entries$"# =>
    async fn refused_contains(w: &mut W, n: usize) -> Result<()> {
        let entries = refused(w).await?;
        ensure!(entries.len() == n, "the refused list has {} entries, expected {n}: {}", entries.len(), w.last.text);
        Ok(())
    });

// ----- the Layer-2 side (I14) -------------------------------------------------

any_step!(r#"^layer2 calls "([^"]+)" on layer1 for that transaction$"# =>
    async fn layer2_calls_for_transaction(w: &mut W, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.layer1_call(&method, &path, None).await
    });

any_step!(r#"^layer2 calls "([^"]+)" on layer1 for that transaction with body:$"# =>
    /// R106: a reply addressed by customer_id.
    async fn layer2_calls_for_transaction_with_body(w: &mut W, call: String, step: &Step) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        let body = docstring(step)?;
        w.layer1_call(&method, &path, Some(&body)).await
    });

any_step!(r#"^layer2 calls "([^"]+)" on layer1 with body:$"# =>
    async fn layer2_calls_with_body(w: &mut W, call: String, step: &Step) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        let body = docstring(step)?;
        w.layer1_call(&method, &path, Some(&body)).await
    });

any_step!(r#"^a caller without a layer2 token calls "([^"]+)" on layer1$"# =>
    /// R24 @refuses: the Layer-2 side is closed without its token.
    async fn caller_without_token(w: &mut W, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.layer1_call_as(&method, &path, None, None).await
    });

any_step!(r#"^a caller with the layer2 token calls "([^"]+)" on layer1$"# =>
    /// R24 @refuses: the layer2 token does not open the internal side.
    async fn caller_with_layer2_token(w: &mut W, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.layer1_call_as(&method, &path, None, Some(L2_TOKEN)).await
    });

any_step!(r#"^every listed transaction has keys "([^"]+)"$"# =>
    async fn every_transaction_has_keys(w: &mut W, keys: String) -> Result<()> {
        let keys = list(&keys);
        let items = w.last.json.as_array().cloned().ok_or_else(|| anyhow!("the response is not a list: {}", w.last.text))?;
        ensure!(!items.is_empty(), "no transactions listed");
        for item in &items {
            assert_has_keys(item, &keys)?;
        }
        Ok(())
    });

fn listed_field(w: &W, field: &str) -> Result<Vec<String>> {
    ensure!(!w.transactions.is_empty(), "no transactions were listed before this step");
    w.transactions
        .iter()
        .map(|t| t.get(field).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| anyhow!("a listed transaction lacks {field}: {t}")))
        .collect()
}

any_step!(r#"^the customer_id of every listed transaction is different from the id of mailbox "([^"]+)"$"# =>
    /// R105: customer_id ≠ mailbox_id.
    async fn customer_id_not_mailbox(w: &mut W, alias: String) -> Result<()> {
        let mailbox_id = w.registered(&alias)?.mailbox_id;
        for id in listed_field(w, "customer_id")? {
            ensure!(id != mailbox_id, "customer_id {id} equals the mailbox id");
        }
        Ok(())
    });

any_step!(r#"^the customer_id of every listed transaction is different from pseudonym "([^"]+)"$"# =>
    /// R105: customer_id ≠ pseudonym.
    async fn customer_id_not_pseudonym(w: &mut W, pseudonym: String) -> Result<()> {
        let hex = w.pseudonym_of(&pseudonym)?;
        for id in listed_field(w, "customer_id")? {
            ensure!(id != hex, "customer_id {id} equals the pseudonym");
        }
        Ok(())
    });

any_step!(r#"^the (customer_ids|transaction_ids) of the listed transactions are all different$"# =>
    /// R105: fresh ids per transaction.
    async fn ids_all_different(w: &mut W, which: String) -> Result<()> {
        let field = which.trim_end_matches('s');
        let ids = listed_field(w, field)?;
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        ensure!(unique.len() == ids.len(), "{which} repeat: {ids:?}");
        Ok(())
    });
