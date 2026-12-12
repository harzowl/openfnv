//! Synchronous Trace Event Format writer.
//!
//! The trace keeps only a few spans, so it writes them directly to a buffered
//! file. A background writer would add a thread that can preempt the frame
//! thread without buying enough batching to matter. The filter, not the
//! writer, is what keeps the trace off the frame path.

use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::marker::PhantomData;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result};
use tracing::span;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context as LayerContext;
use tracing_subscriber::registry::LookupSpan;

thread_local! {
    static THREAD_ID: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Writes one Chrome Trace Event Format report.
pub(super) struct TraceLayer<S> {
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,
    start: Instant,
    next_tid: AtomicUsize,
    _subscriber: PhantomData<fn() -> S>,
}

/// Closes the trace report when logging shuts down.
pub(super) struct TraceGuard {
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,
}

impl<S> TraceLayer<S> {
    /// Creates the trace file and its flush guard.
    pub(super) fn new(path: &Path) -> Result<(Self, TraceGuard)> {
        let file = File::create(path).with_context(|| format!("create {}", path.display()))?;
        let writer = Arc::new(Mutex::new(TraceWriter::new(BufWriter::new(file))));
        let guard = TraceGuard {
            writer: Arc::clone(&writer),
        };

        Ok((
            Self {
                writer,
                start: Instant::now(),
                next_tid: AtomicUsize::new(0),
                _subscriber: PhantomData,
            },
            guard,
        ))
    }

    fn timestamp(&self) -> f64 {
        self.start.elapsed().as_nanos() as f64 / 1000.0
    }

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

    fn write(&self, phase: &str, name: &str, target: &str) {
        let ts = self.timestamp();
        let tid = self.thread_id();

        if let Ok(mut writer) = self.writer.lock() {
            writer.event(phase, ts, tid, name, target);
        }
    }
}

impl<S> Layer<S> for TraceLayer<S>
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    fn on_enter(&self, id: &span::Id, context: LayerContext<'_, S>) {
        write_span(self, "B", id, context);
    }

    fn on_exit(&self, id: &span::Id, context: LayerContext<'_, S>) {
        write_span(self, "E", id, context);
    }

    fn on_event(&self, event: &Event<'_>, _context: LayerContext<'_, S>) {
        let metadata = event.metadata();

        self.write("i", metadata.name(), metadata.target());
    }
}

/// Writes one span begin or end event.
fn write_span<S>(layer: &TraceLayer<S>, phase: &str, id: &span::Id, context: LayerContext<'_, S>)
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    let Some(span) = context.span(id) else {
        return;
    };
    let metadata = span.metadata();

    layer.write(phase, metadata.name(), metadata.target());
}

impl Drop for TraceGuard {
    fn drop(&mut self) {
        if let Ok(mut writer) = self.writer.lock() {
            writer.finish();
        }
    }
}

/// Serialises the report as a JSON array of trace events.
struct TraceWriter<W> {
    writer: W,
    first: bool,
    finished: bool,
}

impl<W: Write> TraceWriter<W> {
    fn new(mut writer: W) -> Self {
        let _ = writer.write_all(b"[\n");
        Self {
            writer,
            first: true,
            finished: false,
        }
    }

    fn event(&mut self, phase: &str, ts: f64, tid: usize, name: &str, target: &str) {
        if self.finished {
            return;
        }

        if self.write_event(phase, ts, tid, name, target).is_err() {
            self.finished = true;
        }
    }

    fn write_event(
        &mut self,
        phase: &str,
        ts: f64,
        tid: usize,
        name: &str,
        target: &str,
    ) -> io::Result<()> {
        if !self.first {
            self.writer.write_all(b",\n")?;
        }

        self.first = false;

        write!(
            self.writer,
            "{{\"ph\":\"{phase}\",\"pid\":1,\"ts\":{ts:.3},\"tid\":{tid},\"name\":"
        )?;
        write_json_string(&mut self.writer, name)?;
        self.writer.write_all(b",\"cat\":")?;
        write_json_string(&mut self.writer, target)?;
        self.writer.write_all(b"}")
    }

    fn finish(&mut self) {
        if self.finished {
            return;
        }

        self.finished = true;

        let _ = self.writer.write_all(b"\n]\n");
        let _ = self.writer.flush();
    }
}

/// Writes one JSON string, escaping the characters the report can contain.
fn write_json_string(writer: &mut impl Write, value: &str) -> io::Result<()> {
    writer.write_all(b"\"")?;

    for byte in value.bytes() {
        match byte {
            b'"' => writer.write_all(b"\\\"")?,
            b'\\' => writer.write_all(b"\\\\")?,
            b'\n' => writer.write_all(b"\\n")?,
            b'\r' => writer.write_all(b"\\r")?,
            b'\t' => writer.write_all(b"\\t")?,
            0x00..=0x1f => write!(writer, "\\u{byte:04x}")?,
            _ => writer.write_all(&[byte])?,
        }
    }

    writer.write_all(b"\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writer_emits_a_valid_trace_array() {
        let mut bytes = Vec::new();

        {
            let mut writer = TraceWriter::new(&mut bytes);
            writer.event("B", 1.0, 0, "main app", "bevy_app::sub_app");
            writer.event("E", 2.0, 0, "main app", "bevy_app::sub_app");
            writer.finish();
        }

        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.starts_with('['));
        assert!(text.trim_end().ends_with(']'));
        assert!(text.contains(r#""ph":"B""#));
        assert!(text.contains(r#""name":"main app""#));
    }

    #[test]
    fn writer_escapes_json_strings() {
        let mut bytes = Vec::new();

        {
            let mut writer = TraceWriter::new(&mut bytes);
            writer.event("i", 1.0, 0, "quote\"slash\\", "target");
            writer.finish();
        }

        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.contains(r#""name":"quote\"slash\\""#));
    }
}
