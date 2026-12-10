"""Versioned parity schemas and exact comparison."""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import Any

MANIFEST_SCHEMA = "openfnv.parity.manifest/1"
STATE_SCHEMA = "openfnv.parity.state/1"
EVENT_SCHEMA = "openfnv.parity.event/1"
SCENARIO_SCHEMA = "openfnv.parity.scenario/1"
TOLERANCE_SCHEMA = "openfnv.parity.tolerance/1"
KNOWN_DIFFERENCE_SCHEMA = "openfnv.parity.known-difference/1"

LAYERS = {"L0", "L1", "L2", "L3", "L4", "L5"}
ORACLES = {"runtime", "documented", "decomp", "hypothesis"}
LANES = {"exact", "bounded", "statistical"}
SIDES = {"oracle", "candidate"}
OUTCOMES = {"pass", "fail", "error"}
HASH = re.compile(r"^sha256:[0-9a-f]{64}$")


class SchemaError(ValueError):
    """A schema or evidence value is invalid."""


class Difference(Exception):
    """The first exact difference between two values."""

    def __init__(self, path: str, expected: Any, actual: Any) -> None:
        self.path = path
        self.expected = expected
        self.actual = actual
        super().__init__(f"difference at {path}: expected {expected}, actual {actual}")



def _nonempty(value: Any, field: str) -> None:
    if not isinstance(value, str) or not value.strip():
        raise SchemaError(f"empty {field}")


def _hash(value: Any, field: str) -> None:
    if not isinstance(value, str) or not HASH.match(value):
        raise SchemaError(f"invalid SHA-256 in {field}")


def _relative(value: Any, field: str) -> None:
    if (
        not isinstance(value, str)
        or not value
        or value.startswith(("/", "\\"))
        or ":" in value
        or ".." in value.split("/")
        or ".." in value.split("\\")
    ):
        raise SchemaError(f"invalid relative path in {field}")


def validate_manifest(manifest: dict[str, Any]) -> None:
    """Validates a run manifest."""
    if manifest.get("schema") != MANIFEST_SCHEMA:
        raise SchemaError(f"schema {manifest.get('schema')!r}, expected {MANIFEST_SCHEMA}")
    _nonempty(manifest.get("scenario"), "scenario")
    _hash(manifest.get("scenario_hash"), "scenario_hash")
    if manifest.get("side") not in SIDES:
        raise SchemaError("invalid side")
    if manifest.get("oracle_class") not in ORACLES:
        raise SchemaError("invalid oracle class")
    build = manifest.get("build")
    if not isinstance(build, dict):
        raise SchemaError("missing build")
    _nonempty(build.get("name"), "build.name")
    _nonempty(build.get("version"), "build.version")
    _hash(build.get("sha256"), "build.sha256")
    plugins = manifest.get("plugins")
    if not isinstance(plugins, list) or not plugins:
        raise SchemaError("empty plugins")
    for plugin in plugins:
        if not isinstance(plugin, dict):
            raise SchemaError("invalid plugin")
        _nonempty(plugin.get("name"), "plugins.name")
        _hash(plugin.get("sha256"), "plugins.sha256")
    _hash(manifest.get("settings_hash"), "settings_hash")
    _hash(manifest.get("inputs_hash"), "inputs_hash")
    capture = manifest.get("capture")
    if not isinstance(capture, dict):
        raise SchemaError("missing capture")
    for field in ("tool", "version", "mode"):
        _nonempty(capture.get(field), f"capture.{field}")
    if manifest.get("result") not in OUTCOMES:
        raise SchemaError("invalid result")
    files = manifest.get("files", [])
    if not isinstance(files, list):
        raise SchemaError("invalid files")
    for item in files:
        if not isinstance(item, dict):
            raise SchemaError("invalid file")
        _relative(item.get("path"), "files.path")
        _hash(item.get("sha256"), "files.sha256")


def validate_scenario(scenario: dict[str, Any]) -> None:
    """Validates an acceptance scenario."""
    if scenario.get("schema") != SCENARIO_SCHEMA:
        raise SchemaError(f"schema {scenario.get('schema')!r}, expected {SCENARIO_SCHEMA}")
    _nonempty(scenario.get("id"), "id")
    if scenario.get("layer") not in LAYERS:
        raise SchemaError("invalid layer")
    if scenario.get("oracle") not in ORACLES:
        raise SchemaError("invalid oracle")
    if scenario.get("determinism") not in LANES:
        raise SchemaError("invalid determinism lane")
    _nonempty(scenario.get("owner"), "owner")
    if not isinstance(scenario.get("issue"), int) or scenario["issue"] <= 0:
        raise SchemaError("empty issue")
    if scenario.get("start") is None:
        raise SchemaError("empty start")
    steps = scenario.get("steps")
    if not isinstance(steps, list) or not steps:
        raise SchemaError("empty steps")
    for step in steps:
        if not isinstance(step, dict):
            raise SchemaError("invalid step")
        _nonempty(step.get("id"), "steps.id")
        if not any(step.get(key) for key in ("action", "until", "observe")):
            raise SchemaError("steps.action/until/observe")
    if scenario.get("negative_control") is None:
        raise SchemaError("empty negative_control")


def validate_tolerance(tolerance: dict[str, Any]) -> None:
    """Validates a comparison tolerance."""
    if tolerance.get("schema") != TOLERANCE_SCHEMA:
        raise SchemaError("unexpected tolerance schema")
    _nonempty(tolerance.get("channel"), "channel")
    if tolerance.get("lane") not in LANES:
        raise SchemaError("invalid lane")
    bound = tolerance.get("bound")
    if not isinstance(bound, (int, float)) or bound < 0:
        raise SchemaError("value out of range in bound")
    _nonempty(tolerance.get("unit"), "unit")


def validate_known_difference(difference: dict[str, Any]) -> None:
    """Validates a known-difference record."""
    if difference.get("schema") != KNOWN_DIFFERENCE_SCHEMA:
        raise SchemaError("unexpected known-difference schema")
    _nonempty(difference.get("id"), "id")
    _nonempty(difference.get("owner"), "owner")
    _nonempty(difference.get("expires"), "expires")
    _nonempty(difference.get("reason"), "reason")
    if not isinstance(difference.get("issue"), int) or difference["issue"] <= 0:
        raise SchemaError("empty issue")


def compare_exact(expected: Any, actual: Any, path: str = "$") -> None:
    """Raises the first exact difference between two JSON values."""
    if isinstance(expected, dict) and isinstance(actual, dict):
        for key, value in expected.items():
            if key not in actual:
                raise Difference(f"{path}.{key}", value, None)
            compare_exact(value, actual[key], f"{path}.{key}")
        for key, value in actual.items():
            if key not in expected:
                raise Difference(f"{path}.{key}", None, value)
        return
    if isinstance(expected, list) and isinstance(actual, list):
        if len(expected) != len(actual):
            raise Difference(f"{path}.length", len(expected), len(actual))
        for index, (left, right) in enumerate(zip(expected, actual, strict=True)):
            compare_exact(left, right, f"{path}[{index}]")
        return
    if expected != actual:
        raise Difference(path, expected, actual)
