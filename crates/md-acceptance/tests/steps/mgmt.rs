//! The box's management API (I20 subset; R85 LAN-only + token) and the
//! response assertions shared by every HTTP step: status, JSON fields and
//! keys, notices (R40), the switchboard (R7, R41, R48, R1) and the signed
//! chain head (R46).

use super::{assert_has_keys, assert_status, json_has_key, list, lookup, parse_value, on, W};
use anyhow::{anyhow, ensure, Result};
use cucumber::gherkin::Step;
use md_acceptance::services::MGMT_TOKEN;
use md_core::audit::EventType;
use md_core::messages::AnchorRecord;
use serde_json::{json, Value};

fn docstring(step: &Step) -> Result<String> {
    step.docstring.clone().ok_or_else(|| anyhow!("this step needs a docstring body"))
}

fn only_loopback(ip: &str) -> Result<()> {
    ensure!(ip.trim() == "127.0.0.1", "the in-process suite can only present the peer address 127.0.0.1, not {ip}");
    Ok(())
}

// ----- calls ------------------------------------------------------------------

any_step!(r#"^the customer calls "([^"]+)" on the management API$"# =>
    async fn customer_calls(w: &mut W, call: String) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        w.mgmt(&method, &path, None).await
    });

any_step!(r#"^the customer calls "([^"]+)" on the management API with body:$"# =>
    async fn customer_calls_with_body(w: &mut W, call: String, step: &Step) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        let body = docstring(step)?;
        w.mgmt(&method, &path, Some(&body)).await
    });

any_step!(r#"^the customer calls "([^"]+)" for that notice on the management API$"# =>
    /// R40: acting on the notice (`{id}` is the recorded notice).
    async fn customer_calls_for_notice(w: &mut W, call: String) -> Result<()> {
        ensure!(w.notice_id.is_some(), "no notice was recorded before this step");
        let (method, path) = W::split_call(&call)?;
        w.mgmt(&method, &path, None).await
    });

any_step!(r#"^the customer calls "([^"]+)" for that event on the management API$"# =>
    /// R40: undo of the recorded audit event (`{seq}`).
    async fn customer_calls_for_event(w: &mut W, call: String) -> Result<()> {
        ensure!(w.event_seq.is_some(), "no audit event was recorded before this step");
        let (method, path) = W::split_call(&call)?;
        w.mgmt(&method, &path, None).await
    });

any_step!(r#"^a peer at "([^"]+)" calls "([^"]+)" on the management API with a valid management token$"# =>
    /// R85: the peer is the loopback client of the in-process listener.
    async fn peer_calls_with_token(w: &mut W, ip: String, call: String) -> Result<()> {
        only_loopback(&ip)?;
        let (method, path) = W::split_call(&call)?;
        w.mgmt_as(&method, &path, None, Some(MGMT_TOKEN)).await
    });

any_step!(r#"^a peer at "([^"]+)" calls "([^"]+)" on the management API without a management token$"# =>
    async fn peer_calls_without_token(w: &mut W, ip: String, call: String) -> Result<()> {
        only_loopback(&ip)?;
        let (method, path) = W::split_call(&call)?;
        w.mgmt_as(&method, &path, None, None).await
    });

any_step!(r#"^a peer at "([^"]+)" calls "([^"]+)" on the management API with management token "([^"]+)"$"# =>
    async fn peer_calls_with_given_token(w: &mut W, ip: String, call: String, token: String) -> Result<()> {
        only_loopback(&ip)?;
        let (method, path) = W::split_call(&call)?;
        w.mgmt_as(&method, &path, None, Some(&token)).await
    });

// ----- response assertions ------------------------------------------------------

any_step!(r#"^the response status is (\d+)$"# =>
    async fn response_status(w: &mut W, status: u16) -> Result<()> {
        assert_status(w, status)
    });

