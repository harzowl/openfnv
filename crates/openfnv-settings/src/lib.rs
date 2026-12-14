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

pub use openfnv_config::ConfigError;
use openfnv_config::{OpenFnvConfig, OpenFnvValueEnum};

/// Every engine setting for the game executable.
///
/// ```no_run
/// println!("{}", openfnv_settings::Settings::markdown());
/// ```
#[derive(Debug, OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "openfnv.toml", title = "OpenFNV")]
pub struct Settings {
    /// Filesystem paths used by OpenFNV.
    #[config(section)]
    pub paths: Paths,

    /// Diagnostic output and tracing.
    #[config(section)]
    pub diagnostics: Diagnostics,
}

/// Filesystem paths used by OpenFNV.
#[derive(Debug, OpenFnvConfig)]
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
        default = openfnv_config::default_data_dir(),
        default_text = "platform data directory"
    )]
    pub data_dir: PathBuf,
}

/// Diagnostic output and tracing.
#[derive(Debug, OpenFnvConfig)]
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
        default,
        default_text = "off"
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

/// Groups of trace events the layer may record; TOML uses the kebab-case names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, OpenFnvValueEnum)]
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
mod tests {
    use openfnv_config::clap::ColorChoice;

    use super::*;

    #[test]
    fn help_snapshot_is_plain_and_stable() {
        let help = Settings::command()
            .color(ColorChoice::Never)
            .render_long_help()
            .to_string();

        assert_eq!(help, include_str!("../tests/help.snapshot"));
    }

    #[test]
    fn cli_typo_suggests_the_dedicated_option() {
        let error = Settings::command()
            .try_get_matches_from(["openfnv", "--gam-data-dir", "/x"])
            .expect_err("unknown option");

        assert!(error.to_string().contains("--game-data-dir"), "{error}");
    }

    #[test]
    fn generated_reference_uses_sections_not_tables() {
        let markdown = Settings::markdown();

        assert!(markdown.contains("### `--game-data-dir <GAME_DATA_DIR>`"));
        assert!(markdown.contains("- TOML: `paths.game_data_dir`"));
        assert!(markdown.contains("Possible values:"));
        assert!(!markdown.contains('|'), "{markdown}");
    }

    #[test]
    fn target_filters_separate_cpu_gpu_and_frame() {
        assert!(TraceTargets::Cpu.records_span("openfnv_host"));
        assert!(!TraceTargets::Cpu.records_span("openfnv_render"));
        assert!(TraceTargets::Gpu.records_span("openfnv_render"));
        assert!(!TraceTargets::Gpu.records_span("openfnv_host"));
        assert!(!TraceTargets::Frame.records_span("openfnv_host"));
        assert!(TraceTargets::Frame.records_frame());
        assert!(!TraceTargets::Off.records_frame());
    }
}
