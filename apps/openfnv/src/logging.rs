use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

mod trace;

/// Guards that keep the log writer and trace writer alive.
pub struct LoggingGuards {
    _file: WorkerGuard,
    _trace: Option<trace::TraceGuard>,
}

/// Logs a panic through `tracing` before the default hook prints it.
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(target: "OpenFNV", %info, "panic");
        default(info);
    }));
}

/// Starts console and file logging, plus an optional trace report.
pub fn init(data_dir: &Path, trace: bool, quiet: bool) -> Result<LoggingGuards> {
    let log_dir = data_dir.join("logs");
    std::fs::create_dir_all(&log_dir).with_context(|| format!("create {}", log_dir.display()))?;

    let trace_file = trace.then(|| trace_path(data_dir));

    if let Some(path) = &trace_file
        && let Some(parent) = path.parent()
    {
        std::fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }

    let file = tracing_appender::rolling::daily(&log_dir, "OpenFNV.log");
    let (writer, guard) = tracing_appender::non_blocking(file);
    let console = tracing_subscriber::fmt::layer().with_writer(std::io::stderr);
    let file = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_ansi(false);
    let (trace_layer, trace_guard) = match &trace_file {
        Some(path) => {
            let (layer, guard) = trace::TraceLayer::new(path)?;

            (Some(layer), Some(guard))
        }
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(filter(trace, quiet))
        .with(console)
        .with(file)
        .with(trace_layer)
        .try_init()
        .ok();

    if let Some(path) = &trace_file {
        tracing::info!(path = %path.display(), "writing trace report");
    }

    Ok(LoggingGuards {
        _file: guard,
        _trace: trace_guard,
    })
}

/// Returns the log and trace filter.
fn filter(trace: bool, quiet: bool) -> EnvFilter {
    if let Ok(filter) = EnvFilter::try_from_default_env() {
        return filter;
    }

    if quiet {
        return EnvFilter::new("error");
    }

    if trace {
        // Bevy emits an info span per system, per executor condition and per
        // render pass. Recording them all costs several milliseconds per frame
        // and changes the frame rate the trace is meant to measure. Keep
        // OpenFNV's own spans and the top-level app spans instead. Set
        // `RUST_LOG` to a wider filter when a full Bevy trace is needed.
        return EnvFilter::new(
            "warn,\
             openfnv=trace,\
             openfnv_engine=trace,\
             openfnv_game=trace,\
             openfnv_formats=trace,\
             bevy_app=info,\
             calloop::loop_logic=error",
        );
    }

    EnvFilter::new(format!("info,{CALLOOP_NOISE}"))
}

/// calloop reports harmless Wayland events for a source that winit removed.
///
/// This is an upstream calloop/winit message, not an OpenFNV state problem.
/// See <https://github.com/bevyengine/bevy/issues/14904>.
const CALLOOP_NOISE: &str = "calloop::loop_logic=error";

/// Builds the trace report path under the OpenFNV data directory.
fn trace_path(data_dir: &Path) -> PathBuf {
    data_dir
        .join("traces")
        .join(format!("OpenFNV-{}.json", unix_millis()))
}

/// Returns milliseconds since the Unix epoch.
fn unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_reports_live_under_the_data_directory() {
        let path = trace_path(Path::new("/data/OpenFNV"));

        assert_eq!(path.parent(), Some(Path::new("/data/OpenFNV/traces")));
        assert!(
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("OpenFNV-") && name.ends_with(".json"))
        );
    }
}
