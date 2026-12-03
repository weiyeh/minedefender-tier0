//! `md-layer1` binary: tracing → [`Config`] → [`build_state`] →
//! [`spawn_poller`] → bind → serve (BRIEF "Workspace layout").
//!
//! Logs carry receipt ids, message types and refusal reasons; never a
//! pseudonym next to a mailbox id (R24).

use md_layer1::{build_state, serve_with_state, spawn_poller, Config};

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
    let state = build_state(cfg).await?;
    let poller = spawn_poller(state.clone());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    let result = serve_with_state(state, listener).await;
    poller.abort();
    result
}
