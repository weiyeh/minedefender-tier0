//! `md-payments-sim` binary: tracing init → env → [`Config`] → bind → [`serve`]
//! (BRIEF "Workspace layout"). Logs never carry the API key, the webhook secret or a body.

use md_payments_sim::{serve, Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = Config::from_env();
    let listener = tokio::net::TcpListener::bind(&cfg.bind).await?;
    serve(cfg, listener).await
}
