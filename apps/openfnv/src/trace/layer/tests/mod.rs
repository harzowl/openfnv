use super::*;
use tracing::Level;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::Registry;

#[test]
fn layer_writes_spans_and_frame_events() {
    let text = run_report(TraceTargets::All, || {
        let span = tracing::info_span!("test_span", value = 7);
        let _enter = span.enter();
        emit_frame(1234);
    });

    assert!(text.contains("test_span"));
    crate::trace::assert_common_trace_events(&text);
    assert!(text.contains(r#""dur":1234.000"#));
}

#[test]
fn recorded_span_fields_reach_the_trace() {
    let text = run_report(TraceTargets::All, || {
        let span = tracing::info_span!("metrics_span", asset_hits = tracing::field::Empty);
        let _enter = span.enter();
        span.record("asset_hits", 7u64);
    });

    assert!(text.contains("metrics_span"), "{text}");
    assert!(text.contains("asset_hits=7"), "{text}");
}

#[test]
fn frame_mode_drops_spans() {
    let text = run_report(TraceTargets::Frame, || {
        let span = tracing::info_span!("dropped_span");
        let _enter = span.enter();
        emit_frame(99);
    });

    assert!(!text.contains("dropped_span"), "{text}");
    assert!(text.contains(r#""dur":99.000"#), "{text}");
}

#[test]
fn gpu_mode_keeps_render_spans_only() {
    let text = run_report(TraceTargets::Gpu, || {
        let cpu = tracing::info_span!(target: "openfnv_host", "cpu_span");
        let _cpu = cpu.enter();
        let gpu = tracing::info_span!(target: "openfnv_render", "gpu_span");
        let _gpu = gpu.enter();
    });

    assert!(!text.contains("cpu_span"), "{text}");
    assert!(text.contains("gpu_span"), "{text}");
}

/// Emits one synthetic complete frame event.
fn emit_frame(frame_us: u64) {
    tracing::event!(
        name: FRAME_NAME,
        target: "openfnv::frame",
        Level::DEBUG,
        frame_us = frame_us
    );
}

/// Captures one trace report from a closure run under a scoped subscriber.
fn run_report(targets: TraceTargets, body: impl FnOnce()) -> String {
    let (path, (layer, guard)) = report(targets);
    let subscriber = tracing_subscriber::registry().with(layer);

    tracing::subscriber::with_default(subscriber, body);

    finish(path, guard)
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
