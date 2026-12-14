//! Trace subscriber layer.

use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufWriter};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tracing::field::{Field, Visit};
use tracing::span;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context as LayerContext;
use tracing_subscriber::registry::LookupSpan;

use openfnv_settings::TraceTargets;

use super::FRAME_NAME;
use super::writer::TraceWriter;

thread_local! {
    /// Per-thread numeric id used by the trace.
    static THREAD_ID: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Keeps the trace writer alive and flushes the report on shutdown.
pub(crate) struct TraceGuard {
    /// Buffered report writer.
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,
}

/// Writes one Chrome Trace Event Format report.
pub(super) struct TraceLayer<S> {
    /// Buffered report writer.
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,

    /// Selected event groups.
    targets: TraceTargets,

    /// Report start time.
    start: Instant,

    /// Next per-thread id.
    next_tid: AtomicUsize,

    /// Subscriber marker.
    _subscriber: PhantomData<fn() -> S>,
}

impl<S> TraceLayer<S> {
    /// Creates the report file and its flush guard.
    pub(super) fn new(
        path: &std::path::Path,
        targets: TraceTargets,
    ) -> io::Result<(Self, TraceGuard)> {
        let file = File::create(path)?;
        let writer = Arc::new(Mutex::new(TraceWriter::new(BufWriter::new(file))));
        let guard = TraceGuard {
            writer: Arc::clone(&writer),
        };

        Ok((
            Self {
                writer,
                targets,
                start: Instant::now(),
                next_tid: AtomicUsize::new(0),
                _subscriber: PhantomData,
            },
            guard,
        ))
    }

    /// Returns microseconds since the report started.
    fn timestamp(&self) -> f64 {
        self.start.elapsed().as_nanos() as f64 / 1000.0
    }

    /// Returns a stable numeric id for the current thread.
    fn thread_id(&self) -> usize {
        THREAD_ID.with(|cell| {
            if let Some(tid) = cell.get() {
                return tid;
            }

            let tid = self.next_tid.fetch_add(1, Ordering::Relaxed);
            cell.set(Some(tid));
            tid
        })
    }

    /// Writes one begin, end or instant event.
    fn write(&self, phase: &str, name: &str, target: &str, fields: &str) {
        let ts = self.timestamp();
        let tid = self.thread_id();

        if let Ok(mut writer) = self.writer.lock() {
            writer.event(phase, ts, tid, name, target, fields);
        }
    }

    /// Writes one complete event with a duration.
    fn write_complete(&self, ts: f64, duration_us: f64, name: &str, target: &str, fields: &str) {
        let tid = self.thread_id();

        if let Ok(mut writer) = self.writer.lock() {
            writer.complete(ts, duration_us, tid, name, target, fields);
        }
    }

    /// Returns whether a span or event belongs in the report.
    fn records(&self, metadata: &tracing::Metadata<'_>) -> bool {
        if metadata.name() == FRAME_NAME {
            self.targets.records_frame()
        } else {
            self.targets.records_span(metadata.target())
        }
    }
}

impl<S> Layer<S> for TraceLayer<S>
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    fn on_new_span(
        &self,
        attrs: &span::Attributes<'_>,
        id: &span::Id,
        context: LayerContext<'_, S>,
    ) {
        let Some(span) = context.span(id) else {
            return;
        };
        let metadata = span.metadata();

        if !self.records(metadata) {
            return;
        }

        let mut fields = RecordedFields::default();
        attrs.record(&mut fields);
        span.extensions_mut().insert(SpanFields {
            text: fields.text,
            frame_us: fields.frame_us,
        });
    }

    fn on_enter(&self, id: &span::Id, context: LayerContext<'_, S>) {
        let span = context.span(id);
        let Some(span) = span else {
            return;
        };
        let metadata = span.metadata();

        if metadata.name() == FRAME_NAME || !self.targets.records_span(metadata.target()) {
            return;
        }

        let fields = span_fields(&span);
        self.write("B", metadata.name(), metadata.target(), &fields);
    }

    fn on_exit(&self, id: &span::Id, context: LayerContext<'_, S>) {
        let current = context.span(id);
        let Some(span) = current else {
            return;
        };
        let metadata = span.metadata();

        if !self.records(metadata) {
            return;
        }

        if metadata.name() == FRAME_NAME {
            let frame_us = span
                .extensions()
                .get::<SpanFields>()
                .and_then(|fields| fields.frame_us);

            if let Some(frame_us) = frame_us {
                let ts = self.timestamp();
                let fields = span_fields(&span);
                self.write_complete(
                    ts - frame_us as f64,
                    frame_us as f64,
                    metadata.name(),
                    metadata.target(),
                    &fields,
                );
            }

            return;
        }

        let fields = span_fields(&span);
        self.write("E", metadata.name(), metadata.target(), &fields);
    }

    fn on_event(&self, event: &Event<'_>, _context: LayerContext<'_, S>) {
        let metadata = event.metadata();

        if !self.records(metadata) {
            return;
        }

        let mut fields = RecordedFields::default();
        event.record(&mut fields);

        if metadata.name() == FRAME_NAME
            && let Some(frame_us) = fields.frame_us
        {
            let ts = self.timestamp();
            self.write_complete(
                ts - frame_us as f64,
                frame_us as f64,
                metadata.name(),
                metadata.target(),
                &fields.text,
            );
            return;
        }

        self.write("i", metadata.name(), metadata.target(), &fields.text);
    }
}

