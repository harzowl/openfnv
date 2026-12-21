#![deny(unsafe_code)]

//! Engine settings for the OpenFNV game executable.
//!
//! The default surface is `openfnv.toml` plus `--set`. Fields opt into a
//! dedicated flag with `#[config(cli)]` and into an environment alias with
//! `#[config(env)]`.
//!
//! ```no_run
//! use openfnv_settings::{Settings, TraceTargets};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let settings = Settings::load()?;
//!
//! if settings.diagnostics.trace == TraceTargets::Frame {
//!     println!("frame tracing is on");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! `no_run` keeps documentation tests from reading a developer's config file.

use std::path::PathBuf;

use repo_tools::config::{SettingsSchema, SettingsValueEnum};

/// Generates the section-adapter methods expected by the root settings derive.
macro_rules! composite_section_adapter {
    (
        $section:ident,
        $file:ident,
        $metadata:ident,
        $($field:ident: $component:ident => $binding:ident),+ $(,)?;
        $build:expr
    ) => {
        impl $section {
            /// Field metadata in declaration order for the generated section.
            pub(crate) const FIELDS: &'static [FieldMeta] = &$metadata;

            /// Nested child section metadata for the composite section.
            pub(crate) const CHILD_SECTIONS: &'static [repo_tools::config::SectionMeta] = &[];

            /// Registers command-line arguments for every section field.
            pub(crate) fn add_args(
                mut command: Command,
                path: &str,
                env_prefix: &str,
            ) -> Command {
                $(command = $component::add_args(command, path, env_prefix);)+
                command
            }

            /// Resolves every section field from the merged configuration sources.
            pub(crate) fn resolve(
                matches: &ArgMatches,
                file: Option<$file>,
                path: &str,
                config_path: &Path,
                env_prefix: &str,
                audit: &mut ConfigAudit,
            ) -> Result<Self, ConfigError> {
                $(let $binding = $component::resolve(
                    matches,
                    file.as_ref().map(|file| file.$field.clone()),
                    path,
                    config_path,
                    env_prefix,
                    audit,
                )?;)+

                Ok($build)
            }

            /// Collects every dotted `--set` target for the section fields.
            pub(crate) fn collect_set_targets(path: &str, out: &mut Vec<String>) {
                $($component::collect_set_targets(path, out);)+
            }

            /// Collects every field metadata entry for schema validation.
            pub(crate) const fn collect_fields(
                buf: &mut [Option<FieldMeta>],
                len: &mut usize,
            ) {
                $($component::collect_fields(buf, len);)+
            }
        }
    };
}

pub use repo_tools::config::{ConfigError, UiValue};

mod antialiasing;
mod graphics;
mod legacy;
mod lod;

pub use antialiasing::Antialiasing;
use graphics::__SettingsSchemaGraphicsFile;
pub use graphics::{Graphics, GraphicsEffects};
pub use legacy::LegacyField;
pub use legacy::{LegacySettingChange, LegacySettingValue};
use lod::__SettingsSchemaLodFile;
pub use lod::{Lod, LodDistances, LodFades, LodTerrain};

/// Every engine setting for the game executable.
///
/// ```no_run
/// println!("{}", openfnv_settings::Settings::markdown());
/// ```
#[derive(Debug, Clone, SettingsSchema)]
#[config(
    prefix = "OPENFNV",
    file = "openfnv.toml",
    title = "OpenFNV",
    app = "openfnv"
)]
pub struct Settings {
    /// Filesystem paths used by OpenFNV.
    #[config(section)]
    pub paths: Paths,

    /// Diagnostic output and tracing.
    #[config(section)]
    pub diagnostics: Diagnostics,

    /// Temporary debug session controls.
    #[config(section)]
    pub debug: Debug,

    /// Gameplay timing and simulation settings.
    #[config(section)]
    pub gameplay: Gameplay,

    /// Monitor and window presentation options.
    #[config(section, in_ui = "Display")]
    pub display: Display,

    /// Graphics features for the 3D scene.
    #[config(section, in_ui = "Graphics")]
    pub graphics: Graphics,

    /// Draw distances, fades and level-of-detail thresholds.
    #[config(section)]
    pub lod: Lod,
}

/// Filesystem paths used by OpenFNV.
#[derive(Debug, Clone, SettingsSchema)]
pub struct Paths {
    /// Directory containing FalloutNV.esm and the game archives.
    ///
    /// Required; there is no platform default for game data.
    ///
    /// ```sh
    /// openfnv --game-data-dir "/path/to/Fallout New Vegas/Data"
    /// ```
    #[config(cli, env, secret, required)]
    pub game_data_dir: PathBuf,

    /// Directory for logs, saves and trace reports.
    ///
    /// Defaults to the platform data directory and is created on first run.
    ///
    /// ```toml
    /// [paths]
    /// data_dir = "/path/to/openfnv-data"
    /// ```
    #[config(
        cli,
        env,
        secret,
        default = repo_tools::config::default_data_dir("openfnv"),
        default_text = "platform data directory"
    )]
    pub data_dir: PathBuf,
}

