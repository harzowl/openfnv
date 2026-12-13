import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import compare
import runner
import scenario


class ScenarioTest(unittest.TestCase):
    def test_query_with_function_is_stripped_from_plugin_job(self) -> None:
        loaded = scenario.from_mapping(
            {
                "name": "test",
                "title": "Test",
                "start": "load",
                "steps": [
                    {
                        "query": "player.getav health",
                        "label": "health",
                        "field": "value",
                        "function": "0x00401000",
                        "tolerance": 0.5,
                    },
                    {"screenshot": "shot"},
                ],
            }
        )
        self.assertEqual(loaded.function_map(), {"health": "0x00401000"})
        self.assertEqual(
            loaded.plugin_steps(),
            [
                {"query": "player.getav health", "label": "health", "field": "value"},
                {"screenshot": "shot"},
            ],
        )

    def test_invalid_function_address_fails(self) -> None:
        with self.assertRaises(scenario.ScenarioError):
            scenario.from_mapping(
                {
                    "name": "test",
                    "title": "Test",
                    "start": "load",
                    "steps": [
                        {
                            "query": "x",
                            "label": "x",
                            "field": "value",
                            "function": "not-an-address",
                        }
                    ],
                }
            )

    def test_query_without_label_fails(self) -> None:
        with self.assertRaises(scenario.ScenarioError):
            scenario.from_mapping(
                {
                    "name": "test",
                    "title": "Test",
                    "start": "load",
                    "steps": [{"query": "x", "field": "value"}],
                }
            )


class CompareTest(unittest.TestCase):
    def setUp(self) -> None:
        self._temp = tempfile.TemporaryDirectory()
        self.root = Path(self._temp.name)
        self.scenario = scenario.from_mapping(
            {
                "name": "test",
                "title": "Test",
                "start": "load",
                "steps": [
                    {
                        "query": "player.getitemcount 0000000F",
                        "label": "gold",
                        "field": "value",
                        "function": "0x00401000",
                    },
                    {
                        "query": "player.getav health",
                        "label": "health",
                        "field": "value",
                        "tolerance": 1.0,
                    },
                    {"screenshot": "shot"},
                ],
            }
        )

    def tearDown(self) -> None:
        self._temp.cleanup()

    def write_trace(self, name: str, health: float, mean: float = 0.5) -> Path:
        path = self.root / name
        lines = [
            json.dumps({"kind": "start", "job": "test"}),
            json.dumps(
                {
                    "kind": "result",
                    "step": 1,
                    "label": "gold",
                    "field": "value",
                    "value": 10,
                }
            ),
            json.dumps(
                {
                    "kind": "result",
                    "step": 2,
                    "label": "health",
                    "field": "value",
                    "value": health,
                }
            ),
            json.dumps(
                {
                    "kind": "screenshot",
                    "step": 3,
                    "label": "shot",
                    "width": 1280,
                    "height": 720,
                    "mean": mean,
                }
            ),
            json.dumps({"kind": "end", "steps": 3}),
        ]
        path.write_text("\n".join(lines) + "\n")
        return path

    def test_equal_traces_pass(self) -> None:
        retail = compare.load_trace(self.write_trace("retail.jsonl", 100))
        candidate = compare.load_trace(self.write_trace("candidate.jsonl", 100))
        result = compare.compare(retail, candidate, self.scenario)
        self.assertTrue(result.passed)
        self.assertEqual(len(result.function_results), 1)
        self.assertTrue(result.function_results[0].passed)

    def test_value_outside_tolerance_fails(self) -> None:
        retail = compare.load_trace(self.write_trace("retail.jsonl", 100))
        candidate = compare.load_trace(self.write_trace("candidate.jsonl", 98))
        result = compare.compare(retail, candidate, self.scenario)
        self.assertFalse(result.passed)

    def test_value_inside_tolerance_passes(self) -> None:
        retail = compare.load_trace(self.write_trace("retail.jsonl", 100))
        candidate = compare.load_trace(self.write_trace("candidate.jsonl", 99.5))
        result = compare.compare(retail, candidate, self.scenario)
        self.assertTrue(result.passed)

    def test_missing_result_fails(self) -> None:
        retail = compare.load_trace(self.write_trace("retail.jsonl", 100))
        candidate_path = self.write_trace("candidate.jsonl", 100)
        candidate_path.write_text(
            "\n".join(
                line
                for line in candidate_path.read_text().splitlines()
                if '"label": "gold"' not in line
            )
            + "\n"
        )
        result = compare.compare(
            retail, compare.load_trace(candidate_path), self.scenario
        )
        self.assertFalse(result.passed)

    def test_screenshot_mean_outside_tolerance_fails(self) -> None:
        retail = compare.load_trace(self.write_trace("retail.jsonl", 100, 0.5))
        candidate = compare.load_trace(self.write_trace("candidate.jsonl", 100, 0.6))
        result = compare.compare(retail, candidate, self.scenario)
        self.assertFalse(result.passed)


class RunnerTest(unittest.TestCase):
    def test_prepare_and_find_trace(self) -> None:
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            loaded = scenario.from_mapping(
                {
                    "name": "test",
                    "title": "Test",
                    "start": "load",
                    "steps": [{"wait": 1}],
                }
            )
            since = 0.0
            job = runner.prepare_capture(root, loaded, menu_console=["load autosave"])
            self.assertTrue(job.exists())
            self.assertTrue((root / "auto.json").exists())
            trace = root / "out" / "test.123.jsonl"
            trace.write_text('{"kind": "start"}\n{"kind": "end"}\n')
            found = runner.find_trace(root, "test", since)
            self.assertEqual(found, trace)
            stored = runner.store_trace(trace, root / "traces" / "test.jsonl", loaded)
            self.assertTrue(stored.exists())
            self.assertTrue((root / "traces" / "test.manifest.json").exists())


if __name__ == "__main__":
    unittest.main()
