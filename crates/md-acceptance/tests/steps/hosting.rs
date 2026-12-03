//! The hosting controller and the in-process containers (R116: one
//! container per customer, with its own data directory, only after
//! activation; R24: hosting and the portal never hold a pseudonym or a
//! mailbox id — the suite reads both from the box itself to prove it; R5:
//! the purge leaves `hosting.purge` last and removes the directory).

use super::proxy::{connect_to, host_of};
use super::{on, W};
use anyhow::{anyhow, ensure, Result};
use md_acceptance::hosted::HOSTING_TOKEN;
use md_acceptance::proxy_client::{plain_payload, proxy_authorization};
use md_acceptance::Deadline;
use md_localdefender::EgressDefault;
use serde_json::Value;

fn live_count(w: &W) -> Result<(usize, usize)> {
    let stack = w.stack()?;
    Ok((stack.hosting.live_customers()?.len(), stack.hosting.runtime.live().len()))
}

any_step!(r#"^hosting has no customer container$"# =>
    /// R116: nothing is hosted before activation (and nothing after the purge).
    async fn hosting_has_no_container(w: &mut W) -> Result<()> {
        let (rows, boxes) = live_count(w)?;
        ensure!(rows == 0, "hosting holds {rows} live customer rows");
        ensure!(boxes == 0, "{boxes} containers are running in-process");
        Ok(())
    });

any_step!(r#"^hosting has exactly (\d+) customer containers?$"# =>
    async fn hosting_has_containers(w: &mut W, n: usize) -> Result<()> {
        let (rows, boxes) = live_count(w)?;
        ensure!(rows == n, "hosting holds {rows} live customer rows, expected {n}");
        ensure!(boxes == n, "{boxes} containers are running in-process, expected {n}");
        Ok(())
    });

any_step!(r#"^the portal shows no container for "([^"]+)"$"# =>
    /// The portal's row and its `GET /api/me/container` both say none.
    async fn portal_shows_no_container(w: &mut W, alias: String) -> Result<()> {
        let email = w.customer(&alias)?.email.clone();
        let store = w.stack()?.portal.state.store();
        let user = store.user_by_email(&email).map_err(|e| anyhow!("portal store: {e}"))?.ok_or_else(|| anyhow!("no account for {alias}"))?;
        let live = store.live_container_for_user(&user.id).map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(live.is_none(), "the portal holds a live container row for {alias}");
        w.browse(&alias, "GET", "/api/me/container", None, &[]).await?;
        ensure!(w.page.status == 404, "/api/me/container answered {} for {alias}, expected 404", w.page.status);
        Ok(())
    });

any_step!(r#"^the container of "([^"]+)" runs in-process with its own data directory$"# =>
    /// R116: one box per customer under the scenario's run directory, with
    /// its identity and stores inside.
    async fn container_runs_in_process(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        ensure!(c.dir.starts_with(&w.run_dir), "{} is not under the scenario's run directory", c.dir.display());
        for file in ["identity.json", "audit.db", "orecart.db", "outbox.db"] {
            ensure!(c.dir.join(file).exists(), "{} has no {file}", c.dir.display());
        }
        ensure!(c.row.handle.as_ref().is_some_and(|h| h.id == c.handle_id), "hosting's handle does not name the running container");
        Ok(())
    });

any_step!(r#"^the container of "([^"]+)" has egress default deny and an empty switchboard$"# =>
    /// R8 / R41: a fresh container denies and knows no class.
    async fn container_is_empty(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        ensure!(c.state.cfg().egress_default == EgressDefault::Deny, "the container's egress default is not deny");
        let board = c.state.switchboard();
        ensure!(board.is_empty(), "the container already knows classes: {:?}", board.keys().collect::<Vec<_>>());
        ensure!(c.state.orecart_count().map_err(|e| anyhow!("{e}"))? == 0, "the container already holds OreCart rows");
        Ok(())
    });

any_step!(r#"^the containers of "([^"]+)" and "([^"]+)" have different data directories$"# =>
    async fn different_dirs(w: &mut W, a: String, b: String) -> Result<()> {
        let (ca, cb) = (w.container_of(&a)?, w.container_of(&b)?);
        ensure!(ca.dir != cb.dir, "both containers use {}", ca.dir.display());
        ensure!(ca.handle_id != cb.handle_id, "both containers are {}", ca.handle_id);
        Ok(())
    });

any_step!(r#"^the containers of "([^"]+)" and "([^"]+)" have different proxy ports$"# =>
    /// Both the port hosting published to the customer and the listener.
    async fn different_ports(w: &mut W, a: String, b: String) -> Result<()> {
        let (ca, cb) = (w.container_of(&a)?, w.container_of(&b)?);
        ensure!(ca.row.proxy_port != cb.row.proxy_port, "both customers were given proxy port {}", ca.row.proxy_port);
        ensure!(ca.proxy_addr.port() != cb.proxy_addr.port(), "both proxies listen on {}", ca.proxy_addr);
        Ok(())
    });