/// Returns a span's recorded fields as readable text.
fn span_fields<S>(span: &tracing_subscriber::registry::SpanRef<'_, S>) -> String
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    span.extensions()
        .get::<SpanFields>()
        .map(|fields| fields.text.clone())
        .unwrap_or_default()
}

/// Span fields recorded on creation, so enter and exit agree.
struct SpanFields {
    /// Rendered `field=value` pairs.
    text: String,

    /// Frame duration when this is a frame span or event.
    frame_us: Option<u64>,
}

/// Collects span and event fields.
#[derive(Default)]
struct RecordedFields {
    /// Rendered `field=value` pairs.
    text: String,

    /// Frame duration in microseconds.
    frame_us: Option<u64>,
}

impl RecordedFields {
    /// Appends one field to the readable text.
    fn push(&mut self, field: &Field, value: impl std::fmt::Display) {
        if !self.text.is_empty() {
            self.text.push(';');
        }

        self.text.push_str(field.name());
        self.text.push('=');
        self.text.push_str(&value.to_string());
    }
}

impl Visit for RecordedFields {
    fn record_u64(&mut self, field: &Field, value: u64) {
        if field.name() == "frame_us" {
            self.frame_us = Some(value);
        }

        self.push(field, value);
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.push(field, value);
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        self.push(field, value);
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.push(field, value);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.push(field, format_args!("{value:?}"));
    }
}

impl Drop for TraceGuard {
    fn drop(&mut self) {
        if let Ok(mut writer) = self.writer.lock() {
            writer.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing::Level;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::registry::Registry;

    #[test]
    fn layer_writes_spans_and_frame_events() {
        let (path, (layer, guard)) = report(TraceTargets::All);
        let subscriber = tracing_subscriber::registry().with(layer);

        tracing::subscriber::with_default(subscriber, || {
            let span = tracing::info_span!("test_span", value = 7);
            let _enter = span.enter();
            tracing::event!(
                name: FRAME_NAME,
                target: "openfnv::frame",
                Level::DEBUG,
                frame_us = 1234u64
            );
        });

        let text = finish(path, guard);

        assert!(text.contains("test_span"));
        crate::trace::assert_common_trace_events(&text);
        assert!(text.contains(r#""dur":1234.000"#));
    }

    #[test]
    fn frame_mode_drops_spans() {
        let (path, (layer, guard)) = report(TraceTargets::Frame);
        let subscriber = tracing_subscriber::registry().with(layer);

        tracing::subscriber::with_default(subscriber, || {
            let span = tracing::info_span!("dropped_span");
            let _enter = span.enter();
            tracing::event!(
                name: FRAME_NAME,
                target: "openfnv::frame",
                Level::DEBUG,
                frame_us = 99u64
            );
        });

        let text = finish(path, guard);

        assert!(!text.contains("dropped_span"), "{text}");
        assert!(text.contains(r#""dur":99.000"#), "{text}");
    }

    #[test]
    fn gpu_mode_keeps_render_spans_only() {
        let (path, (layer, guard)) = report(TraceTargets::Gpu);
        let subscriber = tracing_subscriber::registry().with(layer);

        tracing::subscriber::with_default(subscriber, || {
            let cpu = tracing::info_span!(target: "openfnv_host", "cpu_span");
            let _cpu = cpu.enter();
            let gpu = tracing::info_span!(target: "openfnv_render", "gpu_span");
            let _gpu = gpu.enter();
        });

        let text = finish(path, guard);

        assert!(!text.contains("cpu_span"), "{text}");
        assert!(text.contains("gpu_span"), "{text}");
    }

    /// Returns a temporary report path and a configured layer.
    fn report(targets: TraceTargets) -> (std::path::PathBuf, (TraceLayer<Registry>, TraceGuard)) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path =
            std::env::temp_dir().join(format!("openfnv-trace-{}-{stamp}.json", std::process::id()));
        let layer = TraceLayer::new(&path, targets).expect("trace layer");

        (path, layer)
    }

    /// Flushes, reads and removes a report.
    fn finish(path: std::path::PathBuf, guard: TraceGuard) -> String {
        drop(guard);

        let text = std::fs::read_to_string(&path).expect("trace report");
        let _ = std::fs::remove_file(path);

        text
    }
}