any_step!(r#"^the response JSON has "([^"]+)" equal to (.+)$"# =>
    async fn response_json_equal(w: &mut W, field: String, value: String) -> Result<()> {
        let expected = parse_value(&value);
        let got = lookup(&w.last.json, &field).cloned().unwrap_or(Value::Null);
        ensure!(got == expected, "response JSON {field} is {got}, expected {expected}: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the response JSON has "([^"]+)" greater than (-?\d+)$"# =>
    async fn response_json_greater(w: &mut W, field: String, bound: i64) -> Result<()> {
        let got = lookup(&w.last.json, &field).and_then(Value::as_f64).ok_or_else(|| anyhow!("response JSON {field} is not a number: {}", w.last.text))?;
        ensure!(got > bound as f64, "response JSON {field} is {got}, expected > {bound}");
        Ok(())
    });

any_step!(r#"^the response JSON has keys "([^"]+)"$"# =>
    async fn response_json_keys(w: &mut W, keys: String) -> Result<()> {
        assert_has_keys(&w.last.json, &list(&keys))
    });

any_step!(r#"^the response JSON has key "([^"]+)"$"# =>
    async fn response_json_key(w: &mut W, key: String) -> Result<()> {
        assert_has_keys(&w.last.json, &[key])
    });

any_step!(r#"^the response JSON for class "([^"]+)" has "([^"]+)" equal to (.+)$"# =>
    async fn response_json_class_equal(w: &mut W, class: String, field: String, value: String) -> Result<()> {
        let expected = parse_value(&value);
        let view = w.last.json.get(&class).ok_or_else(|| anyhow!("response JSON has no class {class}: {}", w.last.text))?;
        let got = lookup(view, &field).cloned().unwrap_or(Value::Null);
        ensure!(got == expected, "class {class} {field} is {got}, expected {expected}");
        Ok(())
    });

any_step!(r#"^the response JSON for class "([^"]+)" has keys "([^"]+)"$"# =>
    async fn response_json_class_keys(w: &mut W, class: String, keys: String) -> Result<()> {
        let view = w.last.json.get(&class).ok_or_else(|| anyhow!("response JSON has no class {class}: {}", w.last.text))?;
        assert_has_keys(view, &list(&keys))
    });

any_step!(r#"^the response JSON lists a notice for class "([^"]+)" with actions "([^"]+)"$"# =>
    /// R40: the notice carries the enable actions; never a modal.
    async fn response_lists_notice(w: &mut W, class: String, actions: String) -> Result<()> {
        let notices = w.last.json.as_array().cloned().ok_or_else(|| anyhow!("the response is not a list of notices: {}", w.last.text))?;
        let notice = notices.iter().find(|n| n.get("class").and_then(Value::as_str) == Some(class.as_str())).ok_or_else(|| anyhow!("no notice for class {class}: {}", w.last.text))?;
        let expected: Vec<Value> = list(&actions).into_iter().map(Value::String).collect();
        ensure!(notice.get("actions") == Some(&Value::Array(expected.clone())), "notice actions are {:?}, expected {expected:?}", notice.get("actions"));
        w.notice_id = notice.get("id").and_then(Value::as_str).map(str::to_owned);
        Ok(())
    });

any_step!(r#"^the response body does not contain a switchboard$"# =>
    /// R85 @refuses: a refusal carries only its error.
    async fn body_has_no_switchboard(w: &mut W) -> Result<()> {
        let obj = w.last.json.as_object();
        let only_error = obj.is_some_and(|o| o.len() == 1 && o.contains_key("error"));
        ensure!(only_error, "the response carries more than an error: {}", w.last.text);
        for k in ["egress", "capture", "refine_and_sell"] {
            ensure!(!json_has_key(&w.last.json, k), "the response carries a switchboard field {k}: {}", w.last.text);
        }
        Ok(())
    });

any_step!(r#"^the response body does not contain the key "([^"]+)"$"# =>
    /// R24 / R105: never mailbox_id, never pseudonym on the Layer-2 side.
    async fn body_lacks_key(w: &mut W, key: String) -> Result<()> {
        ensure!(!json_has_key(&w.last.json, &key), "the response contains the key {key}: {}", w.last.text);
        ensure!(!w.last.text.contains(&format!("\"{key}\"")), "the response text contains \"{key}\": {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the response body does not contain the value of mailbox "([^"]+)"$"# =>
    async fn body_lacks_mailbox_value(w: &mut W, alias: String) -> Result<()> {
        let id = w.registered(&alias)?.mailbox_id;
        ensure!(!w.last.text.contains(&id), "the response contains the mailbox id: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the response body does not contain the value of pseudonym "([^"]+)"$"# =>
    async fn body_lacks_pseudonym_value(w: &mut W, pseudonym: String) -> Result<()> {
        let hex = w.pseudonym_of(&pseudonym)?;
        ensure!(!w.last.text.contains(&hex), "the response contains the pseudonym: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the string "([^"]+)" does not appear in the response body$"# =>
    async fn body_lacks_string(w: &mut W, s: String) -> Result<()> {
        ensure!(!w.last.text.contains(&s), "the response contains {s:?}: {}", w.last.text);
        Ok(())
    });

// ----- switchboard (R7, R8, R40, R41, R48, R1) ------------------------------------

any_step!(r#"^the switchboard shows class "([^"]+)" with egress (on|off) and capture (on|off) and refine_and_sell (on|off)$"# =>
    async fn switchboard_shows(w: &mut W, class: String, egress: String, capture: String, refine: String) -> Result<()> {
        w.mgmt("GET", "/v1/switchboard", None).await?;
        assert_status(w, 200)?;
        let entry = w.last.json.get(&class).ok_or_else(|| anyhow!("the switchboard has no class {class}: {}", w.last.text))?;
        for (switch, want) in [("egress", on(&egress)), ("capture", on(&capture)), ("refine_and_sell", on(&refine))] {
            let got = entry.get(switch).and_then(Value::as_bool);
            ensure!(got == Some(want), "class {class} {switch} is {got:?}, expected {want}: {entry}");
        }
        Ok(())
    });

any_step!(r#"^the class "([^"]+)" has egress (on|off) and capture (on|off)$"# =>
    /// The customer set the class through the switchboard (the real path:
    /// `switch.changed` and a consent update follow, R7 / R25).
    async fn class_has(w: &mut W, class: String, egress: String, capture: String) -> Result<()> {
        let body = json!({ "egress": on(&egress), "capture": on(&capture) }).to_string();
        w.mgmt("PUT", &format!("/v1/switchboard/{class}"), Some(&body)).await?;
        assert_status(w, 200)
    });

any_step!(r#"^the class "([^"]+)" has never been seen$"# =>
    /// R41: no class, no switch, no notice before the first sight.
    async fn class_never_seen(w: &mut W, class: String) -> Result<()> {
        let board = w.ldef()?.state.switchboard();
        ensure!(!board.contains_key(&class), "the switchboard already knows class {class}");
        let notices = w.ldef()?.state.notices();
        ensure!(!notices.iter().any(|n| n.class == class), "a notice for class {class} is already pending");
        Ok(())
    });

any_step!(r#"^a pending notice exists for class "([^"]+)"$"# =>
    /// R40 / R41: the proxy saw the class once; its notice is pending.
    async fn pending_notice_exists(w: &mut W, class: String) -> Result<()> {
        let state = w.ldef()?.state.clone();
        state.observe_host(&class)?;
        let notice = state.notices().into_iter().find(|n| n.class == class).ok_or_else(|| anyhow!("no pending notice for class {class}"))?;
        w.notice_id = Some(notice.id);
        Ok(())
    });

any_step!(r#"^the latest audit event is a "([^"]+)" for class "([^"]+)"$"# =>
    /// R40: the event the undo refers to.
    async fn latest_event_is(w: &mut W, event_type: String, class: String) -> Result<()> {
        let t: EventType = event_type.parse()?;
        let events = w.ldef()?.events()?;
        let latest = events.last().ok_or_else(|| anyhow!("the audit chain is empty"))?;
        ensure!(latest.event_type == t, "the latest audit event is {} (seq {}), expected {t}", latest.event_type, latest.seq);
        ensure!(latest.payload.get("class").and_then(Value::as_str) == Some(class.as_str()), "the latest {t} is for class {:?}, expected {class}", latest.payload.get("class"));
        w.event_seq = Some(latest.seq);
        Ok(())
    });

any_step!(r#"^the head_signature verifies with the box signing key over the canonical JSON of "([^"]+)"$"# =>
    /// R46 / R27: the head is signed with the box's ML-DSA-65 key.
    async fn head_signature_verifies(w: &mut W, fields: String) -> Result<()> {
        let mut named = list(&fields);
        named.sort();
        let mut expected = vec!["chain_length".to_string(), "head_hash".to_string(), "pseudonym".to_string(), "signed_at".to_string()];
        expected.sort();
        ensure!(named == expected, "the head signature covers {expected:?}, the step names {named:?}");
        let head = &w.last.json;
        let ld = w.ldef()?;
        let record = AnchorRecord {
            pseudonym: ld.pseudonym().to_string(),
            chain_length: head.get("chain_length").and_then(Value::as_u64).ok_or_else(|| anyhow!("no chain_length in {head}"))?,
            head_hash: head.get("head_hash").and_then(Value::as_str).ok_or_else(|| anyhow!("no head_hash in {head}"))?.to_string(),
            signed_at: head.get("signed_at").and_then(Value::as_str).ok_or_else(|| anyhow!("no signed_at in {head}"))?.to_string(),
            head_signature: serde_json::from_value(head.get("head_signature").cloned().unwrap_or(Value::Null))?,
        };
        let key = ld.state.identity()?.verifying_key();
        md_acceptance::offload(move || record.verify(&key).map_err(|e| anyhow!("the head signature does not verify with the box key: {e}"))).await
    });
