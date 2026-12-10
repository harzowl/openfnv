use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_chrome::EventOrSpan;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::FormattedFields;
use tracing_subscriber::fmt::format::DefaultFields;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;

/// Guards that keep the log writer and trace writer alive.
pub struct LoggingGuards {
    _file: WorkerGuard,
    _trace: Option<tracing_chrome::FlushGuard>,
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
    let (trace_layer, trace_guard) = trace_file.as_ref().map_or((None, None), |path| {
        let (layer, guard) = tracing_chrome::ChromeLayerBuilder::new()
            .file(path)
            .include_locations(false)
            .name_fn(Box::new(trace_span_name))
            .build();

        (Some(layer), Some(guard))
    });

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

/// Names one trace span from its metadata and formatted fields.
fn trace_span_name<S>(event_or_span: &EventOrSpan<'_, '_, S>) -> String
where
    S: tracing::Subscriber + for<'span> LookupSpan<'span> + Send + Sync,
{
    match event_or_span {
        EventOrSpan::Event(event) => trace_name(event.metadata().name()),
        EventOrSpan::Span(span) => {
            if let Some(fields) = span.extensions().get::<FormattedFields<DefaultFields>>() {
                trace_name(&format!(
                    "{}: {}",
                    span.metadata().name(),
                    fields.fields.as_str()
                ))
            } else {
                trace_name(span.metadata().name())
            }
        }
    }
}

/// Returns the filter, enabling Bevy and game spans when tracing.
fn filter(trace: bool, quiet: bool) -> EnvFilter {
    if let Ok(filter) = EnvFilter::try_from_default_env() {
        return filter;
    }

    if quiet {
        return EnvFilter::new("error");
    }

    if trace {
        return EnvFilter::new(
            "warn,\
             openfnv=trace,\
             openfnv_engine=trace,\
             openfnv_game=trace,\
             bevy_app=trace,\
             bevy_asset=trace,\
             bevy_ecs=trace,\
             bevy_pbr=trace,\
             bevy_render=trace,\
             bevy_winit=trace,\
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

/// Longest span name kept in the trace report.
const MAX_TRACE_NAME: usize = 160;

/// Removes terminal styling and bounds one trace span name.
fn trace_name(name: &str) -> String {
    let clean = strip_ansi(name);

    if clean.chars().count() <= MAX_TRACE_NAME {
        return clean;
    }

    let mut shortened: String = clean.chars().take(MAX_TRACE_NAME - 3).collect();
    shortened.push_str("...");

    shortened
}

/// Removes ANSI control sequences from a formatted tracing field set.
fn strip_ansi(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut escaped = false;
    let mut control = false;

    for character in value.chars() {
        if control {
            if character.is_ascii_alphabetic() {
                control = false;
            }

            continue;
        }

        if escaped {
            escaped = false;
            control = character == '[';
            continue;
        }

        if character == '\x1b' {
            escaped = true;
            continue;
        }

        output.push(character);
    }

    output
}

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

    #[test]
    fn trace_names_strip_terminal_styling() {
        let name = trace_name("system: \x1b[3mname\x1b[0m=\x1b[2m\"load\"\x1b[0m");

        assert_eq!(name, "system: name=\"load\"");
    }

    #[test]
    fn trace_names_are_bounded() {
        let name = trace_name(&"a".repeat(MAX_TRACE_NAME + 20));

        assert_eq!(name.chars().count(), MAX_TRACE_NAME);
        assert!(name.ends_with("..."));
    }
}
