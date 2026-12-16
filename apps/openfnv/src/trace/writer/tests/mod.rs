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
