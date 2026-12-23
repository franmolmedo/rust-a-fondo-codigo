#![doc = include_str!("../doctests.md")]

pub mod cli;
pub mod config;
pub mod report;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use rust_appendix_lab::data::{Limits, summarize};

use cli::{Cli, Command, Format, ReportArgs};

pub fn run(cli: Cli) -> Result<()> {
    let config = config::load(cli.config.as_deref())?;
    let limits = Limits::from(&config.limits);
    match cli.command {
        Command::Summary(args) => {
            let totals = read_totals(&args.input, limits)?;
            print(&totals, args.format.unwrap_or(config.format))
        }
        Command::Low {
            report: ReportArgs { input, format },
            below,
        } => {
            let below = below.unwrap_or(config.low_stock.get());
            let mut totals = read_totals(&input, limits)?;
            totals.retain(|_, quantity| *quantity < below);
            print(&totals, format.unwrap_or(config.format))
        }
        Command::Check { inputs } => {
            let mut failures = 0_usize;
            for input in &inputs {
                if let Err(error) = read_totals(input, limits) {
                    eprintln!("stock: {error:#}");
                    failures += 1;
                }
            }
            ensure!(
                failures == 0,
                "{failures} of {} inputs failed",
                inputs.len()
            );
            Ok(())
        }
    }
}

fn read_totals(path: &Path, limits: Limits) -> Result<BTreeMap<String, u64>> {
    let reader: Box<dyn BufRead> = if path == Path::new("-") {
        Box::new(io::stdin().lock())
    } else {
        let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        Box::new(BufReader::new(file))
    };
    summarize(reader, limits).with_context(|| format!("cannot import {}", path.display()))
}

fn print(totals: &BTreeMap<String, u64>, format: Format) -> Result<()> {
    let mut output = BufWriter::new(io::stdout().lock());
    let result = report::write(&mut output, totals, format);
    report::accept_closed_pipe(result).context("cannot write the report")
}
