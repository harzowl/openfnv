//! `tracing_subscriber` layer that turns selected spans and events into trace
//! events.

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
    /// Assigned on first use so every event from one thread shares the same `tid`
    /// for the whole report.
    static THREAD_ID: Cell<Option<usize>> = const { Cell::new(None) };
}

/// Keeps the trace writer alive and flushes the report on shutdown.
pub(crate) struct TraceGuard {
    /// Flushed and closed when the guard drops.
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,
}

/// Writes one Chrome Trace Event Format report.
pub(super) struct TraceLayer<S> {
    /// Shared with `TraceGuard`, which closes the report after the layer stops.
    writer: Arc<Mutex<TraceWriter<BufWriter<File>>>>,

    /// Decides which spans and frame events reach the report.
    targets: TraceTargets,

    /// Base for every timestamp, so `ts` is microseconds since construction.
    start: Instant,

    /// Counter behind `thread_id`; ids are never reused within one report.
    next_tid: AtomicUsize,

    /// Binds the layer to `S` without storing a subscriber.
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

    /// Frame events follow the frame flag; every other item follows its target.
    fn records(&self, metadata: &tracing::Metadata<'_>) -> bool {
        if metadata.name() == FRAME_NAME {
            self.targets.records_frame()
        } else {
            self.targets.records_span(metadata.target())
        }
    }
}

/// Returns a span whose metadata should be recorded in this layer.
fn recorded_span<'a, S>(
    layer: &TraceLayer<S>,
    id: &span::Id,
    context: &'a LayerContext<'_, S>,
) -> Option<tracing_subscriber::registry::SpanRef<'a, S>>
where
    S: Subscriber + for<'span> LookupSpan<'span>,
{
    let span = context.span(id)?;

    layer.records(span.metadata()).then_some(span)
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
        let Some(span) = recorded_span(self, id, &context) else {
            return;
        };
        let mut fields = RecordedFields::default();
        attrs.record(&mut fields);
        span.extensions_mut().insert(SpanFields {
            text: fields.text,
            frame_us: fields.frame_us,
        });
    }

    fn on_record(&self, id: &span::Id, values: &span::Record<'_>, context: LayerContext<'_, S>) {
        let Some(span) = recorded_span(self, id, &context) else {
            return;
        };
        let mut additions = RecordedFields::default();
        values.record(&mut additions);

        let mut extensions = span.extensions_mut();

        if let Some(fields) = extensions.get_mut::<SpanFields>() {
            fields.text = merge_fields(&fields.text, &additions.text);

            if additions.frame_us.is_some() {
                fields.frame_us = additions.frame_us;
            }
        }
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

/// Replaces recorded fields by name while keeping the original order.
fn merge_fields(existing: &str, additions: &str) -> String {
    if additions.is_empty() {
        return existing.to_string();
    }

    let pair = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    let mut fields: Vec<(String, String)> = existing
        .split(';')
        .filter_map(|entry| entry.split_once('='))
        .map(|(name, value)| pair(name, value))
        .collect();

    for entry in additions.split(';') {
        let Some((name, value)) = entry.split_once('=') else {
            continue;
        };

        if let Some(existing) = fields.iter_mut().find(|(key, _)| key == name) {
            existing.1 = value.to_owned();
        } else {
            fields.push(pair(name, value));
        }
    }

    fields
        .into_iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(";")
}

/// Reads back the `field=value` text stored when the span was created.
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
    /// `field=value` pairs joined by `;`.
    text: String,

    /// Set when the span carries a `frame_us` field; duration in microseconds.
    frame_us: Option<u64>,
}

/// Collects one span or event's fields as readable text plus the frame duration.
#[derive(Default)]
struct RecordedFields {
    /// `field=value` pairs joined by `;`.
    text: String,

    /// Set when the field is named `frame_us`; duration in microseconds.
    frame_us: Option<u64>,
}

impl RecordedFields {
    /// Appends `name=value`, inserting the `;` separator after the first pair.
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
mod tests;
