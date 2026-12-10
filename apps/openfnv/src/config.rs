use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use openfnv_game::CellTarget;
use serde::Deserialize;

use crate::settings::SettingsConfig;

/// Where a configured directory came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSource {
    /// The command-line flag.
    Flag,

    /// The environment variable.
    Environment,

    /// `openfnv.toml` in the current directory.
    File,

    /// The built-in default.
    Default,
}

/// Runtime configuration after precedence is applied.
#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    /// The OpenFNV data directory for logs, profiles, and screenshots.
    pub data_dir: PathBuf,

    /// Which source supplied the OpenFNV data directory.
    pub data_source: ConfigSource,

    /// The Fallout: New Vegas game-data directory.
    pub game_data_dir: PathBuf,

    /// Which source supplied the game-data directory.
    pub game_data_source: ConfigSource,

    /// The exterior cell to load.
    pub target: CellTarget,

    /// Resolved OpenFNV settings.
    pub settings: SettingsConfig,

    /// Which source supplied the settings file.
    pub settings_source: ConfigSource,

    /// Unknown settings keys.
    pub settings_warnings: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    #[serde(default)]
    data_dir: Option<PathBuf>,

    #[serde(default)]
    game_data_dir: Option<PathBuf>,

    #[serde(default)]
    target: TargetConfig,

    #[serde(default)]
    settings: SettingsConfig,
}

/// The optional `[target]` table in `openfnv.toml`.
#[derive(Debug, Default, Deserialize)]
struct TargetConfig {
    worldspace: Option<String>,
    cell: Option<String>,
}

/// Directory values gathered before precedence is applied.
struct Inputs {
    data_flag: Option<PathBuf>,
    game_flag: Option<PathBuf>,
    data_env: Option<PathBuf>,
    game_env: Option<PathBuf>,
    file: Option<FileConfig>,
}

const ENV_DATA_DIR: &str = "OPENFNV_DATA_DIR";
const ENV_GAME_DATA_DIR: &str = "OPENFNV_GAME_DATA_DIR";
const CONFIG_FILE: &str = "openfnv.toml";
const APP_DIRECTORY: &str = "OpenFNV";
const DEFAULT_GAME_DATA_DIR: &str = "data";

/// Resolves both directories: flag, then environment, then config file, then default.
pub fn resolve(data_flag: Option<PathBuf>, game_flag: Option<PathBuf>) -> Result<RuntimeConfig> {
    let file = read_file()?;

    Ok(resolve_from(Inputs {
        data_flag,
        game_flag,
        data_env: env_path(ENV_DATA_DIR),
        game_env: env_path(ENV_GAME_DATA_DIR),
        file,
    }))
}

/// Reads `openfnv.toml` when it exists.
fn read_file() -> Result<Option<FileConfig>> {
    let path = Path::new(CONFIG_FILE);
    if !path.exists() {
        return Ok(None);
    }

    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let config = toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;

    Ok(Some(config))
}

/// Applies precedence to already-gathered values.
fn resolve_from(inputs: Inputs) -> RuntimeConfig {
    let settings_loaded = inputs.file.is_some();
    let file = inputs.file.unwrap_or_default();
    let settings = file.settings;
    let settings_warnings = settings.warnings();
    let (data_dir, data_source) = pick(
        inputs.data_flag,
        inputs.data_env,
        file.data_dir,
        default_data_dir(),
    );
    let (game_data_dir, game_data_source) = pick(
        inputs.game_flag,
        inputs.game_env,
        file.game_data_dir,
        PathBuf::from(DEFAULT_GAME_DATA_DIR),
    );

    RuntimeConfig {
        data_dir,
        data_source,
        game_data_dir,
        game_data_source,
        target: target(file.target),
        settings,
        settings_source: if settings_loaded {
            ConfigSource::File
        } else {
            ConfigSource::Default
        },
        settings_warnings,
    }
}

/// Returns the first supplied path and its source.
fn pick(
    flag: Option<PathBuf>,
    environment: Option<PathBuf>,
    file: Option<PathBuf>,
    default: PathBuf,
) -> (PathBuf, ConfigSource) {
    if let Some(path) = flag {
        return (path, ConfigSource::Flag);
    }
    if let Some(path) = environment {
        return (path, ConfigSource::Environment);
    }
    if let Some(path) = file {
        return (path, ConfigSource::File);
    }

    (default, ConfigSource::Default)
}

