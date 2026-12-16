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

/// Base plugin opened by every startup path.
const BASE_PLUGIN: &str = "FalloutNV.esm";

/// Add-on plugin loaded by the explicit precipitation test path.
const HONEST_HEARTS_PLUGIN: &str = "HonestHearts.esm";

/// Rain weather editor ID used by the test path.
// TODO(#355): replace this fixed scenario when the explicit test path is removed.
const HONEST_HEARTS_RAIN_WEATHER: &str = "NVDLC02ZVRainWeather";

/// A startup data error that stops the app with one actionable message.
#[derive(Debug)]
pub(crate) enum StartupError {
    /// A startup plugin could not be opened.
    Plugin {
        /// Plugin filename to report without the host path.
        name: &'static str,

        /// Underlying plugin error.
        source: EsmError,
    },

    /// The startup plugin set could not be loaded into the world.
    Load {
        /// Plugin set label to report.
        plugins: &'static str,

        /// Underlying loader error.
        source: LoadError,
    },

    /// The startup cell could not start a session.
    Session {
        /// Underlying session error.
        source: SessionError,
    },

    /// The explicit rain test weather was missing from the add-on.
    TestWeather,

    /// The game archives could not be opened.
    Assets {
        /// Underlying archive error.
        source: AssetError,
    },
}

impl fmt::Display for StartupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plugin { name, source } => match source {
                EsmError::Io { source, .. } => write!(
                    formatter,
                    "cannot open {name} in the game data directory: {source}; \
                     check paths.game_data_dir or --game-data-dir"
                ),
                other => write!(formatter, "cannot open {name}: {other}"),
            },
            Self::Load { plugins, source } => {
                write!(formatter, "cannot load {plugins}: {source}")
            }
            Self::Session { source } => {
                write!(formatter, "cannot start the Goodsprings session: {source}")
            }
            Self::TestWeather => write!(
                formatter,
                "HonestHearts.esm has no rain weather for the precipitation test"
            ),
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
            Self::Plugin { source, .. } => Some(source),
            Self::Load { source, .. } => Some(source),
            Self::Session { source } => Some(source),
            Self::TestWeather => None,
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

/// Chooses the plugin name to include in a startup open error.
fn failed_plugin_name(source: &EsmError, precipitation_test: bool) -> &'static str {
    if precipitation_test {
        if matches!(
            source,
            EsmError::Io { path, .. } if path.ends_with(HONEST_HEARTS_PLUGIN)
        ) {
            return HONEST_HEARTS_PLUGIN;
        }

        return "FalloutNV.esm or HonestHearts.esm";
    }

    BASE_PLUGIN
}

/// Opens the startup plugin set, world session and game archives.
pub(crate) fn open(
    settings: &Settings,
    cell: FormId,
    cell_radius: i32,
) -> Result<(Session, AssetSource), StartupError> {
    let data_dir = settings.paths.game_data_dir.clone();
    let mut plugins = vec![data_dir.join(BASE_PLUGIN)];

    if settings.debug.precipitation_test {
        plugins.push(data_dir.join(HONEST_HEARTS_PLUGIN));
    }

    let set = PluginSet::open(plugins).map_err(|source| StartupError::Plugin {
        name: failed_plugin_name(&source, settings.debug.precipitation_test),
        source,
    })?;
    let mut world = World::new();
    let plugin_label = if settings.debug.precipitation_test {
        "FalloutNV.esm and HonestHearts.esm"
    } else {
        BASE_PLUGIN
    };

    Loader::load_set(&set, &mut world).map_err(|source| StartupError::Load {
        plugins: plugin_label,
        source,
    })?;

    let mut session = Session::new(world, cell, cell_radius)
        .map_err(|source| StartupError::Session { source })?;

    if settings.debug.precipitation_test {
        let rain = session
            .world()
            .forms()
            .find_map(|(form, _)| {
                let weather = session.world().weather_data(form)?;

                (weather.editor_id.as_deref() == Some(HONEST_HEARTS_RAIN_WEATHER))
                    .then(|| session.world().form_data(form).map(|data| data.id()))
                    .flatten()
            })
            .ok_or(StartupError::TestWeather)?;

        if !session.force_weather(rain, true) {
            return Err(StartupError::TestWeather);
        }
    }

    let assets = AssetSource::open(&data_dir).map_err(|source| StartupError::Assets { source })?;

    Ok((session, assets))
}

#[cfg(test)]
mod tests;
