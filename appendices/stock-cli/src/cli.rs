use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Deserialize;

#[derive(Debug, Parser)]
#[command(name = "stock", version, about = "Summarize and check inventory files")]
pub struct Cli {
    #[arg(
        long,
        global = true,
        env = "STOCK_CONFIG",
        value_name = "FILE",
        help = "Read settings from a TOML file"
    )]
    pub config: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(about = "Print the total quantity of each item")]
    Summary(ReportArgs),
    #[command(about = "List items whose total is below a threshold")]
    Low {
        #[command(flatten)]
        report: ReportArgs,
        #[arg(
            long,
            value_name = "QUANTITY",
            value_parser = clap::value_parser!(u64).range(1..),
            help = "Override the configured threshold"
        )]
        below: Option<u64>,
    },
    #[command(about = "Validate files without printing totals")]
    Check {
        #[arg(required = true, value_name = "INPUT", help = "Files to check")]
        inputs: Vec<PathBuf>,
    },
}

#[derive(Debug, Args)]
pub struct ReportArgs {
    #[arg(value_name = "INPUT", help = "Input file, or - for standard input")]
    pub input: PathBuf,
    #[arg(long, value_enum, help = "Override the configured output format")]
    pub format: Option<Format>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Text,
    Json,
}
