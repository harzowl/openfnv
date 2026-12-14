//! Incremental Chrome Trace Event Format writer: events stream into one JSON
//! array.

use std::io::{self, Write};

/// Serialises the report as a JSON array of trace events.
pub(crate) struct TraceWriter<W> {
    /// Destination; the opening `[` is written by `new`.
    writer: W,

    /// Suppresses the comma before the first event.
    first: bool,

    /// Once set, later writes and `finish` are ignored.
    finished: bool,
}

/// One event header before the shared name, category and fields.
struct EventHeader<'a> {
    /// Phase letter: `B`, `E`, `X` or `i`.
    phase: &'a str,

    /// Start timestamp in microseconds.
    ts: f64,

    /// Thread that produced the event, as assigned by the layer.
    tid: usize,

    /// Optional complete-event duration in microseconds.
    duration_us: Option<f64>,

    /// Name shown in the trace viewer.
    name: &'a str,

    /// `cat` field, usually the tracing target.
    target: &'a str,

    /// `field=value` text placed under `args.fields`.
    fields: &'a str,
}

impl<W: Write> TraceWriter<W> {
    /// Writes the opening bracket; call `finish` to close the array.
    pub(crate) fn new(mut writer: W) -> Self {
        let _ = writer.write_all(b"[\n");
        Self {
            writer,
            first: true,
            finished: false,
        }
    }

    /// Writes one begin, end or instant event.
    pub(crate) fn event(
        &mut self,
        phase: &str,
        ts: f64,
        tid: usize,
        name: &str,
        target: &str,
        fields: &str,
    ) {
        if self.finished {
            return;
        }

        let event = EventHeader {
            phase,
            ts,
            tid,
            duration_us: None,
            name,
            target,
            fields,
        };

        if self.write_event(event).is_err() {
            self.finished = true;
        }
    }

    /// Writes one complete event with a duration.
    pub(crate) fn complete(
        &mut self,
        ts: f64,
        duration_us: f64,
        tid: usize,
        name: &str,
        target: &str,
        fields: &str,
    ) {
        if self.finished {
            return;
        }

        let event = EventHeader {
            phase: "X",
            ts,
            tid,
            duration_us: Some(duration_us),
            name,
            target,
            fields,
        };

        if self.write_event(event).is_err() {
            self.finished = true;
        }
    }

    /// Writes the `X` form when a duration is present, the phase letter otherwise.
    fn write_event(&mut self, event: EventHeader<'_>) -> io::Result<()> {
        self.separator()?;

        if let Some(duration_us) = event.duration_us {
            write!(
                self.writer,
                "{{\"ph\":\"X\",\"pid\":1,\"ts\":{:.3},\"dur\":{duration_us:.3},\"tid\":{},\"name\":",
                event.ts, event.tid
            )?;
        } else {
            write!(
                self.writer,
                "{{\"ph\":\"{}\",\"pid\":1,\"ts\":{:.3},\"tid\":{},\"name\":",
                event.phase, event.ts, event.tid
            )?;
        }

        self.payload(event.name, event.target, event.fields)
    }

    /// Writes the name, category and fields shared by every event.
    fn payload(&mut self, name: &str, target: &str, fields: &str) -> io::Result<()> {
        write_json_string(&mut self.writer, name)?;
        self.writer.write_all(b",\"cat\":")?;
        write_json_string(&mut self.writer, target)?;
        self.writer.write_all(b",\"args\":{\"fields\":")?;
        write_json_string(&mut self.writer, fields)?;
        self.writer.write_all(b"}}")
    }

    /// Writes the separator before every event but the first.
    fn separator(&mut self) -> io::Result<()> {
        if !self.first {
            self.writer.write_all(b",\n")?;
        }

        self.first = false;

        Ok(())
    }

    /// Writes the closing bracket and flushes; later calls do nothing.
    pub(crate) fn finish(&mut self) {
        if self.finished {
            return;
        }

        self.finished = true;

        let _ = self.writer.write_all(b"\n]\n");
        let _ = self.writer.flush();
    }
}

/// Writes a quoted JSON string; control characters become `\n`, `\r`, `\t`
/// or `\uXXXX`.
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
    fn writer_emits_begin_end_and_complete_events() {
        let mut bytes = Vec::new();

        {
            let mut writer = TraceWriter::new(&mut bytes);
            writer.event("B", 1.0, 0, "step_session", "openfnv_host", "delta_us=16");
            writer.event("E", 2.0, 0, "step_session", "openfnv_host", "delta_us=16");
            writer.complete(3.0, 2.5, 0, "frame", "openfnv::frame", "frame_us=2");
            writer.finish();
        }

        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.starts_with('['));
        assert!(text.trim_end().ends_with(']'));
        crate::trace::assert_common_trace_events(&text);
        assert!(text.contains(r#""dur":2.500"#));
    }

    #[test]
    fn writer_escapes_json_strings() {
        let mut bytes = Vec::new();

        {
            let mut writer = TraceWriter::new(&mut bytes);
            writer.event("i", 1.0, 0, "quote\"slash\\", "target", "");
            writer.finish();
        }

        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.contains(r#""name":"quote\"slash\\""#));
    }
}
