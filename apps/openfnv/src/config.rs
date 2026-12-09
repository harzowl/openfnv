use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use openfnv_game::CellTarget;
use serde::Deserialize;

/// Where the data directory came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSource {
    /// The `--data-dir` flag.
    Flag,

    /// The `OPENFNV_DATA_DIR` environment variable.
    Environment,

    /// `openfnv.toml` in the current directory.
    File,

    /// The built-in default.
    Default,
}

/// Runtime configuration after precedence is applied.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// The resolved game-data directory.
    pub data_dir: PathBuf,

    /// Which source supplied it.
    pub source: ConfigSource,

    /// The exterior cell to load.
    pub target: CellTarget,
}

#[derive(Debug, Deserialize)]
struct FileConfig {
    data_dir: PathBuf,

    #[serde(default)]
    target: TargetConfig,
}

/// The optional `[target]` table in `openfnv.toml`.
#[derive(Debug, Default, Deserialize)]
struct TargetConfig {
    worldspace: Option<String>,
    cell: Option<String>,
}

const ENV_DATA_DIR: &str = "OPENFNV_DATA_DIR";
const CONFIG_FILE: &str = "openfnv.toml";

/// Resolves the data directory: flag, then environment, then config file, then default.
pub fn resolve(flag: Option<PathBuf>) -> Result<RuntimeConfig> {
    if let Some(data_dir) = flag {
        return Ok(RuntimeConfig {
            data_dir,
            source: ConfigSource::Flag,
            target: CellTarget::default(),
        });
    }

    if let Some(value) = std::env::var_os(ENV_DATA_DIR) {
        return Ok(RuntimeConfig {
            data_dir: PathBuf::from(value),
            source: ConfigSource::Environment,
            target: CellTarget::default(),
        });
    }

    let path = Path::new(CONFIG_FILE);
    if path.exists() {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let config: FileConfig =
            toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;

        return Ok(RuntimeConfig {
            data_dir: config.data_dir,
            source: ConfigSource::File,
            target: target(config.target),
        });
    }

    Ok(RuntimeConfig {
        data_dir: PathBuf::from("data"),
        source: ConfigSource::Default,
        target: CellTarget::default(),
    })
}

/// Applies the documented cell defaults to an optional `[target]` table.
fn target(config: TargetConfig) -> CellTarget {
    let defaults = CellTarget::default();

    CellTarget {
        worldspace: config.worldspace.unwrap_or(defaults.worldspace),
        cell: config.cell.unwrap_or(defaults.cell),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_defaults_to_goodsprings() {
        let config: FileConfig = toml::from_str("data_dir = \"data\"\n").expect("config parses");

        assert_eq!(target(config.target), CellTarget::default());
    }

    #[test]
    fn target_reads_the_optional_table() {
        let config: FileConfig = toml::from_str(
            "data_dir = \"data\"\n[target]\nworldspace = \"WastelandNV\"\ncell = \"Goodsprings\"\n",
        )
        .expect("config parses");
        let target = target(config.target);

        assert_eq!(target.worldspace, "WastelandNV");
        assert_eq!(target.cell, "Goodsprings");
    }
}
