//! File, console and optional frame tracing.
//!
//! Logging is always on: a daily file under the OpenFNV data directory and a
//! console mirror. `OPENFNV_TRACE=1` adds a Chrome Trace Event Format writer.
//! Keep log events to state transitions and batch results. Mark hot per-frame
//! detail as a trace span, so the default filter drops it before it costs
//! anything. Recording Bevy's ECS, render and PBR spans is forbidden; it costs
//! several milliseconds per frame and changes the frame rate the trace is meant
//! to measure.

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

mod layer;
mod writer;

pub(crate) use layer::TraceGuard;
use layer::TraceLayer;

/// Whether the trace layer is active.
static TRACE_ENABLED: AtomicBool = AtomicBool::new(false);

/// Trace target for the per-frame event.
const FRAME_TARGET: &str = "openfnv::frame";

/// Name of the per-frame event.
const FRAME_NAME: &str = "frame";

/// Keeps the non-blocking file log and the optional trace writer alive.
pub(crate) struct LoggingGuards {
    /// File log worker.
    _file: WorkerGuard,

    /// Trace report guard, when tracing is active.
    _trace: Option<TraceGuard>,
}

/// Returns whether the trace layer is active.
pub(crate) fn enabled() -> bool {
    TRACE_ENABLED.load(Ordering::Relaxed)
}

/// Installs the panic hook, the file and console logs, and optional tracing.
pub(crate) fn init() -> LoggingGuards {
    install_panic_hook();

    let data = data_dir();
    let log_dir = data.join("logs");
    std::fs::create_dir_all(&log_dir).expect("create log directory");

    let file = tracing_appender::rolling::daily(&log_dir, "OpenFNV.log");
    let (writer, file_guard) = tracing_appender::non_blocking(file);
    let console = tracing_subscriber::fmt::layer().with_writer(io::stderr);
    let file = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_ansi(false);

    let trace = std::env::var_os("OPENFNV_TRACE").is_some_and(|value| value != "0");
    let trace_file = trace.then(|| trace_path(&data));
    let (trace_layer, trace_guard) = match &trace_file {
        Some(path) => {
            let (layer, guard) = TraceLayer::new(path).expect("create trace report");

            (Some(layer), Some(guard))
        }
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(filter(trace))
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

    LoggingGuards {
        _file: file_guard,
        _trace: trace_guard,
    }
}

/// Adds the frame timer when a trace is active.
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

/// Returns the log and trace filter.
///
/// The default enables state transitions and batch results at info/debug for
/// OpenFNV crates. `OPENFNV_TRACE` adds trace-level spans for our crates only;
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

/// Returns the OpenFNV data directory.
///
/// `OPENFNV_DATA_DIR` overrides it. The fallbacks follow the platform data
/// directory so logs survive a reboot and stay out of the game data directory.
fn data_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("OPENFNV_DATA_DIR") {
        return PathBuf::from(path);
    }

    #[cfg(target_os = "windows")]
    if let Some(path) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(path).join("openfnv");
    }

    #[cfg(target_os = "macos")]
    if let Some(path) = std::env::var_os("HOME") {
        return PathBuf::from(path)
            .join("Library")
            .join("Application Support")
            .join("openfnv");
    }

    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(path).join("openfnv");
    }

    if let Some(path) = std::env::var_os("HOME") {
        return PathBuf::from(path)
            .join(".local")
            .join("share")
            .join("openfnv");
    }

    std::env::temp_dir().join("openfnv")
}

/// Returns the report path from `OPENFNV_TRACE_FILE` or the data directory.
fn trace_path(data_dir: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("OPENFNV_TRACE_FILE") {
        return PathBuf::from(path);
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());

    data_dir
        .join("traces")
        .join(format!("OpenFNV-{stamp}.json"))
}

/// Returns a path's file name for logs that may be shared.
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

/// Last frame timestamp for the frame event.
#[derive(Resource, Default)]
struct FrameTimer {
    /// Previous frame end.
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
