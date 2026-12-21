use openfnv::core::Seconds;

use std::io;
use std::path::PathBuf;

use openfnv::assets::{ArchiveFailure, ArchiveName};
use openfnv::formats::bsa::BsaError;
use openfnv::formats::esm::EsmError;
use openfnv::game::Input;
use openfnv_settings::Settings;

use super::*;

fn missing() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

fn archive_error_message(failure: ArchiveFailure) -> String {
    StartupError::Assets {
        source: AssetError::Archive { failure },
    }
    .to_string()
}

#[test]
fn plugin_io_error_hides_host_path_and_points_to_setting() {
    let error = StartupError::Plugin {
        failure: NamedFailure::new(
            BASE_PLUGIN,
            EsmError::Io {
                path: PathBuf::from("/host/game/FalloutNV.esm"),
                source: missing(),
            },
        ),
    };
    let message = error.to_string();

    assert!(message.contains("FalloutNV.esm"), "{message}");
    assert!(message.contains("--game-data-dir"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn archive_io_error_hides_host_path() {
    let failure = ArchiveFailure {
        name: ArchiveName::from("Fallout - Meshes.bsa"),
        source: BsaError::Io {
            path: PathBuf::from("/host/game/Fallout - Meshes.bsa"),
            source: missing(),
        },
    };
    let message = archive_error_message(failure);

    assert!(message.contains("Fallout - Meshes.bsa"), "{message}");
    assert!(!message.contains("/host/game"), "{message}");
}

#[test]
fn archive_format_error_hides_host_path() {
    let failure = ArchiveFailure {
        name: ArchiveName::from("Fallout - Textures.bsa"),
        source: BsaError::Invalid {
            path: PathBuf::from("/host/game/Fallout - Textures.bsa"),
            reason: "bad header",
        },
    };
    let message = archive_error_message(failure);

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
        &error,
        StartupError::Plugin { failure }
            if failure.name() == BASE_PLUGIN && matches!(failure.source(), EsmError::Io { .. })
    ));

    let message = error.to_string();
    assert!(message.contains("cannot open FalloutNV.esm"), "{message}");
    assert!(!message.contains("openfnv-missing-data"), "{message}");
}

#[test]
fn load_error_has_a_clear_message() {
    let error = StartupError::Load {
        failure: NamedFailure::new(
            BASE_PLUGIN,
            LoadError::MissingCell {
                cell: FormId::from_raw(0x000d_aebb),
            },
        ),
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

/// Returns settings for the installed retail data directory when available.
fn installed_settings() -> Option<Settings> {
    let data_dir = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;
    let mut settings = Settings::default();
    settings.paths.game_data_dir = PathBuf::from(data_dir);

    Some(settings)
}

#[test]
fn normal_startup_loads_honest_hearts_rain_script_when_available() {
    let Some(settings) = installed_settings() else {
        return;
    };
    let (mut session, _assets) =
        open(&settings, FormId::from_raw(0x000d_aebb), 2).expect("open installed plugins");
    let rain = session
        .with_world(|world| {
            world.weather_records().find_map(|entry| {
                (entry.weather.identity.editor_id.as_deref() == Some("NVDLC02ZVRainWeather"))
                    .then(|| world.form_data(entry.handle).map(|data| data.id()))
                    .flatten()
            })
        })
        .expect("Honest Hearts rain weather");

    let paths =
        installed_plugin_paths(&settings.paths.game_data_dir).expect("installed plugin paths");
    let expected_plugin = paths
        .iter()
        .position(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("HonestHearts.esm"))
        })
        .expect("HonestHearts.esm in installed load order");
    assert_eq!(rain.plugin_id().raw(), expected_plugin as u8);
    assert!(session.force_weather(rain, true));
    session.step(Input::default(), Seconds::new(0.016));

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

#[test]
fn normal_startup_spawns_at_doc_mitchells_house_when_available() {
    let Some(settings) = installed_settings() else {
        return;
    };
    let (session, _assets) =
        open(&settings, FormId::from_raw(0x000d_aebb), 2).expect("open installed plugins");
    let pose = session.pose().expect("pose");

    let feet_z = pose.transform.position.z - pose.center_height;
    assert!((pose.transform.position.x + 73_162.93).abs() < 0.1);
    assert!((pose.transform.position.y - 1312.4348).abs() < 0.1);
    assert!((feet_z - 8688.841).abs() < 0.1, "{feet_z}");
    assert!((pose.transform.rotation.yaw + 1.270_798_4).abs() < 1e-4);
}
