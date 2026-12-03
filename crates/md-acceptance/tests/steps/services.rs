//! `Given a running …` steps: every service starts lazily, in-process, on an
//! ephemeral port (R29, R30, R84); the mailbox can be stopped and started
//! again; time passes with real sleeps (short cadences keep them small).

use super::W;
use anyhow::{ensure, Result};
use std::time::Duration;

any_step!(r#"^a running mailbox service$"# =>
    async fn running_mailbox(w: &mut W) -> Result<()> {
        w.ensure_mailbox().await
    });

any_step!(r#"^a running mailbox service with token TTL (\d+) seconds and grace (\d+) seconds?$"# =>
    /// R67: short TTL and grace so expiry and rotation can be observed.
    async fn running_mailbox_with_ttl(w: &mut W, ttl: u64, grace: u64) -> Result<()> {
        ensure!(w.mailbox.is_none(), "the mailbox is already running; its token TTL cannot change");
        w.mailbox_ttl_secs = ttl;
        w.mailbox_grace_secs = grace;
        w.ensure_mailbox().await
    });

any_step!(r#"^a running layer1 service connected to the mailbox$"# =>
    async fn running_layer1(w: &mut W) -> Result<()> {
        w.ensure_layer1().await
    });

any_step!(r#"^a running localdefender with egress default "([^"]+)"$"# =>
    /// R8: `MD_EGRESS_DEFAULT`.
    async fn running_box_egress(w: &mut W, egress_default: String) -> Result<()> {
        w.box_opts.egress_default = egress_default;
        w.ensure_box().await
    });

any_step!(r#"^a running localdefender with proxy credentials "([^"]+)" and egress default "([^"]+)"$"# =>
    /// A-14 / R116: `MD_PROXY_AUTH=username:password` — the hosted proxy is
    /// reachable from the internet, so it serves only its customer.
    async fn running_box_with_proxy_credentials(w: &mut W, userpass: String, egress_default: String) -> Result<()> {
        ensure!(w.ldef.is_none(), "the box is already running; its proxy credentials cannot change");
        w.box_opts.proxy_auth = Some(userpass);
        w.box_opts.egress_default = egress_default;
        w.ensure_box().await
    });

any_step!(r#"^a running localdefender with management allowed CIDRs "([^"]+)"$"# =>
    /// R85: `MD_MGMT_ALLOWED_CIDRS`.
    async fn running_box_cidrs(w: &mut W, cidrs: String) -> Result<()> {
        w.box_opts.cidrs = cidrs;
        w.ensure_box().await
    });

any_step!(r#"^a running localdefender registered with the mailbox$"# =>
    /// A-4: first boot performs the mailbox setup with `MD_SETUP_CODE`.
    async fn running_box_registered(w: &mut W) -> Result<()> {
        w.ensure_box().await?;
        w.wait_registered(5).await
    });

any_step!(r#"^a running localdefender registered with the mailbox and anchoring every (\d+) events or every (\d+) seconds$"# =>
    /// R46: anchoring by growth and by bounded interval.
    async fn running_box_anchoring(w: &mut W, every_events: u64, every_secs: u64) -> Result<()> {
        w.box_opts.anchor_every_events = every_events;
        w.box_opts.anchor_max_interval_secs = every_secs;
        w.ensure_box().await?;
        w.wait_registered(5).await
    });

any_step!(r#"^a running inference simulator$"# =>
    async fn running_sim(w: &mut W) -> Result<()> {
        w.ensure_sim().await.map(|_| ())
    });

any_step!(r#"^a local plain-HTTP echo server at "([^"]+)"$"# =>
    /// The TLS-less origin the proxy scenarios tunnel to (R4).
    async fn echo_server(w: &mut W, host_port: String) -> Result<()> {
        w.echo_server(&host_port).await
    });

any_step!(r#"^the management allowed CIDRs are "([^"]+)"$"# =>
    /// R85: reconfigure the LAN list; a running box restarts with it.
    async fn allowed_cidrs_are(w: &mut W, cidrs: String) -> Result<()> {
        w.box_opts.cidrs = cidrs;
        if w.ldef.is_some() {
            w.restart_box().await?;
        }
        Ok(())
    });

any_step!(r#"^the mailbox service is stopped$"# =>
    async fn mailbox_stopped(w: &mut W) -> Result<()> {
        w.mailbox_stop().await
    });

any_step!(r#"^the mailbox service is started again$"# =>
    async fn mailbox_started_again(w: &mut W) -> Result<()> {
        w.mailbox_start_again().await
    });

any_step!(r#"^(\d+) seconds pass$"# =>
    async fn seconds_pass(_w: &mut W, secs: u64) -> Result<()> {
        tokio::time::sleep(Duration::from_secs(secs)).await;
        Ok(())
    });

any_step!(r#"^no audit events are appended for (\d+) seconds$"# =>
    /// R46: the bounded interval must anchor without growth.
    async fn no_events_for(w: &mut W, secs: u64) -> Result<()> {
        let _ = w.ldef()?;
        tokio::time::sleep(Duration::from_secs(secs)).await;
        Ok(())
    });
