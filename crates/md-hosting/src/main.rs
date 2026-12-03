//! `md-hosting` binary: tracing → [`Config`] → runtime (`MD_RUNTIME`) →
//! HTTP mailbox admin → [`build_state`] → bind → serve (BRIEF2 §4).
//!
//! Logs carry customer ids, container names, statuses and sizes; never a
//! management token, a setup code or a proxy password (hard rule 4), and
//! never a pseudonym or mailbox id (R24: this layer does not see them).

use md_hosting::{
    build_state, runtime_from_config, serve_with_state, Config, HttpMailboxAdmin, MailboxAdmin,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = Config::from_env();
    let bind = cfg.bind.clone();
    let runtime = runtime_from_config(&cfg)?;
    let admin: Arc<dyn MailboxAdmin> = Arc::new(HttpMailboxAdmin::new(
        &cfg.mailbox_url,
        &cfg.mailbox_admin_token,
    )?);
    let state = build_state(cfg, runtime, admin).await?;
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    serve_with_state(state, listener).await
}
