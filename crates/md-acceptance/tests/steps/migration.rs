//! The I11 migration bundle (R116, R6, R26 / A-15, R81, R24): export from
//! the running box or the hosted container, a fresh LocalDefender awaiting
//! its bundle, import (right key, wrong key, tampered bundle, initialised
//! box) and the continued chain, switchboard, identity and consent sequence.

use super::{assert_status, W};
use anyhow::{anyhow, ensure, Result};
use base64::Engine as _;
use cucumber::gherkin::Step;
use md_acceptance::proxy_client::connect_through;
use md_acceptance::services::MGMT_TOKEN;
use md_acceptance::{bytes_contain, Deadline};
use md_core::MessageType;
use md_localdefender::testing::{awaiting_import_config, import_over_http, start_box};
use serde_json::Value;

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

fn looks_like_export(v: &Value) -> bool {
    v.get("migration_key").is_some() && v.get("bundle").is_some() && v.get("bundle_id").is_some()
}

any_step!(r#"^the box has exported a bundle$"# =>
    /// The running box's `POST /v1/account/export` (or the one the previous
    /// step just made), with the box's state snapshotted for the import
    /// assertions.
    async fn box_exported(w: &mut W) -> Result<()> {
        if !looks_like_export(&w.last.json) {
            w.mgmt("POST", "/v1/account/export", None).await?;
            assert_status(w, 200)?;
        }
        let state = w.ldef()?.state.clone();
        w.export = Some(W::capture_export(&state, &w.last.json.clone())?);
        Ok(())
    });

/// Everything an eavesdropper of the export sees: the bundle object's JSON
/// text and the decoded ciphertext and nonce.
fn bundle_bytes(w: &W) -> Result<Vec<Vec<u8>>> {
    let bundle = &w.export()?.bundle;
    let mut out = vec![serde_json::to_vec(bundle)?];
    for field in ["ct", "nonce"] {
        if let Some(b64) = bundle.get(field).and_then(Value::as_str) {
            out.push(B64.decode(b64).map_err(|e| anyhow!("bundle {field} is not base64: {e}"))?);
        }
    }
    Ok(out)
}

fn bundle_lacks(w: &W, needle: &[u8], what: &str) -> Result<()> {
    ensure!(!needle.is_empty(), "{what} is empty");
    for bytes in bundle_bytes(w)? {
        ensure!(!bytes_contain(&bytes, needle), "the bundle bytes contain {what}");
    }
    Ok(())
}

any_step!(r#"^the bundle bytes do not contain the pseudonym of the exported box$"# =>
    /// R24 / R26: the pseudonym travels only inside the sealed identity file.
    async fn bundle_lacks_pseudonym(w: &mut W) -> Result<()> {
        let pseudonym = w.export()?.pseudonym.clone();
        bundle_lacks(w, pseudonym.as_bytes(), "the pseudonym")
    });

any_step!(r#"^the bundle bytes do not contain the mailbox id of the exported box$"# =>
    async fn bundle_lacks_mailbox_id(w: &mut W) -> Result<()> {
        let id = w.export()?.mailbox_id.clone().ok_or_else(|| anyhow!("the exported box had no mailbox session"))?;
        bundle_lacks(w, id.as_bytes(), "the mailbox id")
    });

any_step!(r#"^the bundle bytes do not contain the string "([^"]+)"$"# =>
    /// R26: the switchboard and the OreCart are sealed too.
    async fn bundle_lacks_string(w: &mut W, s: String) -> Result<()> {
        bundle_lacks(w, s.as_bytes(), &format!("{s:?}"))
    });

// ----- the fresh LocalDefender (R81) -------------------------------------------------

