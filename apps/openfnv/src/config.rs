use std::ffi::OsString;
use std::path::PathBuf;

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

    /// Debug: treat every cell as a never-reset zone.
    pub debug_never_reset: bool,

    /// Resolved OpenFNV settings.
    pub settings: SettingsConfig,

    /// Which source supplied the settings file.
    pub settings_source: ConfigSource,

    /// Unknown settings keys.
    pub settings_warnings: Vec<String>,

    /// The settings file that was read, if any.
    pub settings_path: Option<PathBuf>,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    #[serde(default)]
    data_dir: Option<PathBuf>,

    #[serde(default)]
    game_data_dir: Option<PathBuf>,

    #[serde(default)]
    debug: DebugConfig,

    #[serde(default)]
    settings: SettingsConfig,
}

/// The optional `[debug]` table in `openfnv.toml`.
#[derive(Debug, Default, Deserialize)]
struct DebugConfig {
    #[serde(default)]
    enable: bool,

    #[serde(default)]
    target: TargetConfig,

    #[serde(default)]
    never_reset: bool,
}

/// The optional `[debug.target]` table in `openfnv.toml`.
#[derive(Debug, Default, Clone, Deserialize)]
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
    settings_path: Option<PathBuf>,
}

const ENV_DATA_DIR: &str = "OPENFNV_DATA_DIR";
const ENV_GAME_DATA_DIR: &str = "OPENFNV_GAME_DATA_DIR";
const CONFIG_FILE_NAME: &str = "openfnv.toml";
const ENV_CONFIG: &str = "OPENFNV_CONFIG";
const APP_DIRECTORY: &str = "openfnv";
const DEFAULT_GAME_DATA_DIR: &str = "data";

/// Resolves both directories: flag, then environment, then config file, then default.
pub fn resolve(
    data_flag: Option<PathBuf>,
    game_flag: Option<PathBuf>,
    config_flag: Option<PathBuf>,
) -> Result<RuntimeConfig> {
    let (file, settings_path) = read_file(config_flag)?;

    Ok(resolve_from(Inputs {
        data_flag,
        game_flag,
        data_env: env_path(ENV_DATA_DIR),
        game_env: env_path(ENV_GAME_DATA_DIR),
        file,
        settings_path,
    }))
}

/// Reads the platform settings file when it exists.
fn read_file(flag: Option<PathBuf>) -> Result<(Option<FileConfig>, Option<PathBuf>)> {
    let path = config_path(flag, env_path(ENV_CONFIG), default_config_file());
    let Some(path) = path else {
        return Ok((None, None));
    };

    if !path.exists() {
        return Ok((None, None));
    }

    let text =
        std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let config = toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;

    Ok((Some(config), Some(path)))
}

/// Returns the explicit flag, environment path or platform default.
fn config_path(
    flag: Option<PathBuf>,
    environment: Option<PathBuf>,
    default: Option<PathBuf>,
) -> Option<PathBuf> {
    flag.or(environment).or(default)
}

/// Returns the platform config file.
fn default_config_file() -> Option<PathBuf> {
    default_config_file_from(env_os("XDG_CONFIG_HOME"), env_os("HOME"), env_os("APPDATA"))
}

/// Applies the platform config order to the supplied environment values.
fn default_config_file_from(
    xdg_config_home: Option<OsString>,
    home: Option<OsString>,
    app_data: Option<OsString>,
) -> Option<PathBuf> {
    if cfg!(windows) {
        return app_data.filter(|value| !value.is_empty()).map(|app| {
            PathBuf::from(app)
                .join(APP_DIRECTORY)
                .join(CONFIG_FILE_NAME)
        });
    }

    if let Some(xdg) = xdg_config_home.filter(|value| !value.is_empty()) {
        return Some(
            PathBuf::from(xdg)
                .join(APP_DIRECTORY)
                .join(CONFIG_FILE_NAME),
        );
    }

    home.filter(|value| !value.is_empty()).map(|home| {
        PathBuf::from(home)
            .join(".config")
            .join(APP_DIRECTORY)
            .join(CONFIG_FILE_NAME)
    })
}

