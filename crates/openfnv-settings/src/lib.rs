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

use agent_config::{AgentConfig, AgentValueEnum};
pub use agent_config::{ConfigError, UiValue};

mod legacy;
mod lod;

pub use legacy::{LegacySettingChange, LegacySettingValue};
use lod::__AgentConfigLodFile;
pub use lod::Lod;

/// Every engine setting for the game executable.
///
/// ```no_run
/// println!("{}", openfnv_settings::Settings::markdown());
/// ```
#[derive(Debug, Clone, AgentConfig)]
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
#[derive(Debug, Clone, AgentConfig)]
pub struct Paths {
    /// Directory containing FalloutNV.esm and the game archives.
    ///
    /// Required; there is no platform default for game data.
    ///
    /// ```sh
    /// openfnv --game-data-dir "/path/to/Fallout New Vegas/Data"
    /// ```
    #[config(cli, env, required)]
    pub game_data_dir: PathBuf,

    /// Directory for logs, saves and trace reports.
    ///
    /// Defaults to the platform data directory and is created on first run.
    ///
    /// ```toml
    /// [paths]
    /// data_dir = "/home/user/.local/share/openfnv"
    /// ```
    #[config(
        cli,
        env,
        default = agent_config::default_data_dir("openfnv"),
        default_text = "platform data directory"
    )]
    pub data_dir: PathBuf,
}

/// Diagnostic output and tracing.
#[derive(Debug, Clone, AgentConfig)]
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
    /// Defaults to a timestamped file under the data directory's `traces/`.
    ///
    /// ```sh
    /// openfnv --trace-out /tmp/OpenFNV-trace.json
    /// ```
    #[config(cli, env, default_text = "a timestamped file under <data-dir>/traces/")]
    pub trace_out: Option<PathBuf>,
}

/// Temporary debug session controls.
#[derive(Debug, Clone, AgentConfig)]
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
#[derive(Debug, Clone, AgentConfig)]
pub struct Gameplay {
    /// Default delay between quest script updates in seconds.
    ///
    /// Quests with their own non-zero script delay keep that delay. This
    /// setting supplies the default and the startup stagger scale.
    #[config(default = 5.0, legacy_field = "fQuestScriptDelayTime")]
    pub quest_script_delay: f32,

    /// Whether the HUD crosshair reticle is visible.
    ///
    /// Mirrors the retail `bCrossHair` display option and its HUD visibility
    /// flag. Turning it off hides the reticle while leaving all other HUD
    /// state unchanged.
    #[config(
        default = true,
        ui = "toggle",
        in_ui = "Gameplay",
        legacy_field = "bCrossHair"
    )]
    pub crosshair: bool,
}

/// Monitor and window presentation options.
#[derive(Debug, Clone, AgentConfig)]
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

/// Graphics features for the 3D scene.
#[derive(Debug, Clone, AgentConfig)]
pub struct Graphics {
    /// Multisample anti-aliasing mode for the 3D scene.
    ///
    /// The retail display option accepts off, 2x, 4x and 8x samples. The
    /// original engine defaults to off; the high and very high presets use
    /// 4x MSAA.
    ///
    /// ```toml
    /// [graphics]
    /// antialiasing = "off"
    /// ```
    #[config(
        value_enum,
        default = Antialiasing::Off,
        ui = "options",
        legacy_field = "iMultiSample"
    )]
    pub antialiasing: Antialiasing,

    /// Whether the standalone bloom mode runs.
    ///
    /// Bloom mode adds the bright-pass glow without dynamic auto exposure.
    /// It conflicts with `auto_exposure`: enabling one disables the other.
    /// HDR auto exposure keeps its own image-space bright pass.
    ///
    /// ```toml
    /// [graphics]
    /// bloom = true
    /// auto_exposure = false
    /// ```
    #[config(default = false, ui = "toggle", conflict = ["auto_exposure"])]
    pub bloom: bool,

    /// Whether the engine's HDR image-space auto exposure mode runs.
    ///
    /// This is New Vegas's internal HDR eye adaptation: the average luminance
    /// eases by `1 - eye_adapt_speed^seconds` and scales the scene against the
    /// target luminance. It is not HDR output to a monitor. HDR mode includes
    /// its own image-space bright pass. It conflicts with `bloom`: enabling
    /// one disables the other.
    ///
    /// ```toml
    /// [graphics]
    /// auto_exposure = true
    /// bloom = false
    /// ```
    #[config(default = true, ui = "toggle", conflict = ["bloom"])]
    pub auto_exposure: bool,

    /// Number of exterior cells loaded along each side of the player cell.
    ///
    /// The original engine uses a 5 by 5 window by default. It raises values
    /// below 5 to 5 and rounds even values up to the next odd count, producing
    /// a square window centred on the player cell.
    ///
    /// ```toml
    /// [graphics]
    /// grids_to_load = 5
    /// ```
    #[config(default = 5, in_ui = false, legacy_field = "uGridsToLoad")]
    pub grids_to_load: u32,

    /// Whether weather precipitation models are rendered.
    ///
    /// The retail engine gates the precipitation subsystem on its original
    /// `bPrecipitation` option. Turning it off removes precipitation roots and
    /// hides precipitation while leaving weather, sky and image-space effects
    /// unchanged.
    ///
    /// ```toml
    /// [graphics]
    /// precipitation = false
    /// ```
    #[config(default = true, ui = "toggle", legacy_field = "bPrecipitation")]
    pub precipitation: bool,
}

/// Smallest exterior window side the original engine accepts.
const MIN_GRIDS_TO_LOAD: u32 = 5;

impl Graphics {
    /// Returns the exterior cell radius around the player cell.
    ///
    /// Applies the original window adjustment: at least five cells per side,
    /// rounded up to an odd count. The radius is half the adjusted side count,
    /// so the default five-cell window has radius two.
    #[must_use]
    pub const fn cell_radius(&self) -> i32 {
        let grids = if self.grids_to_load < MIN_GRIDS_TO_LOAD {
            MIN_GRIDS_TO_LOAD
        } else {
            self.grids_to_load
        };
        let grids = if grids.is_multiple_of(2) {
            grids + 1
        } else {
            grids
        };

        (grids / 2) as i32
    }
}

/// Multisample anti-aliasing sample count; TOML uses the kebab-case names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, AgentValueEnum)]
pub enum Antialiasing {
    /// No multisampling.
    #[default]
    #[value(label = "Off")]
    Off,

    /// Two-sample MSAA.
    #[value(label = "2x")]
    Msaa2,

    /// Four-sample MSAA.
    #[value(label = "4x")]
    Msaa4,

    /// Eight-sample MSAA.
    #[value(label = "8x")]
    Msaa8,
}

impl Antialiasing {
    /// Returns the number of MSAA samples; zero is off.
    #[must_use]
    pub const fn samples(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Msaa2 => 2,
            Self::Msaa4 => 4,
            Self::Msaa8 => 8,
        }
    }
}

/// Groups of trace events the layer may record; TOML uses the kebab-case names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, AgentValueEnum)]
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
