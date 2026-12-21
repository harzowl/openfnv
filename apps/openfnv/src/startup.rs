//! Startup data loading with clean user-facing errors.

use std::fmt;

use openfnv::assets::{AssetError, AssetSource};

#[cfg(test)]
use openfnv::core::FormId;
use openfnv::formats::bsa::BsaError;
use openfnv::formats::esm::{EsmError, PluginHeader, PluginLibrary, installed_plugin_paths};
use openfnv::formats::nif::Nif;
use openfnv::game::StartupWorld;

#[cfg(test)]
use openfnv::game::{Session, SessionError};
use openfnv::loader::{DeferredLoad, LoadError};
use openfnv::world::World;
use openfnv_settings::Settings;

/// Base plugin opened by every startup path.
const BASE_PLUGIN: &str = "FalloutNV.esm";

/// Player skeleton model that carries the controller's `BSBound`.
const PLAYER_SKELETON: &str = r"Characters\_Male\skeleton.nif";

/// Static context label paired with one underlying startup failure.
#[derive(Debug)]
pub(crate) struct NamedFailure<E> {
    /// Input name shown before the underlying failure.
    name: &'static str,

    /// Underlying failure source.
    source: E,
}

impl<E> NamedFailure<E> {
    /// Pairs a user-facing name with one underlying error.
    fn new(name: &'static str, source: E) -> Self {
        Self { name, source }
    }

    /// Returns the user-facing name without any host path.
    fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the underlying failure.
    fn source(&self) -> &E {
        &self.source
    }
}

/// A startup data error that stops the app with one actionable message.
#[derive(Debug)]
pub(crate) enum StartupError {
    /// A startup plugin could not be opened.
    Plugin {
        /// Named plugin open failure.
        failure: NamedFailure<EsmError>,
    },

    /// The startup plugin set could not be loaded into the world.
    Load {
        /// Named loader failure.
        failure: NamedFailure<LoadError>,
    },

    /// The startup cell could not start a session.
    #[cfg(test)]
    Session {
        /// Underlying session error.
        source: SessionError,
    },

    /// The installed plugin set could not be opened.
    Plugins {
        /// Underlying plugin error.
        source: EsmError,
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
            Self::Plugin { failure } => match failure.source() {
                EsmError::Io { source, .. } => write!(
                    formatter,
                    "cannot open {} in the game data directory: {source}; \
                     check paths.game_data_dir or --game-data-dir",
                    failure.name()
                ),
                other => write!(formatter, "cannot open {}: {other}", failure.name()),
            },
            Self::Load { failure } => {
                write!(
                    formatter,
                    "cannot load {}: {}",
                    failure.name(),
                    failure.source()
                )
            }

            #[cfg(test)]
            Self::Session { source } => {
                write!(formatter, "cannot start the Goodsprings session: {source}")
            }
            Self::Plugins { source } => match source {
                EsmError::Io { source, .. } => {
                    write!(formatter, "cannot open a game plugin: {source}")
                }
                other => write!(formatter, "cannot open the installed plugins: {other}"),
            },
            Self::Assets { source } => match source {
                AssetError::Archive { failure } => {
                    write!(
                        formatter,
                        "cannot open {}: {}",
                        failure.name(),
                        archive_reason(failure.cause())
                    )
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
            Self::Plugin { failure } => Some(failure.source()),
            Self::Load { failure } => Some(failure.source()),

            #[cfg(test)]
            Self::Session { source } => Some(source),
            Self::Plugins { source } => Some(source),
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
        BsaError::DecompressedTooLarge {
            expected, limit, ..
        } => format!("archive entry declares {expected} bytes, limit {limit}"),
    }
}

/// World and archive source opened from one startup settings snapshot.
pub(crate) struct LoadedWorld {
    /// Startup world containing the loaded plugin records and cells.
    pub(crate) startup: StartupWorld,

    /// Archive source used for models, textures and other game assets.
    pub(crate) assets: AssetSource,
}

impl LoadedWorld {
    /// Opens the startup plugin set and game archives, deferring session start.
    pub(crate) fn load(settings: &Settings) -> Result<Self, StartupError> {
        let data_dir = settings.paths.game_data_dir.clone();
        let base_path = data_dir.join(BASE_PLUGIN);
        PluginHeader::open(&base_path).map_err(|source| StartupError::Plugin {
            failure: NamedFailure::new(BASE_PLUGIN, source),
        })?;

        let paths =
            installed_plugin_paths(&data_dir).map_err(|source| StartupError::Plugins { source })?;
        let library =
            PluginLibrary::open(paths).map_err(|source| StartupError::Plugins { source })?;
        let plugin_names: Vec<String> = library.names().map(str::to_string).collect();
        let mut world = World::new();

        let loaded = DeferredLoad::builder()
            .library(library)
            .world(&mut world)
            .build()
            .map_err(|source| StartupError::Load {
                failure: NamedFailure::new("the installed plugin set", source),
            })?;
        let cells = loaded.cells;

        let assets = AssetSource::builder()
            .data_dir(&data_dir)
            .plugins(plugin_names.clone())
            .build()
            .map_err(|source| StartupError::Assets { source })?;
        let half_extents = player_bound(&assets);
        let startup = StartupWorld::builder()
            .world(world)
            .cells(cells)
            .plugins(plugin_names)
            .half_extents(
                half_extents
                    .unwrap_or_else(openfnv::physics::CharacterConfig::fallback_half_extents),
            )
            .build();

        Ok(Self { startup, assets })
    }
}

/// Opens the startup plugin set, world session and game archives.
#[cfg(test)]
pub(crate) fn open(
    settings: &Settings,
    cell: FormId,
    cell_radius: i32,
) -> Result<(Session, AssetSource), StartupError> {
    let loaded = LoadedWorld::load(settings)?;
    let session = loaded
        .startup
        .start_session(cell, cell_radius)
        .map_err(|source| StartupError::Session { source })?;

    Ok((session, loaded.assets))
}

#[cfg(test)]
mod tests;

/// Returns the player skeleton's `BSBound` half extents when the model loads.
fn player_bound(assets: &AssetSource) -> Option<openfnv::core::Extents> {
    let bytes = assets.read_model(PLAYER_SKELETON)?;
    let nif = match Nif::from_shared_bytes(bytes) {
        Ok(nif) => nif,
        Err(error) => {
            tracing::warn!(%error, "player skeleton NIF could not be read");

            return None;
        }
    };
    let Some(bound) = nif.bound() else {
        tracing::warn!("player skeleton has no BSBound; using fallback bounds");

        return None;
    };

    Some(bound.half_extents)
}