/// Diagnostic output and tracing.
#[derive(Debug, Clone, SettingsSchema)]
pub struct Diagnostics {
    /// Which trace event groups to record.
    ///
    /// `off` disables tracing, `all` records every OpenFNV span and frame, and
    /// `cpu`, `gpu` and `frame` select one group. A bare `--trace` means all.
    ///
    /// ```sh
    /// openfnv --trace frame
    /// ```
    #[config(
        cli,
        env,
        value_enum,
        implicit = TraceTargets::All,
        default = TraceTargets::Off
    )]
    pub trace: TraceTargets,

    /// Where `--trace` writes the report; a missing parent directory is created.
    ///
    /// Defaults to a timestamped file under the data directory's `logs/traces/`.
    ///
    /// ```sh
    /// openfnv --trace-out trace.json
    /// ```
    #[config(
        cli,
        env,
        secret,
        default_text = "a timestamped file under <data-dir>/logs/traces/"
    )]
    pub trace_out: Option<PathBuf>,
}

/// Temporary debug session controls.
#[derive(Debug, Clone, SettingsSchema)]
pub struct Debug {
    /// Character movement speed in game units per second.
    ///
    /// The slider covers 50 to 1000; the default matches the player
    /// controller's normal ground speed.
    #[config(default = 308.0, ui = "slider", min = 50.0, max = 1000.0, step = 0.5)]
    pub move_speed: f32,

    /// Game hour displayed and edited by the time slider.
    ///
    /// The session clock advances after edits and writes the current hour back
    /// so the slider follows time of day.
    #[config(
        default = 10.0,
        ui = "slider",
        min = 0.0,
        max = 24.0,
        step = 0.25,
        format = "clock"
    )]
    pub game_hour: f32,

    /// Whether debug flight is enabled for the player.
    #[config(default = false, ui = "toggle")]
    pub flying: bool,

    /// Whether the debug HDR sliders override the resolved image-space HDR values.
    #[config(default = false, ui = "toggle")]
    pub hdr_override: bool,

    /// Override for the HDR target luminance.
    #[config(default = 1.2, ui = "slider", min = 0.1, max = 4.0, step = 0.05)]
    pub hdr_target_luminance: f32,

    /// Override for the HDR upper luminance clamp.
    #[config(default = 1.0, ui = "slider", min = 0.1, max = 3.0, step = 0.05)]
    pub hdr_upper_luminance_clamp: f32,

    /// Override for the HDR eye-adaptation speed exponent.
    #[config(default = 0.9, ui = "slider", min = 0.0, max = 1.0, step = 0.01)]
    pub hdr_eye_adapt_speed: f32,

    /// Override for the HDR bright-pass clamp.
    #[config(default = 0.6, ui = "slider", min = 0.0, max = 2.0, step = 0.01)]
    pub hdr_bright_clamp: f32,

    /// Override for the HDR bright-pass scale.
    #[config(default = 2.0, ui = "slider", min = 0.0, max = 6.0, step = 0.05)]
    pub hdr_bright_scale: f32,

    /// Override for the HDR bloom blur radius.
    #[config(default = 7.0, ui = "slider", min = 0.0, max = 7.0, step = 0.5)]
    pub hdr_blur_radius: f32,

    /// Override for the minimum HDR exposure multiplier.
    #[config(default = 0.5, ui = "slider", min = 0.1, max = 2.0, step = 0.05)]
    pub hdr_min_exposure: f32,

    /// Override for the maximum HDR exposure multiplier.
    #[config(default = 2.0, ui = "slider", min = 1.0, max = 8.0, step = 0.05)]
    pub hdr_max_exposure: f32,
}

/// Gameplay timing and simulation settings.
#[derive(Debug, Clone, SettingsSchema)]
pub struct Gameplay {
    /// Default delay between quest script updates in seconds.
    ///
    /// Quests with their own non-zero script delay keep that delay. This
    /// setting supplies the default and the startup stagger scale.
    #[config(default = 5.0, legacy_field = "fQuestScriptDelayTime")]
    pub quest_script_delay: f32,
}

/// Monitor and window presentation options.
#[derive(Debug, Clone, SettingsSchema)]
pub struct Display {
    /// Whether frame presentation waits for vertical synchronization.
    ///
    /// Enabled by default, matching the retail display option and the default
    /// 60 fps frame cap. Turning it off uses Bevy's unsynchronized present
    /// mode so tearing is possible.
    ///
    /// ```toml
    /// [display]
    /// vsync = true
    /// ```
    #[config(default = true, ui = "toggle", legacy_field = "iPresentInterval")]
    pub vsync: bool,
}

/// Groups of trace events the layer may record; TOML uses the kebab-case names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, SettingsValueEnum)]
pub enum TraceTargets {
    /// Tracing is disabled.
    #[default]
    Off,

    /// Record every OpenFNV span and frame.
    All,

    /// Record CPU-side spans and frames.
    Cpu,

    /// Record only render spans and frames.
    Gpu,

    /// Record only frame durations.
    Frame,
}

impl TraceTargets {
    /// `false` only for `Off`; trace setup and frame-event recording gate on this.
    pub fn enabled(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// `cpu` keeps every target except `openfnv_render`, `gpu` keeps only render
    /// targets, and `frame` keeps none because it records frames only.
    pub fn records_span(self, target: &str) -> bool {
        match self {
            Self::Off => false,
            Self::All => true,
            Self::Cpu => !target.starts_with("openfnv_render"),
            Self::Gpu => target.starts_with("openfnv_render"),
            Self::Frame => false,
        }
    }

    /// Frame events are recorded alongside spans in every mode except `Off`.
    pub fn records_frame(self) -> bool {
        self.enabled()
    }
}

#[cfg(test)]
mod tests;