any_step!(r#"^a fresh localdefender awaiting import$"# =>
    /// `MD_AWAIT_IMPORT=true`, no setup code, no identity: the customer's new
    /// box before its bundle arrives, against the same mailbox.
    async fn fresh_box(w: &mut W) -> Result<()> {
        ensure!(w.fresh_box.is_none(), "a fresh localdefender is already running");
        let client = w.fresh_box_mailbox_client()?;
        let dir = w.run_dir.join("fresh-box");
        std::fs::create_dir_all(&dir)?;
        // `awaiting_import_config` with the production anchoring and
        // telemetry cadence: the restored chain must end with `restore`
        // (R81), not with an anchor or a telemetry event of the box's own.
        let mut cfg = awaiting_import_config(&dir);
        cfg.anchor_every_events = 100;
        cfg.anchor_max_interval_secs = 900;
        cfg.telemetry_interval_secs = 3600;
        let running = start_box(cfg, client).await?;
        ensure!(running.state.awaiting_import(), "the fresh box did not come up awaiting import");
        for (named, target) in &w.dial_overrides {
            running.state.add_dial_override(named, target);
        }
        w.fresh_box = Some(running);
        Ok(())
    });

async fn import_into(w: &mut W, mgmt_base: String, key: &str, bundle: &Value) -> Result<()> {
    let (status, json) = import_over_http(&mgmt_base, MGMT_TOKEN, key, bundle).await?;
    w.last = md_acceptance::world::Response { status, text: json.to_string(), json };
    Ok(())
}

any_step!(r#"^the bundle is imported into the fresh box with the migration key$"# =>
    async fn import_right_key(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let base = w.fresh_box()?.mgmt_base.clone();
        import_into(w, base, &export.migration_key, &export.bundle).await
    });

any_step!(r#"^the bundle is imported into the fresh box with a wrong migration key$"# =>
    /// R26 @refuses: another 32-byte key.
    async fn import_wrong_key(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let base = w.fresh_box()?.mgmt_base.clone();
        let wrong = B64.encode(md_core::pq::random_bytes::<32>().map_err(|e| anyhow!("rng: {e}"))?);
        ensure!(wrong != export.migration_key, "the random key equals the real one");
        import_into(w, base, &wrong, &export.bundle).await
    });

any_step!(r#"^the bundle is imported into the fresh box with the migration key after one ciphertext byte was altered$"# =>
    /// R6 @refuses: AES-GCM's tag catches a single flipped bit.
    async fn import_tampered(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let base = w.fresh_box()?.mgmt_base.clone();
        let mut bundle = export.bundle.clone();
        let ct = bundle.get("ct").and_then(Value::as_str).ok_or_else(|| anyhow!("the bundle has no ct"))?;
        let mut bytes = B64.decode(ct).map_err(|e| anyhow!("ct is not base64: {e}"))?;
        ensure!(!bytes.is_empty(), "the ciphertext is empty");
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0x01;
        bundle["ct"] = Value::String(B64.encode(bytes));
        import_into(w, base, &export.migration_key, &bundle).await
    });

any_step!(r#"^the bundle is imported into the running box with the migration key$"# =>
    /// R81 @refuses: a bundle goes into a fresh box only.
    async fn import_into_running_box(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let base = w.ldef()?.mgmt_base.clone();
        import_into(w, base, &export.migration_key, &export.bundle).await
    });

any_step!(r#"^the import is accepted with status (\d+)$"# =>
    async fn import_accepted(w: &mut W, status: u16) -> Result<()> {
        assert_status(w, status)
    });

any_step!(r#"^the import is refused with status (\d+)$"# =>
    async fn import_refused(w: &mut W, status: u16) -> Result<()> {
        assert_status(w, status)
    });

any_step!(r#"^the import response reports chain_length_before equal to the exported chain length$"# =>
    async fn import_reports_chain_length(w: &mut W) -> Result<()> {
        let expected = w.export()?.chain_length;
        let got = w.last.json.get("chain_length_before").and_then(Value::as_u64);
        ensure!(got == Some(expected), "chain_length_before is {got:?}, expected {expected}: {}", w.last.text);
        Ok(())
    });

