use std::fs;
use std::io;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};

use rust_appendix_lab::data::Limits;
use serde::Deserialize;
use thiserror::Error;

use crate::cli::Format;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub format: Format,
    pub low_stock: NonZeroU64,
    pub limits: LimitsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            format: Format::default(),
            low_stock: NonZeroU64::MIN.saturating_add(4),
            limits: LimitsConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LimitsConfig {
    pub line_bytes: usize,
    pub total_bytes: u64,
    pub distinct_items: usize,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        let limits = Limits::default();
        Self {
            line_bytes: limits.line_bytes,
            total_bytes: limits.total_bytes,
            distinct_items: limits.distinct_items,
        }
    }
}

impl From<&LimitsConfig> for Limits {
    fn from(config: &LimitsConfig) -> Self {
        Self {
            line_bytes: config.line_bytes,
            total_bytes: config.total_bytes,
            distinct_items: config.distinct_items,
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot read configuration file {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("invalid configuration in {}", path.display())]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
}

pub fn load(path: Option<&Path>) -> Result<Config, ConfigError> {
    let Some(path) = path else {
        return Ok(Config::default());
    };
    let text = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_owned(),
        source,
    })?;
    toml::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_values_keep_their_defaults() {
        let config: Config =
            toml::from_str("low_stock = 8\n[limits]\ndistinct_items = 2\n").unwrap();
        assert_eq!(config.low_stock.get(), 8);
        assert_eq!(config.format, Format::Text);
        assert_eq!(config.limits.distinct_items, 2);
        assert_eq!(config.limits.line_bytes, 256);
    }

    #[test]
    fn misspelled_keys_and_zero_thresholds_are_rejected() {
        assert!(toml::from_str::<Config>("low_stok = 8").is_err());
        assert!(toml::from_str::<Config>("low_stock = 0").is_err());
        assert!(toml::from_str::<Config>("[limits]\nlines = 1").is_err());
    }
}
