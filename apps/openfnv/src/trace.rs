//! Thin OpenFNV adapter over the shared `repo_tools::trace` runtime.
//!
//! Daily logs and optional Chrome Trace Event Format reports are owned by
//! `repo_tools::trace`; this module only maps generated settings onto its
//! options and exposes the host frame timer hook.

use bevy::prelude::*;
use openfnv_settings::{Settings, TraceTargets};
use repo_tools::trace::{
    FrameTimer as SharedFrameTimer, TraceGuards, TraceOptions, TraceSelection, TraceTargetGroup,
};

/// Program name used for daily log files and default trace report names.
const PROGRAM_NAME: &str = "openfnv";

/// Default filter: state transitions and batch boundaries for OpenFNV crates.
const DEFAULT_FILTER: &str = "info,\
     openfnv_game=debug,\
     openfnv_host=debug,\
     openfnv_render=debug,\
     openfnv_loader=debug,\
     calloop::loop_logic=error";

/// Trace filter: OpenFNV trace spans without Bevy ECS, render or PBR noise.
const TRACE_FILTER: &str = "warn,\
     openfnv=trace,\
     openfnv_app=trace,\
     openfnv_game=trace,\
     openfnv_host=trace,\
     openfnv_render=trace,\
     openfnv_loader=trace,\
     openfnv_physics=trace,\
     calloop::loop_logic=error";

/// CPU trace target prefixes; render targets stay in the `gpu` group.
const CPU_TARGETS: &[&str] = &[
    "openfnv::",
    "openfnv_app",
    "openfnv_assets",
    "openfnv_audio",
    "openfnv_core",
    "openfnv_data",
    "openfnv_event",
    "openfnv_formats",
    "openfnv_game",
    "openfnv_host",
    "openfnv_loader",
    "openfnv_models",
    "openfnv_obscript",
    "openfnv_physics",
    "openfnv_save",
    "openfnv_settings",
    "openfnv_test_support",
    "openfnv_ui",
    "openfnv_world",
];

/// Render trace target prefixes selected by the `gpu` group.
const GPU_TARGETS: &[&str] = &["openfnv_render"];

/// Maps OpenFNV settings onto shared trace options.
pub(crate) trait SettingsTraceExt {
    /// Builds shared trace options from this settings snapshot.
    fn trace_options(&self) -> TraceOptions;
}

impl SettingsTraceExt for Settings {
    fn trace_options(&self) -> TraceOptions {
        let log_dir = self.paths.data_dir.join("logs");

        let cpu_targets: Vec<String> = CPU_TARGETS
            .iter()
            .map(|target| (*target).to_owned())
            .collect();
        let gpu_targets: Vec<String> = GPU_TARGETS
            .iter()
            .map(|target| (*target).to_owned())
            .collect();
        let cpu_group = TraceTargetGroup::builder()
            .name("cpu")
            .targets(cpu_targets)
            .build();
        let gpu_group = TraceTargetGroup::builder()
            .name("gpu")
            .targets(gpu_targets)
            .build();
        let trace = selection(self.diagnostics.trace);

        TraceOptions::builder()
            .program_name(PROGRAM_NAME)
            .log_dir(log_dir)
            .console(true)
            .default_filter(DEFAULT_FILTER)
            .trace_filter(TRACE_FILTER)
            .target_groups(vec![cpu_group, gpu_group])
            .selection(trace)
            .maybe_trace_output(self.diagnostics.trace_out.clone())
            .build()
    }
}

/// Maps one generated trace target setting onto shared trace selection.
fn selection(trace: TraceTargets) -> TraceSelection {
    match trace {
        TraceTargets::Off => TraceSelection::default(),
        TraceTargets::All => TraceSelection {
            enabled: true,
            record_all: true,
            record_frame: true,
            groups: Vec::new(),
        },
        TraceTargets::Cpu => TraceSelection {
            enabled: true,
            record_all: false,
            record_frame: true,
            groups: vec!["cpu".to_owned()],
        },
        TraceTargets::Gpu => TraceSelection {
            enabled: true,
            record_all: false,
            record_frame: true,
            groups: vec!["gpu".to_owned()],
        },
        TraceTargets::Frame => TraceSelection {
            enabled: true,
            record_all: false,
            record_frame: true,
            groups: Vec::new(),
        },
    }
}