any_step!(r#"^the fresh box's audit chain verifies and is one event longer than the exported chain$"# =>
    /// R81: every hash and link recomputed; the restore entry is the only addition.
    async fn fresh_chain_verifies(w: &mut W) -> Result<()> {
        let expected = w.export()?.chain_length + 1;
        let state = w.fresh_box()?.state.clone();
        let length = {
            let chain = state.inner().audit.lock().map_err(|_| anyhow!("audit mutex poisoned"))?;
            chain.verify_chain().map_err(|e| anyhow!("the fresh box's audit chain does not verify: {e}"))?
        };
        ensure!(length == expected, "the fresh box's chain has {length} events, expected {expected}");
        Ok(())
    });

any_step!(r#"^the last event of the fresh box's audit chain is "([^"]+)"$"# =>
    async fn fresh_last_event(w: &mut W, event_type: String) -> Result<()> {
        let state = w.fresh_box()?.state.clone();
        let events = {
            let chain = state.inner().audit.lock().map_err(|_| anyhow!("audit mutex poisoned"))?;
            chain.events(1, 1_000_000)?
        };
        let last = events.last().ok_or_else(|| anyhow!("the fresh box's audit chain is empty"))?;
        ensure!(last.event_type.to_string() == event_type, "the last event is {} (seq {}), expected {event_type}", last.event_type, last.seq);
        Ok(())
    });

any_step!(r#"^the fresh box's switchboard equals the exported box's switchboard$"# =>
    /// R81 / R25: the same classes with the same switches, no change recorded.
    async fn fresh_switchboard_equals(w: &mut W) -> Result<()> {
        let expected = w.export()?.switchboard.clone();
        let got = w.fresh_box()?.state.switchboard();
        ensure!(got == expected, "the fresh box's switchboard differs:\n got {got:?}\n exported {expected:?}");
        ensure!(w.fresh_box()?.state.consent_seq() == w.export()?.consent_seq, "the fresh box's consent_seq differs from the exported one");
        Ok(())
    });

any_step!(r#"^the fresh box reports the same pseudonym and mailbox id as the exported box$"# =>
    /// Same identity + same mailbox ⇒ Layer-1's pseudonym binding holds (R81).
    async fn fresh_identity_equals(w: &mut W) -> Result<()> {
        let export = w.export()?.clone();
        let state = w.fresh_box()?.state.clone();
        let pseudonym = state.pseudonym().map_err(|e| anyhow!("the fresh box has no identity: {e}"))?.to_string();
        ensure!(pseudonym == export.pseudonym, "the fresh box's pseudonym differs from the exported one");
        let mailbox_id = state.session().map(|s| s.mailbox_id);
        ensure!(mailbox_id == export.mailbox_id, "the fresh box's mailbox id differs from the exported one");
        ensure!(!state.awaiting_import(), "the fresh box still reports awaiting_import");
        Ok(())
    });

any_step!(r#"^the fresh box's OreCart holds exactly (\d+) connection_metadata rows? for class "([^"]+)"$"# =>
    /// R6: the gathered rows moved with the bundle.
    async fn fresh_orecart_rows(w: &mut W, n: usize, class: String) -> Result<()> {
        let state = w.fresh_box()?.state.clone();
        let rows = {
            let cart = state.inner().orecart.lock().map_err(|_| anyhow!("orecart mutex poisoned"))?;
            cart.rows(Some(&class), 100_000)?
        };
        ensure!(rows.len() == n, "the fresh box holds {} rows for class {class}, expected {n}", rows.len());
        Ok(())
    });

