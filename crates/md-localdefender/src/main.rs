//! `md-localdefender` binary: tracing → `Config::from_env` → real mailbox
//! client → state → background tasks → bind `MD_PROXY_BIND` and
//! `MD_MGMT_BIND` → serve.

use md_localdefender::Config;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with_target(false)
        .init();
    if let Err(e) = run().await {
        tracing::error!(error = %e, "md-localdefender failed");
        std::process::exit(1);
    }
}

async fn run() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;
    let proxy_listener = TcpListener::bind(&cfg.proxy_bind).await.map_err(|e| anyhow::anyhow!("bind {}: {e}", cfg.proxy_bind))?;
    let mgmt_listener = TcpListener::bind(&cfg.mgmt_bind).await.map_err(|e| anyhow::anyhow!("bind {}: {e}", cfg.mgmt_bind))?;
    tracing::info!(version = md_localdefender::VERSION, "md-localdefender starting");
    md_localdefender::serve(cfg, proxy_listener, mgmt_listener).await
}
