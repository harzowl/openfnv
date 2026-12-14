//! Application settings.
//!
//! The derive turns these structs into clap arguments, `OPENFNV_*` environment
//! variables, TOML sections and `--set` paths. Arguments win over `--set`, then
//! environment variables, then the config file, then defaults.

use std::path::PathBuf;

use openfnv_config::{OpenFnvConfig, OpenFnvValueEnum};

/// Every setting for the game executable.
#[derive(Debug, OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "openfnv.toml")]
pub(crate) struct Settings {
    /// Filesystem paths used by OpenFNV.
    #[config(section)]
    pub(crate) paths: Paths,

    /// Diagnostic output and tracing settings.
    #[config(section)]
    pub(crate) diagnostics: Diagnostics,
}

/// Filesystem paths used by OpenFNV.
#[derive(Debug, OpenFnvConfig)]
pub(crate) struct Paths {
    /// Directory containing FalloutNV.esm and the game archives.
    ///
    /// Required; there is no platform default for game data.
    #[config(required)]
    pub(crate) game_data_dir: PathBuf,

    /// Directory for logs, saves and trace reports.
    ///
    /// Defaults to the platform data directory.
    #[config(bootstrap)]
    pub(crate) data_dir: PathBuf,
}

/// Diagnostic output and tracing settings.
#[derive(Debug, OpenFnvConfig)]
pub(crate) struct Diagnostics {
    /// Which trace event groups to record.
    ///
    /// `off` disables tracing, `all` records every OpenFNV span and frame, and
    /// `cpu`, `gpu` and `frame` select one group. A bare `--trace` means all.
    #[config(value_enum, implicit = TraceTargets::All, default)]
    pub(crate) trace: TraceTargets,

    /// Trace report path.
    ///
    /// Defaults to a timestamped file under the data directory's `traces/`.
    pub(crate) trace_out: Option<PathBuf>,
}

/// Trace event groups.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, OpenFnvValueEnum)]
pub(crate) enum TraceTargets {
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
    /// Returns whether any tracing is active.
    pub(crate) fn enabled(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Returns whether a span or event with `target` is selected.
    pub(crate) fn records_span(self, target: &str) -> bool {
        match self {
            Self::Off => false,
            Self::All => true,
            Self::Cpu => !target.starts_with("openfnv_render"),
            Self::Gpu => target.starts_with("openfnv_render"),
            Self::Frame => false,
        }
    }

    /// Returns whether frame events are selected.
    pub(crate) fn records_frame(self) -> bool {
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