/// Reads a path from an environment variable when it is set.
fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

/// Returns the platform data directory for OpenFNV.
fn default_data_dir() -> PathBuf {
    data_dir_from(
        std::env::var_os("XDG_DATA_HOME"),
        std::env::var_os("HOME"),
        std::env::var_os("LOCALAPPDATA"),
    )
}

/// Applies the platform directory order to the supplied environment values.
fn data_dir_from(
    xdg_data_home: Option<OsString>,
    home: Option<OsString>,
    local_app_data: Option<OsString>,
) -> PathBuf {
    if cfg!(windows) {
        if let Some(local) = local_app_data {
            return PathBuf::from(local).join(APP_DIRECTORY);
        }
    } else {
        if let Some(xdg) = xdg_data_home {
            return PathBuf::from(xdg).join(APP_DIRECTORY);
        }
        if let Some(home) = home {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_DIRECTORY);
        }
    }

    PathBuf::from(APP_DIRECTORY)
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

    fn inputs() -> Inputs {
        Inputs {
            data_flag: None,
            game_flag: None,
            data_env: None,
            game_env: None,
            file: None,
        }
    }

    fn file_config() -> FileConfig {
        FileConfig {
            data_dir: Some(PathBuf::from("file-data")),
            game_data_dir: Some(PathBuf::from("file-game")),
            target: TargetConfig::default(),
            settings: SettingsConfig::default(),
        }
    }

    #[test]
    fn target_defaults_to_goodsprings() {
        let config: FileConfig =
            toml::from_str("game_data_dir = \"data\"\n").expect("config parses");

        assert_eq!(target(config.target), CellTarget::default());
    }

    #[test]
    fn target_reads_the_optional_table() {
        let config: FileConfig = toml::from_str(
            "game_data_dir = \"data\"\n[target]\nworldspace = \"WastelandNV\"\ncell = \"Goodsprings\"\n",
        )
        .expect("config parses");
        let target = target(config.target);

        assert_eq!(target.worldspace, "WastelandNV");
        assert_eq!(target.cell, "Goodsprings");
    }

    #[test]
    fn flags_override_every_other_source() {
        let config = resolve_from(Inputs {
            data_flag: Some(PathBuf::from("flag-data")),
            game_flag: Some(PathBuf::from("flag-game")),
            data_env: Some(PathBuf::from("env-data")),
            game_env: Some(PathBuf::from("env-game")),
            file: Some(file_config()),
        });

        assert_eq!(config.data_dir, PathBuf::from("flag-data"));
        assert_eq!(config.data_source, ConfigSource::Flag);
        assert_eq!(config.game_data_dir, PathBuf::from("flag-game"));
        assert_eq!(config.game_data_source, ConfigSource::Flag);
    }

    #[test]
    fn environment_overrides_the_config_file() {
        let config = resolve_from(Inputs {
            data_env: Some(PathBuf::from("env-data")),
            game_env: Some(PathBuf::from("env-game")),
            file: Some(file_config()),
            ..inputs()
        });

        assert_eq!(config.data_dir, PathBuf::from("env-data"));
        assert_eq!(config.data_source, ConfigSource::Environment);
        assert_eq!(config.game_data_dir, PathBuf::from("env-game"));
        assert_eq!(config.game_data_source, ConfigSource::Environment);
    }

    #[test]
    fn config_file_overrides_defaults() {
        let config = resolve_from(Inputs {
            file: Some(file_config()),
            ..inputs()
        });

        assert_eq!(config.data_dir, PathBuf::from("file-data"));
        assert_eq!(config.data_source, ConfigSource::File);
        assert_eq!(config.game_data_dir, PathBuf::from("file-game"));
        assert_eq!(config.game_data_source, ConfigSource::File);
    }

    #[cfg(not(windows))]
    #[test]
    fn data_directory_prefers_xdg_then_home() {
        let xdg = data_dir_from(
            Some(OsString::from("/xdg")),
            Some(OsString::from("/home/user")),
            None,
        );
        let home = data_dir_from(None, Some(OsString::from("/home/user")), None);

        assert_eq!(xdg, PathBuf::from("/xdg/OpenFNV"));
        assert_eq!(home, PathBuf::from("/home/user/.local/share/OpenFNV"));
    }
}
