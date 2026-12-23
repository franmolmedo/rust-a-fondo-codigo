use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use stock_service::server::serve;
use stock_store::Store;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(version, about = "Serve an inventory on the local machine")]
struct Cli {
    #[arg(long, value_name = "FILE", help = "Database file")]
    database: PathBuf,
    #[arg(long, default_value_t = 3000, help = "Local port; 0 picks a free one")]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let store = Store::open(&cli.database)
        .await
        .with_context(|| format!("cannot open {}", cli.database.display()))?;
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, cli.port)))
        .await
        .context("cannot open the port")?;
    tracing::info!(address = %listener.local_addr()?, "listening");
    let result = serve(listener, store.clone(), async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl+C");
        }
        tracing::info!("shutting down");
    })
    .await;
    store.close().await;
    result.context("the server failed")
}
