//! `md-mailbox` binary: tracing init → env → [`Config`] → bind → [`serve`]
//! (BRIEF "Workspace layout"). Logs never carry a token or an envelope (R67, R27).

use md_mailbox::{serve, Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = Config::from_env()?;
    let listener = tokio::net::TcpListener::bind(&cfg.bind).await?;
    serve(cfg, listener).await
}
