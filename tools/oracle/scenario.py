"""Scenario format for the retail oracle.

A scenario is a JSON document. Each step is one observable action. A query
step may name the decomp function it exercises; the comparator uses that to
report per-function evidence.
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass
from pathlib import Path

FUNCTION_ADDRESS = re.compile(r"^0x[0-9a-fA-F]{8}$")
STEP_KINDS = ("wait", "console", "query", "screenshot", "manual", "save")


class ScenarioError(ValueError):
    """A scenario is malformed."""


@dataclass(frozen=True)
class Step:
    kind: str
    value: object
    label: str | None = None
    field: str | None = None
    function: str | None = None
    tolerance: float | None = None


@dataclass(frozen=True)
class Scenario:
    name: str
    title: str
    start: str
    steps: tuple[Step, ...]

    def plugin_steps(self) -> list[dict]:
        """The steps in the capture plugin's job format."""
        steps = []

        for step in self.steps:
            if step.kind == "wait":
                steps.append({"frames": step.value})
            elif step.kind == "console":
                steps.append({"console": step.value})
            elif step.kind == "query":
                steps.append(
                    {"query": step.value, "label": step.label, "field": step.field}
                )
            elif step.kind == "screenshot":
                steps.append({"screenshot": step.label})
            elif step.kind == "manual":
                steps.append({"manual": step.value})
            elif step.kind == "save":
                steps.append({"console": f"save {step.value}"})

        return steps

    def job(self) -> dict:
        return {
            "name": self.name,
            "title": self.title,
            "start": self.start,
            "steps": self.plugin_steps(),
        }

    def function_map(self) -> dict[str, str]:
        return {
            step.label: step.function
            for step in self.steps
            if step.kind == "query" and step.label and step.function
        }

    def step_for(self, label: str) -> Step | None:
        for step in self.steps:
            if step.label == label:
                return step
        return None


def load(path: str | Path) -> Scenario:
    data = json.loads(Path(path).read_text())
    return from_mapping(data)


def from_mapping(data: dict) -> Scenario:
    if not isinstance(data, dict):
        raise ScenarioError("scenario must be an object")

    for key in ("name", "title", "start", "steps"):
        if key not in data:
            raise ScenarioError(f"missing {key}")

    if not isinstance(data["steps"], list) or not data["steps"]:
        raise ScenarioError("steps must be a non-empty list")

    steps = []

    for index, raw in enumerate(data["steps"]):
        steps.append(parse_step(raw, index))

    return Scenario(
        name=str(data["name"]),
        title=str(data["title"]),
        start=str(data["start"]),
        steps=tuple(steps),
    )


def parse_step(raw: dict, index: int) -> Step:
    if not isinstance(raw, dict):
        raise ScenarioError(f"step {index}: must be an object")

    kinds = [kind for kind in STEP_KINDS if kind in raw]

    if len(kinds) != 1:
        raise ScenarioError(
            f"step {index}: expected exactly one of {', '.join(STEP_KINDS)}"
        )

    kind = kinds[0]
    value = raw[kind]
    label = raw.get("label")
    field = raw.get("field")
    function = raw.get("function")
    tolerance = raw.get("tolerance")

    if kind == "wait":
        if not isinstance(value, int) or value < 0:
            raise ScenarioError(f"step {index}: wait must be a non-negative integer")
    elif kind in ("console", "manual"):
        if not isinstance(value, str) or not value:
            raise ScenarioError(f"step {index}: {kind} must be a non-empty string")
    elif kind == "save":
        if not isinstance(value, str) or not value:
            raise ScenarioError(f"step {index}: save must be a non-empty string")
    elif kind == "query":
        if not isinstance(value, str) or not value:
            raise ScenarioError(f"step {index}: query must be a non-empty string")
        if not isinstance(label, str) or not label:
            raise ScenarioError(f"step {index}: query needs a label")
        if not isinstance(field, str) or not field:
            raise ScenarioError(f"step {index}: query needs a field")
    elif kind == "screenshot":
        if value is True:
            value = "screenshot"
        if not isinstance(value, str) or not value:
            raise ScenarioError(f"step {index}: screenshot needs a label")

        label = value
        value = None

    if function is not None:
        if not isinstance(function, str) or not FUNCTION_ADDRESS.match(function):
            raise ScenarioError(
                f"step {index}: function must be 0x plus eight hex digits"
            )

    if tolerance is not None:
        if not isinstance(tolerance, (int, float)) or tolerance < 0:
            raise ScenarioError(f"step {index}: tolerance must be non-negative")
        tolerance = float(tolerance)

    return Step(
        kind=kind,
        value=value,
        label=label,
        field=field,
        function=function,
        tolerance=tolerance,
    )
