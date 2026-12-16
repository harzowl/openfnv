use std::io;
use std::path::PathBuf;

use openfnv::formats::bsa::BsaError;
use openfnv::formats::esm::EsmError;
use openfnv::game::Input;
use openfnv_settings::Settings;

use super::*;

fn missing() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

#[test]
fn plugin_io_error_hides_host_path_and_points_to_setting() {
    let error = StartupError::Plugin {
        name: BASE_PLUGIN,
        source: EsmError::Io {
            path: PathBuf::from("/host/game/FalloutNV.esm"),
            source: missing(),
        },
    };
    let message = error.to_string();

    assert!(message.contains("FalloutNV.esm"), "{message}");
    assert!(message.contains("--game-data-dir"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn archive_io_error_hides_host_path() {
    let error = StartupError::Assets {
        source: AssetError::Archive {
            name: "Fallout - Meshes.bsa".to_string(),
            source: BsaError::Io {
                path: PathBuf::from("/host/game/Fallout - Meshes.bsa"),
                source: missing(),
            },
        },
    };
    let message = error.to_string();

    assert!(message.contains("Fallout - Meshes.bsa"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn archive_format_error_hides_host_path() {
    let error = StartupError::Assets {
        source: AssetError::Archive {
            name: "Fallout - Textures.bsa".to_string(),
            source: BsaError::Invalid {
                path: PathBuf::from("/host/game/Fallout - Textures.bsa"),
                reason: "bad header",
            },
        },
    };
    let message = error.to_string();

    assert!(message.contains("bad header"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn missing_game_data_returns_clean_plugin_error() {
    let mut settings = Settings::default();
    let missing_dir =
        std::env::temp_dir().join(format!("openfnv-missing-data-{}", std::process::id()));
    settings.paths.game_data_dir = missing_dir;

    let result = open(&settings, FormId::from_raw(0x000d_aebb), 2);
    let Err(error) = result else {
        panic!("expected missing game data error");
    };

    assert!(matches!(
        error,
        StartupError::Plugin {
            name: BASE_PLUGIN,
            source: EsmError::Io { .. }
        }
    ));

    let message = error.to_string();
    assert!(message.contains("cannot open FalloutNV.esm"), "{message}");
    assert!(!message.contains("openfnv-missing-data"), "{message}");
}

#[test]
fn load_error_has_a_clear_message() {
    let error = StartupError::Load {
        plugins: BASE_PLUGIN,
        source: LoadError::MissingCell {
            cell: FormId::from_raw(0x000d_aebb),
        },
    };

    assert!(error.to_string().contains("cannot load FalloutNV.esm"));
}

#[test]
fn session_error_has_a_clear_message() {
    let error = StartupError::Session {
        source: SessionError::MissingCell {
            cell: FormId::from_raw(0x000d_aebb),
        },
    };

    assert!(
        error
            .to_string()
            .contains("cannot start the Goodsprings session")
    );
}

#[test]
fn precipitation_test_reports_the_addon_plugin_name() {
    let error = StartupError::Plugin {
        name: HONEST_HEARTS_PLUGIN,
        source: EsmError::Io {
            path: PathBuf::from("/host/game/HonestHearts.esm"),
            source: missing(),
        },
    };
    let message = error.to_string();

    assert!(
        message.contains("cannot open HonestHearts.esm"),
        "{message}"
    );
    assert!(message.contains("--game-data-dir"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn precipitation_test_weather_error_is_clear() {
    assert!(
        StartupError::TestWeather
            .to_string()
            .contains("HonestHearts.esm has no rain weather")
    );
}

#[test]
fn precipitation_test_loads_honest_hearts_rain_when_available() {
    let Some(data_dir) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let mut settings = Settings::default();
    settings.paths.game_data_dir = PathBuf::from(data_dir);
    settings.debug.precipitation_test = true;

    let (mut session, _assets) =
        open(&settings, FormId::from_raw(0x000d_aebb), 2).expect("open precipitation test");
    session.step(Input::default(), 0.016);

    let mut models: Vec<_> = session
        .active_weather_activators()
        .into_iter()
        .map(|item| item.model.to_ascii_lowercase())
        .collect();
    models.sort();
    assert_eq!(models.len(), 2, "{models:?}");

    for suffix in ["nvdlc02rain.nif", "nvdlc02rain2.nif"] {
        assert!(
            models.iter().any(|model| model.ends_with(suffix)),
            "{models:?}"
        );
    }
}
