//! Startup data loading with clean user-facing errors.

use std::fmt;

use openfnv::assets::{AssetError, AssetSource};
use openfnv::core::FormId;
use openfnv::formats::bsa::BsaError;
use openfnv::formats::esm::{EsmError, PluginSet};
use openfnv::game::{Session, SessionError};
use openfnv::loader::{LoadError, Loader};
use openfnv::world::World;
use openfnv_settings::Settings;

/// A startup data error that stops the app with one actionable message.
#[derive(Debug)]
pub(crate) enum StartupError {
    /// `FalloutNV.esm` could not be opened.
    Plugin {
        /// Underlying plugin error.
        source: EsmError,
    },

    /// `FalloutNV.esm` could not be loaded into the world.
    Load {
        /// Underlying loader error.
        source: LoadError,
    },

    /// The startup cell could not start a session.
    Session {
        /// Underlying session error.
        source: SessionError,
    },

    /// The game archives could not be opened.
    Assets {
        /// Underlying archive error.
        source: AssetError,
    },
}

impl fmt::Display for StartupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plugin { source } => match source {
                EsmError::Io { source, .. } => write!(
                    formatter,
                    "cannot open FalloutNV.esm in the game data directory: {source}; \
                     check paths.game_data_dir or --game-data-dir"
                ),
                other => write!(formatter, "cannot open FalloutNV.esm: {other}"),
            },
            Self::Load { source } => write!(formatter, "cannot load FalloutNV.esm: {source}"),
            Self::Session { source } => {
                write!(formatter, "cannot start the Goodsprings session: {source}")
            }
            Self::Assets { source } => match source {
                AssetError::Archive { name, source } => {
                    write!(formatter, "cannot open {name}: {}", archive_reason(source))
                }
                AssetError::Directory { source } => {
                    write!(formatter, "cannot read the game data directory: {source}")
                }
            },
        }
    }
}

impl std::error::Error for StartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Plugin { source } => Some(source),
            Self::Load { source } => Some(source),
            Self::Session { source } => Some(source),
            Self::Assets { source } => Some(source),
        }
    }
}

/// Returns an archive failure reason without the absolute archive path.
fn archive_reason(source: &BsaError) -> String {
    match source {
        BsaError::Io { source, .. } => source.to_string(),
        BsaError::Invalid { reason, .. } => (*reason).to_string(),
        BsaError::UnsupportedVersion { version, .. } => {
            format!("unsupported BSA version {version:#x}")
        }
        BsaError::Xbox { .. } => "Xbox 360 BSA is not supported".to_string(),
        BsaError::NotFound { .. } => "file not found in archive".to_string(),
        BsaError::Decompress { source, .. } => {
            format!("cannot decompress archive: {source}")
        }
        BsaError::SizeMismatch {
            expected, actual, ..
        } => format!("archive size mismatch: expected {expected}, got {actual}"),
    }
}

/// Opens the startup plugin, world session and game archives.
pub(crate) fn open(
    settings: &Settings,
    cell: FormId,
    cell_radius: i32,
) -> Result<(Session, AssetSource), StartupError> {
    let data_dir = settings.paths.game_data_dir.clone();
    let plugin = data_dir.join("FalloutNV.esm");
    let set = PluginSet::open([plugin]).map_err(|source| StartupError::Plugin { source })?;
    let mut world = World::new();

    Loader::load_set(&set, &mut world).map_err(|source| StartupError::Load { source })?;

    let session = Session::new(world, cell, cell_radius)
        .map_err(|source| StartupError::Session { source })?;
    let assets = AssetSource::open(&data_dir).map_err(|source| StartupError::Assets { source })?;

    Ok((session, assets))
}

#[cfg(test)]
mod tests {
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
}