/// Applies precedence to already-gathered values.
fn resolve_from(inputs: Inputs) -> RuntimeConfig {
    let settings_loaded = inputs.file.is_some();
    let file = inputs.file.unwrap_or_default();
    let target = if file.debug.enable {
        target(file.debug.target)
    } else {
        CellTarget::default()
    };
    let debug_never_reset = file.debug.enable && file.debug.never_reset;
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
        target,
        debug_never_reset,
        settings,
        settings_source: if settings_loaded {
            ConfigSource::File
        } else {
            ConfigSource::Default
        },
        settings_warnings,
        settings_path: inputs.settings_path,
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
    env_os(name).map(PathBuf::from)
}

/// Reads a non-empty environment value.
fn env_os(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// Returns the platform data directory for OpenFNV.
fn default_data_dir() -> PathBuf {
    data_dir_from(
        env_os("XDG_DATA_HOME"),
        env_os("HOME"),
        env_os("LOCALAPPDATA"),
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

/// Applies the documented cell defaults to an optional `[debug.target]` table.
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
            settings_path: None,
        }
    }

    fn file_config() -> FileConfig {
        FileConfig {
            data_dir: Some(PathBuf::from("file-data")),
            game_data_dir: Some(PathBuf::from("file-game")),
            debug: DebugConfig::default(),
            settings: SettingsConfig::default(),
        }
    }

    fn resolved_target(config: FileConfig) -> CellTarget {
        resolve_from(Inputs {
            file: Some(config),
            ..inputs()
        })
        .target
    }

    #[test]
    fn target_defaults_to_goodsprings() {
        let config: FileConfig =
            toml::from_str("game_data_dir = \"data\"\n").expect("config parses");

        assert_eq!(resolved_target(config), CellTarget::default());
    }

    #[test]
    fn debug_target_reads_when_enabled() {
        let config: FileConfig = toml::from_str(
            "game_data_dir = \"data\"\n[debug]\nenable = true\n[debug.target]\nworldspace = \"WastelandNV\"\ncell = \"Goodsprings\"\n",
        )
        .expect("config parses");
        let target = resolved_target(config);

        assert_eq!(target.worldspace, "WastelandNV");
        assert_eq!(target.cell, "Goodsprings");
    }

    #[test]
    fn debug_target_is_ignored_without_enable() {
        let config: FileConfig = toml::from_str(
            "game_data_dir = \"data\"\n[debug.target]\nworldspace = \"WastelandNV\"\ncell = \"Goodsprings\"\n",
        )
        .expect("config parses");

        assert_eq!(resolved_target(config), CellTarget::default());
    }

    #[test]
    fn flags_override_every_other_source() {
        let config = resolve_from(Inputs {
            data_flag: Some(PathBuf::from("flag-data")),
            game_flag: Some(PathBuf::from("flag-game")),
            data_env: Some(PathBuf::from("env-data")),
            game_env: Some(PathBuf::from("env-game")),
            file: Some(file_config()),
            settings_path: None,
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

        assert_eq!(xdg, PathBuf::from("/xdg/openfnv"));
        assert_eq!(home, PathBuf::from("/home/user/.local/share/openfnv"));
    }

    #[test]
    fn config_path_prefers_flag_then_environment() {
        let path = config_path(
            Some(PathBuf::from("flag.toml")),
            Some(PathBuf::from("env.toml")),
            Some(PathBuf::from("default.toml")),
        );

        assert_eq!(path, Some(PathBuf::from("flag.toml")));
    }

    #[test]
    fn default_config_uses_xdg_then_home() {
        let xdg = default_config_file_from(
            Some(OsString::from("/xdg")),
            Some(OsString::from("/home/user")),
            None,
        );
        assert_eq!(xdg, Some(PathBuf::from("/xdg/openfnv/openfnv.toml")));

        let home = default_config_file_from(None, Some(OsString::from("/home/user")), None);
        assert_eq!(
            home,
            Some(PathBuf::from("/home/user/.config/openfnv/openfnv.toml"))
        );
    }

    #[test]
    fn an_empty_xdg_config_home_falls_back_to_home() {
        let path = default_config_file_from(
            Some(OsString::new()),
            Some(OsString::from("/home/user")),
            None,
        );

        assert_eq!(
            path,
            Some(PathBuf::from("/home/user/.config/openfnv/openfnv.toml"))
        );
    }
}