any_step!(r#"^the fresh box is still awaiting import$"# =>
    /// A refused import leaves nothing behind: no identity, no stores, the
    /// proxy still answers 503.
    async fn fresh_still_awaiting(w: &mut W) -> Result<()> {
        let fresh = w.fresh_box()?;
        ensure!(fresh.state.awaiting_import(), "the fresh box no longer awaits import");
        let dir = fresh.cfg.data_dir().to_path_buf();
        for file in ["identity.json", "audit.db", "orecart.db", "outbox.db", "switchboard.json", "mailbox_session.json"] {
            ensure!(!dir.join(file).exists(), "{} appeared in the fresh box's data directory", file);
        }
        let mgmt_base = fresh.mgmt_base.clone();
        let proxy = fresh.proxy_addr;
        w.call(&mgmt_base, "GET", "/v1/identity", Some(MGMT_TOKEN), None).await?;
        assert_status(w, 200)?;
        ensure!(w.last.json.get("awaiting_import") == Some(&Value::Bool(true)), "/v1/identity does not report awaiting_import: {}", w.last.text);
        ensure!(w.last.json.get("pseudonym") == Some(&Value::Null), "/v1/identity reports a pseudonym: {}", w.last.text);
        let (status, _) = connect_through(proxy, "echo.test:9000", b"").await?;
        ensure!(status == 503, "the fresh box's proxy answered {status}, expected 503");
        Ok(())
    });

any_step!(r#"^the customer calls "([^"]+)" on the fresh box's management API with body:$"# =>
    async fn fresh_box_call(w: &mut W, call: String, step: &Step) -> Result<()> {
        let (method, path) = W::split_call(&call)?;
        let body = step.docstring.clone().ok_or_else(|| anyhow!("this step needs a docstring body"))?;
        let base = w.fresh_box()?.mgmt_base.clone();
        w.call(&base, &method, &path, Some(MGMT_TOKEN), Some(&body)).await
    });

any_step!(r#"^within (\d+) seconds the mailbox holds a consent update from the fresh box with a consent_seq greater than the exported one$"# =>
    /// R81 / R25: the restored box keeps counting from the imported
    /// `consent_seq`, through the same mailbox with the same key.
    async fn mailbox_holds_newer_consent(w: &mut W, secs: u64) -> Result<()> {
        let exported = w.export()?.consent_seq;
        let deadline = Deadline::secs(secs);
        loop {
            let seqs: Vec<u64> = if let Some(fake) = w.ldef.as_ref().and_then(|b| b.fake.clone()) {
                fake.dropped_of_type(MessageType::ConsentUpdate)
                    .iter()
                    .filter_map(|env| fake.open(env).ok())
                    .filter_map(|p| p.get("consent_seq").and_then(Value::as_u64))
                    .collect()
            } else {
                let mailbox = w.mailbox()?;
                let kem = mailbox.layer1_keys().kem.clone();
                mailbox
                    .envelopes(md_mailbox::store::Direction::ToLayer1)?
                    .iter()
                    .filter(|env| env.message_type == MessageType::ConsentUpdate)
                    .filter_map(|env| env.open_payload(&kem).ok())
                    .filter_map(|p| p.get("consent_seq").and_then(Value::as_u64))
                    .collect()
            };
            if seqs.iter().any(|s| *s > exported) {
                return Ok(());
            }
            ensure!(deadline.tick().await, "after {secs} s no consent update with consent_seq > {exported} reached the mailbox (seen: {seqs:?})");
        }
    });

// ---------------------------------------------------------------------------
// The migration check and the removal prompt (owner principle of 2026-11-18)
// ---------------------------------------------------------------------------

/// `GET /v1/account/verification` on the fresh box: the code its owner reads off it.
async fn fresh_box_code(w: &W) -> Result<String> {
    let base = w.fresh_box()?.mgmt_base.clone();
    let resp = w
        .http_nr
        .get(format!("{}/v1/account/verification", base.trim_end_matches('/')))
        .bearer_auth(MGMT_TOKEN)
        .send()
        .await
        .map_err(|e| anyhow!("the fresh box did not answer: {e}"))?;
    ensure!(resp.status().as_u16() == 200, "the fresh box answered {} to GET /v1/account/verification", resp.status());
    let v: Value = resp.json().await.map_err(|e| anyhow!("the fresh box's verification is not JSON: {e}"))?;
    let code = v.pointer("/verification/code").and_then(Value::as_str).ok_or_else(|| anyhow!("no verification.code in {v}"))?;
    ensure!(code.len() == 14 && code.split('-').count() == 3, "the check code {code:?} is not three groups of four");
    Ok(code.to_string())
}

