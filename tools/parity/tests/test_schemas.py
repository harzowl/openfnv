"""Schema tests."""

from __future__ import annotations

import unittest

from tools.parity.schemas import (
    Difference,
    MANIFEST_SCHEMA,
    SCENARIO_SCHEMA,
    SchemaError,
    compare_exact,
    validate_manifest,
    validate_scenario,
)


def manifest() -> dict:
    return {
        "schema": MANIFEST_SCHEMA,
        "scenario": "fnv/base/l0",
        "scenario_hash": "sha256:" + "a" * 64,
        "side": "candidate",
        "oracle_class": "runtime",
        "build": {"name": "OpenFNV", "version": "0.1.0", "sha256": "sha256:" + "b" * 64},
        "plugins": [{"name": "FalloutNV.esm", "sha256": "sha256:" + "c" * 64}],
        "settings_hash": "sha256:" + "d" * 64,
        "environment": {},
        "capture": {"tool": "test", "version": "1", "mode": "clean"},
        "inputs_hash": "sha256:" + "e" * 64,
        "started_utc": "2026-12-10T00:00:00Z",
        "finished_utc": "2026-12-10T00:00:01Z",
        "result": "pass",
        "metrics": {},
        "files": [{"path": "state/0001.json", "sha256": "sha256:" + "f" * 64}],
    }


def scenario() -> dict:
    return {
        "schema": SCENARIO_SCHEMA,
        "id": "fnv/base/l0",
        "layer": "L0",
        "oracle": "runtime",
        "determinism": "exact",
        "owner": "harzo",
        "issue": 253,
        "start": {"new_game": True},
        "steps": [{"id": "load", "observe": ["forms"]}],
        "negative_control": {"mutate": "one byte"},
    }


class SchemaTests(unittest.TestCase):
    def test_manifest_valid(self) -> None:
        validate_manifest(manifest())

    def test_absolute_path_rejected(self) -> None:
        value = manifest()
        value["files"][0]["path"] = "/tmp/leak"
        with self.assertRaises(SchemaError):
            validate_manifest(value)

    def test_scenario_requires_lane(self) -> None:
        value = scenario()
        value.pop("determinism")
        with self.assertRaises(SchemaError):
            validate_scenario(value)

    def test_exact_difference(self) -> None:
        with self.assertRaises(Difference) as caught:
            compare_exact({"a": 1, "b": 2}, {"a": 1, "b": 3})
        self.assertEqual(caught.exception.path, "$.b")

    def test_extra_event(self) -> None:
        with self.assertRaises(Difference) as caught:
            compare_exact([1], [1, 2])
        self.assertEqual(caught.exception.path, "$.length")


if __name__ == "__main__":
    unittest.main()
