//! `md-portal` binary: tracing init → env → [`Config`] → bind → [`serve`]
//! (BRIEF "Workspace layout"). Logs never carry a password, a session id, a token or a
//! migration key (hard rule 4).

use md_portal::{serve, Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cfg = Config::try_from_env().map_err(anyhow::Error::msg)?;
    let listener = tokio::net::TcpListener::bind(&cfg.bind).await?;
    serve(cfg, listener).await
}