any_step!(r#"^"([^"]+)" enters the check code the fresh box shows$"# =>
    /// `POST /account/transfer/verify` with the code read from the customer's own box.
    async fn enters_box_code(w: &mut W, alias: String) -> Result<()> {
        let code = fresh_box_code(w).await?;
        w.post_form(&alias, "/account/transfer/verify", &[("code", code.as_str())]).await
    });

any_step!(r#"^"([^"]+)" enters the check code "([^"]+)"$"# =>
    async fn enters_given_code(w: &mut W, alias: String, code: String) -> Result<()> {
        w.post_form(&alias, "/account/transfer/verify", &[("code", code.as_str())]).await
    });

any_step!(r#"^the portal database does not contain the check code the fresh box shows$"# =>
    /// The portal keeps a hash only: the code can come from the box alone.
    async fn portal_db_lacks_code(w: &mut W) -> Result<()> {
        let code = fresh_box_code(w).await?;
        let dump = w.stack()?.portal.state.store().dump_text().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!dump.contains(&code) && !dump.contains(&code.replace('-', "")), "the portal database contains the check code");
        Ok(())
    });

any_step!(r#"^"([^"]+)" is prompted to remove the hosted copy$"# =>
    /// The dialog on `/account/transfer`, with both answers.
    async fn is_prompted(w: &mut W, alias: String) -> Result<()> {
        w.browse(&alias, "GET", "/account/transfer", None, &[]).await?;
        ensure!(w.page.status == 200, "the transfer page answered {}", w.page.status);
        for needle in ["class=\"overlay\"", "Your LocalDefender has your data", "This is your choice.", "action=\"/account/migrate/confirm\"", "action=\"/account/transfer/later\""] {
            ensure!(w.page.text.contains(needle), "the removal prompt lacks {needle:?}");
        }
        Ok(())
    });

any_step!(r#"^"([^"]+)" is not prompted to remove the hosted copy$"# =>
    async fn is_not_prompted(w: &mut W, alias: String) -> Result<()> {
        w.browse(&alias, "GET", "/account/transfer", None, &[]).await?;
        ensure!(w.page.status == 200, "the transfer page answered {}", w.page.status);
        ensure!(!w.page.text.contains("class=\"overlay\""), "the removal prompt is shown");
        Ok(())
    });

any_step!(r#"^the prompt says the LocalDefender is up to date$"# =>
    async fn prompt_up_to_date(w: &mut W) -> Result<()> {
        ensure!(w.page.text.contains("Your LocalDefender is up to date"), "the prompt does not say the LocalDefender is up to date");
        Ok(())
    });

any_step!(r#"^the prompt says the hosted service has recorded (\d+) more connections?$"# =>
    async fn prompt_newer(w: &mut W, n: u64) -> Result<()> {
        let needle = format!("has recorded {n} more connection{}.", if n == 1 { "" } else { "s" });
        ensure!(w.page.text.contains(&needle), "the prompt does not say {needle:?}");
        ensure!(w.page.text.contains("href=\"/account/data\""), "the prompt does not offer the download");
        Ok(())
    });

any_step!(r#"^"([^"]+)" answers the prompt with not now$"# =>
    /// `POST /account/transfer/later`: the hosted copy is kept.
    async fn answers_not_now(w: &mut W, alias: String) -> Result<()> {
        w.post_form(&alias, "/account/transfer/later", &[]).await
    });
