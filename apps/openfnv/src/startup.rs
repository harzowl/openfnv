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
mod tests;
