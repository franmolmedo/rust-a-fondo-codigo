use std::process::ExitCode;

use clap::Parser;
use stock_cli::cli::Cli;

fn main() -> ExitCode {
    match stock_cli::run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("stock: {error:#}");
            ExitCode::FAILURE
        }
    }
}
