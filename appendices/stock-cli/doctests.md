# Stock CLI examples

## AP-I-B002

```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "stock")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Summary {
        input: PathBuf,
    },
    Low {
        input: PathBuf,
        #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
        below: Option<u64>,
    },
    Check {
        #[arg(required = true)]
        inputs: Vec<PathBuf>,
    },
}

let cli = Cli::try_parse_from(["stock", "low", "a.csv", "--below", "8"]).unwrap();
assert!(matches!(cli.command, Command::Low { below: Some(8), .. }));

assert!(Cli::try_parse_from(["stock", "low", "a.csv", "--below", "0"]).is_err());
assert!(Cli::try_parse_from(["stock", "check"]).is_err());
```

## AP-I-B006

```rust
use serde::Deserialize;
use std::num::NonZeroU64;

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Config {
    low_stock: NonZeroU64,
}

impl Default for Config {
    fn default() -> Self {
        Self { low_stock: NonZeroU64::new(5).unwrap() }
    }
}

let config: Config = toml::from_str("").unwrap();
assert_eq!(config.low_stock.get(), 5);

let error = toml::from_str::<Config>("low_stok = 9").unwrap_err();
assert!(error.to_string().contains("unknown field `low_stok`"));

assert!(toml::from_str::<Config>("low_stock = 0").is_err());
```

## AP-I-B007

```rust
use anyhow::Context;
use std::fs::File;

fn open(path: &str) -> anyhow::Result<File> {
    File::open(path).with_context(|| format!("cannot open {path}"))
}

let error = open("missing/stock.csv").unwrap_err();
assert_eq!(error.to_string(), "cannot open missing/stock.csv");
assert_eq!(error.chain().count(), 2);
assert!(error.downcast_ref::<std::io::Error>().is_some());
```
