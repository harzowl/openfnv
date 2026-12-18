import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import trace_report


def sample_events() -> list[dict]:
    return [
        {
            "ph": "B",
            "ts": 10.0,
            "tid": 1,
            "name": "build_world_scene",
            "args": {"fields": "cell=4096;chunks=1"},
        },
        {
            "ph": "E",
            "ts": 35.0,
            "tid": 1,
            "name": "build_world_scene",
            "args": {"fields": "cell=4096;chunks=3;meshes=12"},
        },
        {
            "ph": "X",
            "ts": 0.0,
            "dur": 16000.0,
            "tid": 1,
            "name": "frame",
            "args": {"fields": "frame_us=16000"},
        },
        {
            "ph": "i",
            "ts": 40.0,
            "tid": 2,
            "name": "cache residency",
            "args": {"fields": "chunk_hits=4;asset_entries=2;model_max_entries=256"},
        },
    ]


class TraceReportTest(unittest.TestCase):
    def test_spans_merge_recorded_fields(self) -> None:
        spans = trace_report.completed_spans(sample_events())
        by_name = {span.name: span for span in spans}

        self.assertEqual(
            dict(by_name["build_world_scene"].fields),
            {"cell": "4096", "chunks": "3", "meshes": "12"},
        )
        self.assertEqual(by_name["frame"].duration_us, 16000.0)

    def test_metric_events_surface_cache_fields(self) -> None:
        metrics = trace_report.metric_events(sample_events())

        self.assertEqual(len(metrics), 1)
        self.assertEqual(metrics[0].name, "cache residency")
        self.assertEqual(
            dict(metrics[0].fields)["chunk_hits"],
            "4",
        )
        self.assertIn(
            "model_max_entries=256", trace_report.format_fields(metrics[0].fields)
        )

    def test_cli_prints_span_and_metric_fields(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "trace.json"
            path.write_text(json.dumps(sample_events()), encoding="utf-8")

            output = trace_report.main.__module__
            script = Path(trace_report.__file__)
            import io
            from contextlib import redirect_stdout

            buffer = io.StringIO()
            original_argv = sys.argv
            sys.argv = [str(script), str(path)]
            try:
                with redirect_stdout(buffer):
                    trace_report.main()
            finally:
                sys.argv = original_argv

            text = buffer.getvalue()
            self.assertIn("build_world_scene", text)
            self.assertIn("chunks=3", text)
            self.assertIn("cache residency", text)
            self.assertIn("chunk_hits=4", text)
            self.assertEqual(output, "trace_report")


if __name__ == "__main__":
    unittest.main()
