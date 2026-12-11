//! Settings resolution tests.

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
    let config: FileConfig = toml::from_str("game_data_dir = \"data\"\n").expect("config parses");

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
fn gameplay_is_a_top_level_table() {
    let file: FileConfig = toml::from_str("[gameplay]\ndifficulty = 4\n").expect("config parses");

    assert_eq!(file.settings.gameplay.difficulty, 4);
}

#[test]
fn a_nested_settings_table_is_unknown() {
    let file: FileConfig =
        toml::from_str("[settings.gameplay]\ndifficulty = 4\n").expect("config parses");

    assert!(file.settings.unknown.contains_key("settings"));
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
