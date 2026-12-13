"""Compare two oracle traces.

The retail trace is the ground truth. The candidate trace is OpenFNV or a
second retail run. Every result and screenshot is compared with an explicit
tolerance. Query steps that name a decomp function are reported per function.
"""

from __future__ import annotations

import argparse
import json
import sys
from dataclasses import dataclass, field
from pathlib import Path

import scenario as scenario_module


@dataclass(frozen=True)
class Failure:
    kind: str
    key: str
    expected: object
    actual: object


@dataclass(frozen=True)
class FunctionResult:
    function: str
    label: str
    passed: bool
    detail: str


@dataclass
class Trace:
    started: bool = False
    ended: bool = False
    results: dict[tuple[int, str, str], dict] = field(default_factory=dict)
    screenshots: dict[str, dict] = field(default_factory=dict)
    metadata: dict = field(default_factory=dict)


@dataclass
class Comparison:
    failures: list[Failure] = field(default_factory=list)
    function_results: list[FunctionResult] = field(default_factory=list)
    results: int = 0
    screenshots: int = 0

    @property
    def passed(self) -> bool:
        return not self.failures


def load_trace(path: str | Path) -> Trace:
    trace = Trace()

    for line in Path(path).read_text().splitlines():
        line = line.strip()

        if not line:
            continue

        try:
            event = json.loads(line)
        except json.JSONDecodeError as error:
            raise ValueError(f"{path}: invalid JSON line: {error}") from error

        kind = event.get("kind")

        if kind == "start":
            trace.started = True
            trace.metadata = event
        elif kind == "end":
            trace.ended = True
        elif kind == "result":
            key = (int(event["step"]), str(event["label"]), str(event["field"]))
            trace.results[key] = event
        elif kind == "screenshot":
            trace.screenshots[str(event["label"])] = event

    return trace


def close(left: float, right: float, tolerance: float) -> bool:
    return abs(left - right) <= tolerance


def compare_values(expected: object, actual: object, tolerance: float) -> bool:
    if isinstance(expected, (int, float)) and isinstance(actual, (int, float)):
        return close(float(expected), float(actual), tolerance)
    return expected == actual


def compare(
    retail: Trace,
    candidate: Trace,
    scenario: scenario_module.Scenario,
    tolerance: float = 0.0,
    mean_tolerance: float = 0.01,
) -> Comparison:
    comparison = Comparison(results=len(retail.results))

    if not retail.started or not retail.ended:
        comparison.failures.append(
            Failure("trace", "retail", "start and end lines", "missing")
        )
    if not candidate.started or not candidate.ended:
        comparison.failures.append(
            Failure("trace", "candidate", "start and end lines", "missing")
        )

    functions = scenario.function_map()
    function_state: dict[str, list[tuple[str, bool, str]]] = {}

    for key in sorted(set(retail.results) | set(candidate.results)):
        expected = retail.results.get(key)
        actual = candidate.results.get(key)
        name = f"step {key[0]} {key[1]}.{key[2]}"

        if expected is None:
            comparison.failures.append(Failure("result", name, "present", "missing"))
            continue
        if actual is None:
            comparison.failures.append(Failure("result", name, expected, "missing"))
            continue

        expected_error = expected.get("error")
        actual_error = actual.get("error")

        if expected_error is not None or actual_error is not None:
            passed = expected_error == actual_error
            detail = f"error {expected_error!r} vs {actual_error!r}"
        else:
            step = scenario.step_for(key[1])
            step_tolerance = tolerance

            if step is not None and step.tolerance is not None:
                step_tolerance = step.tolerance

            expected_value = expected.get("value")
            actual_value = actual.get("value")
            passed = compare_values(expected_value, actual_value, step_tolerance)
            detail = f"{expected_value!r} vs {actual_value!r}"

        if not passed:
            comparison.failures.append(
                Failure("result", name, expected.get("value"), actual.get("value"))
            )

        function = functions.get(key[1])

        if function:
            function_state.setdefault(function, []).append(
                (key[1], passed, detail)
            )

    for label in sorted(set(retail.screenshots) | set(candidate.screenshots)):
        expected = retail.screenshots.get(label)
        actual = candidate.screenshots.get(label)

        if expected is None or actual is None:
            comparison.failures.append(
                Failure("screenshot", label, "present", "missing")
            )
            continue

        width_ok = expected.get("width") == actual.get("width")
        height_ok = expected.get("height") == actual.get("height")
        mean_ok = close(
            float(expected.get("mean", 0.0)),
            float(actual.get("mean", 0.0)),
            mean_tolerance,
        )

        if not (width_ok and height_ok and mean_ok):
            comparison.failures.append(
                Failure(
                    "screenshot",
                    label,
                    {
                        "width": expected.get("width"),
                        "height": expected.get("height"),
                        "mean": expected.get("mean"),
                    },
                    {
                        "width": actual.get("width"),
                        "height": actual.get("height"),
                        "mean": actual.get("mean"),
                    },
                )
            )

    comparison.screenshots = len(retail.screenshots)

    for function, outcomes in sorted(function_state.items()):
        passed = all(outcome[1] for outcome in outcomes)
        detail = "; ".join(f"{label}: {text}" for label, _, text in outcomes)
        comparison.function_results.append(
            FunctionResult(function, outcomes[0][0], passed, detail)
        )

    return comparison


def report(comparison: Comparison) -> str:
    lines = [
        f"parity: {comparison.results} result(s), {comparison.screenshots} screenshot(s)"
    ]

    for result in comparison.function_results:
        status = "PASS" if result.passed else "FAIL"
        lines.append(f"{status} {result.function} {result.label}: {result.detail}")

    for failure in comparison.failures:
        lines.append(
            f"FAIL {failure.kind} {failure.key}: expected {failure.expected!r}, "
            f"got {failure.actual!r}"
        )

    lines.append(f"{len(comparison.failures)} failure(s)")
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--scenario", required=True, help="scenario JSON")
    parser.add_argument("--retail", required=True, help="retail trace JSONL")
    parser.add_argument("--candidate", required=True, help="candidate trace JSONL")
    parser.add_argument("--tolerance", type=float, default=0.0)
    parser.add_argument("--mean-tolerance", type=float, default=0.01)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    loaded = scenario_module.load(args.scenario)
    comparison = compare(
        load_trace(args.retail),
        load_trace(args.candidate),
        loaded,
        tolerance=args.tolerance,
        mean_tolerance=args.mean_tolerance,
    )

    if args.json:
        print(
            json.dumps(
                {
                    "passed": comparison.passed,
                    "results": comparison.results,
                    "screenshots": comparison.screenshots,
                    "failures": [
                        {
                            "kind": failure.kind,
                            "key": failure.key,
                            "expected": failure.expected,
                            "actual": failure.actual,
                        }
                        for failure in comparison.failures
                    ],
                    "functions": [
                        {
                            "function": result.function,
                            "label": result.label,
                            "passed": result.passed,
                            "detail": result.detail,
                        }
                        for result in comparison.function_results
                    ],
                },
                indent=2,
            )
        )
    else:
        print(report(comparison))

    raise SystemExit(0 if comparison.passed else 1)


if __name__ == "__main__":
    main()
