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