any_step!(r#"^the containers of "([^"]+)" and "([^"]+)" have different pseudonyms and mailbox ids$"# =>
    /// Each box has its own identity and its own mailbox (R24, R105).
    async fn different_identities(w: &mut W, a: String, b: String) -> Result<()> {
        let (ca, cb) = (w.container_of(&a)?, w.container_of(&b)?);
        W::wait_state_registered(&ca.state, 5).await?;
        W::wait_state_registered(&cb.state, 5).await?;
        let (pa, pb) = (ca.state.pseudonym().map_err(|e| anyhow!("{e}"))?.to_string(), cb.state.pseudonym().map_err(|e| anyhow!("{e}"))?.to_string());
        ensure!(pa != pb, "both containers have the same pseudonym");
        let (ma, mb) = (ca.state.session().map(|s| s.mailbox_id), cb.state.session().map(|s| s.mailbox_id));
        ensure!(ma.is_some() && ma != mb, "both containers use the same mailbox");
        Ok(())
    });

any_step!(r#"^the container of "([^"]+)" is registered with the mailbox$"# =>
    /// A-4: the container completed its setup with the one-time code hosting allocated.
    async fn container_registered(w: &mut W, alias: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        W::wait_state_registered(&c.state, 5).await
    });

any_step!(r#"^"([^"]+)" sends "CONNECT ([^"]+)" through their hosted proxy with their credentials$"# =>
    /// A-14: the proxy listener of the customer's own container, with the
    /// username hosting issued and the password the activation page showed.
    async fn customer_connects(w: &mut W, alias: String, target: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let password = w.customer(&alias)?.proxy_password.clone().ok_or_else(|| anyhow!("no proxy password was shown to {alias}"))?;
        let userpass = format!("{}:{password}", c.row.proxy_username);
        let host = host_of(&target);
        connect_to(w, c.proxy_addr, &target, &[proxy_authorization(&userpass)], plain_payload(&host)).await
    });

any_step!(r#"^the container of "([^"]+)" shows class "([^"]+)" with egress (on|off) and capture (on|off) and refine_and_sell (on|off)$"# =>
    /// The box's own switchboard (read directly), after the dashboard acted on it.
    async fn container_shows_class(w: &mut W, alias: String, class: String, egress: String, capture: String, refine: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let board = c.state.switchboard();
        let entry = board.get(&class).ok_or_else(|| anyhow!("the container of {alias} does not know class {class}"))?;
        let got = [entry.switches.egress, entry.switches.capture, entry.switches.refine_and_sell];
        let want = [on(&egress), on(&capture), on(&refine)];
        ensure!(got == want, "class {class} on {alias}'s container is egress {}, capture {}, refine_and_sell {}", got[0], got[1], got[2]);
        Ok(())
    });

any_step!(r#"^the container of "([^"]+)" does not know class "([^"]+)"$"# =>
    /// R116 / R24: one customer's switch never reaches another's box.
    async fn container_lacks_class(w: &mut W, alias: String, class: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        ensure!(!c.state.switchboard().contains_key(&class), "the container of {alias} knows class {class}");
        ensure!(!c.state.notices().iter().any(|n| n.class == class), "the container of {alias} has a notice for {class}");
        Ok(())
    });

any_step!(r#"^the container of "([^"]+)" holds exactly (\d+) connection_metadata rows? for class "([^"]+)"$"# =>
    async fn container_orecart_rows(w: &mut W, alias: String, n: usize, class: String) -> Result<()> {
        let c = w.container_of(&alias)?;
        let deadline = Deadline::secs(3);
        loop {
            let rows = {
                let cart = c.state.inner().orecart.lock().map_err(|_| anyhow!("orecart mutex poisoned"))?;
                cart.rows(Some(&class), 100_000)?
            };
            if rows.len() == n {
                return Ok(());
            }
            if !deadline.tick().await {
                ensure!(rows.len() == n, "the container of {alias} holds {} rows for class {class}, expected {n}", rows.len());
            }
        }
    });

fn identifiers_of(w: &W, alias: &str) -> Result<(String, String)> {
    let c = w.container_of(alias)?;
    let pseudonym = c.state.pseudonym().map_err(|e| anyhow!("{e}"))?.to_string();
    let mailbox_id = c.state.session().map(|s| s.mailbox_id).ok_or_else(|| anyhow!("the container of {alias} has no mailbox session yet"))?;
    Ok((pseudonym, mailbox_id))
}

