use std::fs::File;
use std::io::BufReader;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use rust_appendix_lab::data::{Limits, summarize};
use stock_store::{Imported, Store};

#[derive(Debug, Parser)]
#[command(name = "stock-db", version, about = "Keep an inventory in SQLite")]
struct Cli {
    #[arg(long, value_name = "FILE", help = "Database file")]
    database: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(about = "Add the quantities of a file, once per key")]
    Import {
        #[arg(help = "Identifier of this delivery")]
        key: String,
        input: PathBuf,
    },
    #[command(about = "Remove units of an item")]
    Withdraw { name: String, amount: NonZeroU64 },
    #[command(about = "Print every item")]
    List,
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("stock-db: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<()> {
    let store = Store::open(&cli.database)
        .await
        .with_context(|| format!("cannot open {}", cli.database.display()))?;
    let result = execute(&store, cli.command).await;
    store.close().await;
    result
}

async fn execute(store: &Store, command: Command) -> Result<()> {
    match command {
        Command::Import { key, input } => {
            let file =
                File::open(&input).with_context(|| format!("cannot open {}", input.display()))?;
            let totals = summarize(BufReader::new(file), Limits::default())
                .with_context(|| format!("cannot import {}", input.display()))?;
            match store.import(&key, &totals).await? {
                Imported::Applied => println!("{key}: {} items imported", totals.len()),
                Imported::AlreadyApplied => println!("{key}: already imported"),
            }
        }
        Command::Withdraw { name, amount } => {
            let remaining = store.withdraw(&name, amount).await?;
            println!("{name},{remaining}");
        }
        Command::List => {
            for item in store.items().await? {
                println!("{},{}", item.name, item.quantity);
            }
        }
    }
    Ok(())
}