/// Installs the shared frame timer as a Bevy resource when tracing is enabled.
pub(crate) fn add_frame_timer(app: &mut App, guards: Option<&TraceGuards>) {
    let Some(guards) = guards else {
        return;
    };

    if guards.trace_path().is_none() {
        return;
    }

    app.insert_resource(FrameTimer {
        inner: guards.frame_timer(),
    })
    .add_systems(Last, record_frame);
}

/// Remembers the previous frame's end so the shared timer emits one duration.
#[derive(Resource)]
struct FrameTimer {
    /// Shared repo-kit frame timer.
    inner: SharedFrameTimer,
}

/// Records one frame boundary through the shared frame timer.
fn record_frame(mut timer: ResMut<FrameTimer>) {
    let _ = timer.inner.record();
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn selection_maps_generated_trace_targets() {
        assert_eq!(selection(TraceTargets::Off), TraceSelection::default());

        let all = selection(TraceTargets::All);
        assert!(all.enabled && all.record_all && all.record_frame);
        assert!(all.groups.is_empty());

        let cpu = selection(TraceTargets::Cpu);
        assert!(cpu.enabled && !cpu.record_all && cpu.record_frame);
        assert_eq!(cpu.groups, ["cpu"]);

        let gpu = selection(TraceTargets::Gpu);
        assert!(gpu.enabled && !gpu.record_all && gpu.record_frame);
        assert_eq!(gpu.groups, ["gpu"]);

        let frame = selection(TraceTargets::Frame);
        assert!(frame.enabled && !frame.record_all && frame.record_frame);
        assert!(frame.groups.is_empty());
    }

    #[test]
    fn options_use_shared_program_log_dir_filters_and_groups() {
        let mut settings = Settings::default();
        settings.paths.data_dir = PathBuf::from("app-data");
        settings.diagnostics.trace = TraceTargets::Cpu;

        let options = settings.trace_options();

        assert_eq!(options.logging.program_name, "openfnv");
        assert_eq!(
            options.logging.log_dir,
            PathBuf::from("app-data").join("logs")
        );
        assert!(options.logging.console);
        assert_eq!(options.logging.default_filter, DEFAULT_FILTER);
        assert_eq!(options.logging.trace_filter, TRACE_FILTER);
        assert_eq!(options.effective_filter(), TRACE_FILTER);
        assert!(options.trace_output.is_none());
        assert_eq!(options.selection.groups, ["cpu"]);
        assert!(options.selection.record_frame);
        assert!(options.target_groups.iter().any(|group| {
            group.name == "cpu"
                && group.targets.iter().any(|target| target == "openfnv_host")
                && group
                    .targets
                    .iter()
                    .all(|target| target != "openfnv_render")
        }));
        assert!(options.target_groups.iter().any(|group| {
            group.name == "gpu"
                && group
                    .targets
                    .iter()
                    .any(|target| target == "openfnv_render")
        }));
    }

    #[test]
    fn trace_output_override_reaches_shared_options() {
        let mut settings = Settings::default();
        settings.diagnostics.trace = TraceTargets::Frame;
        settings.diagnostics.trace_out = Some(PathBuf::from("custom/trace.json"));

        let options = settings.trace_options();

        assert_eq!(
            options.trace_output,
            Some(PathBuf::from("custom/trace.json"))
        );
        assert!(options.selection.enabled);
        assert!(options.selection.groups.is_empty());
    }

    #[test]
    fn off_selection_uses_default_filter() {
        let mut settings = Settings::default();
        settings.diagnostics.trace = TraceTargets::Off;

        let options = settings.trace_options();

        assert_eq!(options.effective_filter(), DEFAULT_FILTER);
        assert_eq!(options.selection, TraceSelection::default());
    }
}