any_step!(r#"^no page opened by "([^"]+)" contains the mailbox id or the pseudonym of their container$"# =>
    /// R24: the identified side never shows an identifier of the box.
    async fn pages_lack_identifiers(w: &mut W, alias: String) -> Result<()> {
        let (pseudonym, mailbox_id) = identifiers_of(w, &alias)?;
        ensure!(!w.swept_pages.is_empty(), "no pages were opened before this step");
        for (path, body) in &w.swept_pages {
            ensure!(!body.contains(&pseudonym), "{path} contains the pseudonym");
            ensure!(!body.contains(&mailbox_id), "{path} contains the mailbox id");
        }
        Ok(())
    });

any_step!(r#"^the hosting database does not contain the mailbox id or the pseudonym of "([^"]+)"'s container$"# =>
    /// R24: hosting holds the account→container mapping and nothing of the box's identity.
    async fn hosting_db_lacks_identifiers(w: &mut W, alias: String) -> Result<()> {
        let (pseudonym, mailbox_id) = identifiers_of(w, &alias)?;
        let dump = w.stack()?.hosting.dump_text()?;
        ensure!(!dump.contains(&pseudonym), "the hosting database contains the pseudonym");
        ensure!(!dump.contains(&mailbox_id), "the hosting database contains the mailbox id");
        Ok(())
    });

any_step!(r#"^the portal database does not contain the mailbox id or the pseudonym of "([^"]+)"'s container$"# =>
    async fn portal_db_lacks_identifiers(w: &mut W, alias: String) -> Result<()> {
        let (pseudonym, mailbox_id) = identifiers_of(w, &alias)?;
        let dump = w.stack()?.portal.state.store().dump_text().map_err(|e| anyhow!("portal store: {e}"))?;
        ensure!(!dump.contains(&pseudonym), "the portal database contains the pseudonym");
        ensure!(!dump.contains(&mailbox_id), "the portal database contains the mailbox id");
        Ok(())
    });

// ----- after the purge (R5) --------------------------------------------------------

fn old_container_handle(w: &W, alias: &str) -> Result<String> {
    let customer_id = w.last_container_customer_id(alias)?;
    let row = w.stack()?.hosting.state.store.customer(&customer_id).map_err(|e| anyhow!("hosting store: {e}"))?.ok_or_else(|| anyhow!("hosting has no customer {customer_id}"))?;
    row.handle.map(|h| h.id).ok_or_else(|| anyhow!("hosting holds no runtime handle for {alias}'s old container"))
}

any_step!(r#"^the old container of "([^"]+)" ended with "([^"]+)" as its last audit event$"# =>
    /// R5: the box recorded its own purge before the container was removed.
    async fn old_container_last_event(w: &mut W, alias: String, event_type: String) -> Result<()> {
        let handle = old_container_handle(w, &alias)?;
        let tomb = w.stack()?.hosting.runtime.tombstone(&handle).ok_or_else(|| anyhow!("container {handle} was not removed"))?;
        let last = tomb.event_types.last().cloned().unwrap_or_default();
        ensure!(last == event_type, "the old container's last event is {last:?}, expected {event_type:?} (chain: {:?})", tomb.event_types);
        ensure!(tomb.event_types.iter().filter(|t| *t == &event_type).count() == 1, "the old container recorded {event_type} more than once");
        Ok(())
    });

any_step!(r#"^the data directory of "([^"]+)"'s old container is gone$"# =>
    /// R5 / R116: the volume went with the container.
    async fn old_container_dir_gone(w: &mut W, alias: String) -> Result<()> {
        let handle = old_container_handle(w, &alias)?;
        let tomb = w.stack()?.hosting.runtime.tombstone(&handle).ok_or_else(|| anyhow!("container {handle} was not removed"))?;
        ensure!(tomb.volume_removed, "the volume of {handle} was kept");
        ensure!(!tomb.dir.exists(), "{} still exists", tomb.dir.display());
        Ok(())
    });

any_step!(r#"^hosting shows the customer of "([^"]+)" as "([^"]+)"$"# =>
    /// `GET /v1/customers/{id}` with the hosting token.
    async fn hosting_shows_status(w: &mut W, alias: String, status: String) -> Result<()> {
        let customer_id = w.last_container_customer_id(&alias)?;
        let base = w.stack()?.hosting.base.clone();
        let deadline = Deadline::secs(3);
        loop {
            w.call(&base, "GET", &format!("/v1/customers/{customer_id}"), Some(HOSTING_TOKEN), None).await?;
            let got = w.last.json.get("status").and_then(Value::as_str).unwrap_or("").to_string();
            if w.last.status == 200 && got == status {
                ensure!(!w.last.json.get("proxy").and_then(|p| p.get("password")).is_some_and(|p| !p.is_null()), "hosting still answers with a proxy password");
                return Ok(());
            }
            if !deadline.tick().await {
                ensure!(false, "hosting shows the customer as {got:?} (status {}), expected {status:?}: {}", w.last.status, w.last.text);
            }
        }
    });
