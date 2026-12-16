use std::io;
use std::path::PathBuf;

use openfnv::formats::bsa::BsaError;
use openfnv::formats::esm::EsmError;
use openfnv_settings::Settings;

use super::*;

fn missing() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

#[test]
fn plugin_io_error_hides_host_path_and_points_to_setting() {
    let error = StartupError::Plugin {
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
