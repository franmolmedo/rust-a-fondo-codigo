use std::num::NonZeroU64;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use reqwest::Url;
use stock_service::client::StockClient;

#[derive(Debug, Parser)]
#[command(version, about = "Use an inventory service")]
struct Cli {
    #[arg(
        long,
        default_value = "http://127.0.0.1:3000",
        help = "Service address"
    )]
    server: Url,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Send a file, once per key")]
    Import { key: String, input: PathBuf },
    #[command(about = "Remove units of an item")]
    Withdraw { name: String, amount: NonZeroU64 },
    #[command(about = "Print every item")]
    List,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = StockClient::new(cli.server)?;
    match cli.command {
        Command::Import { key, input } => {
            let inventory = std::fs::read_to_string(&input)
                .with_context(|| format!("cannot read {}", input.display()))?;
            let result = client.import(&key, &inventory).await?;
            println!("{key}: applied={}", result.applied);
        }
        Command::Withdraw { name, amount } => {
            let item = client.withdraw(&name, amount).await?;
            println!("{},{}", item.name, item.quantity);
        }
        Command::List => {
            for item in client.items().await? {
                println!("{},{}", item.name, item.quantity);
            }
        }
    }
    Ok(())
}
