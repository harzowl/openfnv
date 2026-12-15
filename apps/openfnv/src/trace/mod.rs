//! File, console and optional frame tracing.
//!
//! Logging is always on: a daily file under the OpenFNV data directory and a
//! console mirror. `--trace` adds a Chrome Trace Event Format writer.
//! Keep log events to state transitions and batch results. Mark hot per-frame
//! detail as a trace span, so the default filter drops it before it costs
//! anything. Recording Bevy's ECS, render and PBR spans is forbidden; it costs
//! several milliseconds per frame and changes the frame rate the trace is meant
//! to measure.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use openfnv_settings::Settings;

mod layer;
mod writer;

pub(crate) use layer::TraceGuard;
use layer::TraceLayer;

/// Set once `init` opens a report; gates adding the frame timer.
static TRACE_ENABLED: AtomicBool = AtomicBool::new(false);

/// Target of the synthetic frame event, kept distinct from OpenFNV span targets.
const FRAME_TARGET: &str = "openfnv::frame";

/// Event name the layer treats as a complete frame instead of a begin/end span.
const FRAME_NAME: &str = "frame";

/// A log or trace output could not be created.
#[derive(Debug)]
pub(crate) enum TraceError {
    /// The log folder in the data directory could not be created.
    LogDirectory {
        /// Underlying filesystem error.
        source: io::Error,
    },

    /// The trace report folder could not be created.
    TraceDirectory {
        /// Underlying filesystem error.
        source: io::Error,
    },

    /// The trace report file could not be created.
    TraceReport {
        /// Underlying filesystem error.
        source: io::Error,
    },
}

impl fmt::Display for TraceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LogDirectory { source } => {
                write!(formatter, "cannot create log directory: {source}")
            }
            Self::TraceDirectory { source } => {
                write!(formatter, "cannot create trace directory: {source}")
            }
            Self::TraceReport { source } => {
                write!(formatter, "cannot create trace report: {source}")
            }
        }
    }
}

impl std::error::Error for TraceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::LogDirectory { source }
            | Self::TraceDirectory { source }
            | Self::TraceReport { source } => Some(source),
        }
    }
}

/// Keeps the non-blocking file log and the optional trace writer alive.
pub(crate) struct LoggingGuards {
    /// Held for its drop; dropping flushes the non-blocking file writer.
    _file: WorkerGuard,

    /// Closes the trace report on drop; `None` when tracing is off.
    _trace: Option<TraceGuard>,
}

/// True once `init` opened a report, so the host only installs the timer
/// when it has a destination.
pub(crate) fn enabled() -> bool {
    TRACE_ENABLED.load(Ordering::Relaxed)
}

/// Installs the panic hook, the file and console logs, and optional tracing.
pub(crate) fn init(settings: &Settings) -> Result<LoggingGuards, TraceError> {
    install_panic_hook();

    let data = &settings.paths.data_dir;
    let log_dir = data.join("logs");
    std::fs::create_dir_all(&log_dir).map_err(|source| TraceError::LogDirectory { source })?;

    let file = tracing_appender::rolling::daily(&log_dir, "OpenFNV.log");
    let (writer, file_guard) = tracing_appender::non_blocking(file);
    let console = tracing_subscriber::fmt::layer().with_writer(io::stderr);
    let file = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_ansi(false);

    let trace = settings.diagnostics.trace;
    let trace_file = trace.enabled().then(|| trace_path(data, settings));
    let (trace_layer, trace_guard) = match &trace_file {
        Some(path) => {
            ensure_trace_parent(path)?;

            let (layer, guard) = TraceLayer::new(path, trace)
                .map_err(|source| TraceError::TraceReport { source })?;

            (Some(layer), Some(guard))
        }
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(filter(trace.enabled()))
        .with(console)
        .with(file)
        .with(trace_layer)
        .try_init()
        .ok();

    if let Some(path) = &trace_file {
        TRACE_ENABLED.store(true, Ordering::Relaxed);
        tracing::info!(
            file = %file_name(path),
            "writing a trace report"
        );
    }

    tracing::info!(log = "OpenFNV.log", "logging started");

    Ok(LoggingGuards {
        _file: file_guard,
        _trace: trace_guard,
    })
}

/// Creates the parent folder of a trace report when it is missing.
fn ensure_trace_parent(path: &Path) -> Result<(), TraceError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| TraceError::TraceDirectory { source })?;
    }

    Ok(())
}

/// Registers the `Last` system that reports one frame duration, but only when
/// tracing is on.
pub(crate) fn add_frame_timer(app: &mut App) {
    if !enabled() {
        return;
    }

    app.init_resource::<FrameTimer>()
        .add_systems(Last, record_frame);
}

/// Logs a panic through `tracing` before the default hook prints it.
fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(target: "openfnv", %info, "panic");
        default(info);
    }));
}

/// Builds the `EnvFilter`; a `RUST_LOG` value overrides both defaults.
///
/// The default enables state transitions and batch results at info/debug for
/// OpenFNV crates. `--trace` adds trace-level spans for our crates only;
/// Bevy's ECS, render and PBR spans stay dropped unless `RUST_LOG` asks for
/// them explicitly.
fn filter(trace: bool) -> EnvFilter {
    if let Ok(filter) = EnvFilter::try_from_default_env() {
        return filter;
    }

    if trace {
        return EnvFilter::new(
            "warn,\
             openfnv=trace,\
             openfnv_app=trace,\
             openfnv_game=trace,\
             openfnv_host=trace,\
             openfnv_render=trace,\
             openfnv_loader=trace,\
             openfnv_physics=trace,\
             calloop::loop_logic=error",
        );
    }

    EnvFilter::new(
        "info,\
         openfnv_game=debug,\
         openfnv_host=debug,\
         openfnv_render=debug,\
         openfnv_loader=debug,\
         calloop::loop_logic=error",
    )
}

/// Returns the report path from `--trace-out` or the data directory.
fn trace_path(data_dir: &Path, settings: &Settings) -> PathBuf {
    if let Some(path) = &settings.diagnostics.trace_out {
        return path.clone();
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());

    data_dir
        .join("traces")
        .join(format!("OpenFNV-{stamp}.json"))
}

/// Reduces a path to its last component so shared logs never print host
/// directories.
fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || "trace".to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Asserts the event phases shared by the writer and layer tests.
#[cfg(test)]
pub(crate) fn assert_common_trace_events(text: &str) {
    assert!(text.contains(r#""ph":"B""#));
    assert!(text.contains(r#""ph":"E""#));
    assert!(text.contains(r#""ph":"X""#));
}

/// Remembers the previous frame's end so the next event can report a duration.
#[derive(Resource, Default)]
struct FrameTimer {
    /// `None` on the first frame, which therefore emits no event.
    last: Option<Instant>,
}

/// Emits one frame event with the elapsed time since the previous frame.
fn record_frame(mut timer: ResMut<FrameTimer>) {
    let now = Instant::now();

    if let Some(last) = timer.last.replace(now) {
        let us = now
            .duration_since(last)
            .as_micros()
            .min(u128::from(u64::MAX)) as u64;

        tracing::event!(
            name: FRAME_NAME,
            target: FRAME_TARGET,
            Level::DEBUG,
            frame_us = us
        );
    }
}
