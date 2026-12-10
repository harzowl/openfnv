#!/usr/bin/env python3
"""Command-line entry point for the parity tools."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from .canonical import CanonicalError
from .coverage import coverage
from .l0 import L0Error, L0Input, compare_l0, run_l0_scenario
from .schemas import SCENARIO_SCHEMA


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    l0 = commands.add_parser("l0", help="compare two L0 plugin sets")
    l0.add_argument("--oracle", type=Path, required=True)
    l0.add_argument("--candidate", type=Path, required=True)
    l0.add_argument("--scenario", type=Path, help="scenario JSON")
    l0.add_argument("--negative-control", action="store_true")
    cover = commands.add_parser("coverage", help="count plugin structure without a full dump")
    cover.add_argument("--dir", type=Path, required=True)
    return parser.parse_args(argv)


def load_plugins(root: Path) -> list[L0Input]:
    plugins = []
    for path in sorted(root.iterdir(), key=lambda item: item.name.lower()):
        if path.is_file() and path.suffix.lower() in {".esm", ".esp"}:
            plugins.append(L0Input(path.name, path.read_bytes()))
    return plugins


def coverage_command(root: Path) -> int:
    total = {"plugins": 0, "records": 0, "groups": 0, "subrecords": 0}
    signatures: set[bytes] = set()
    try:
        for name, path in sorted(
            (item.name, item) for item in root.iterdir()
            if item.is_file() and item.suffix.lower() in {".esm", ".esp"}
        ):
            result = coverage(path.read_bytes())
            total["plugins"] += 1
            total["records"] += result.records - 1
            total["groups"] += result.groups
            total["subrecords"] += result.subrecords
            signatures.update(
                signature for signature in result.signatures if signature != b"TES4"
            )
    except (OSError, CanonicalError) as error:
        print(f"coverage: {error}", file=sys.stderr)
        return 1
    print(json.dumps({**total, "signatures": len(signatures)}, indent=2, sort_keys=True))
    return 0


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    if args.command == "coverage":
        return coverage_command(args.dir)
    try:
        oracle = load_plugins(args.oracle)
        candidate = load_plugins(args.candidate)
        scenario = (
            json.loads(args.scenario.read_text())
            if args.scenario
            else {
                "schema": SCENARIO_SCHEMA,
                "layer": "L0",
                "oracle": "runtime",
                "determinism": "exact",
                "negative_control": {"mutate": "one byte"},
            }
        )
        if args.negative_control:
            return run_negative_control(scenario, oracle, candidate)
        report = run_l0_scenario(scenario, oracle, candidate)
    except (OSError, json.JSONDecodeError, L0Error) as error:
        print(f"l0: {error}", file=sys.stderr)
        return 1

    print(
        json.dumps(
            {
                "plugins": report.plugins,
                "records": report.records,
                "groups": report.groups,
                "signatures": report.signatures,
                "digest": report.digest,
            },
            indent=2,
            sort_keys=True,
        )
    )
    return 0


def run_negative_control(
    scenario: dict, oracle: list[L0Input], candidate: list[L0Input]
) -> int:
    if not candidate:
        print("negative control: candidate is empty", file=sys.stderr)
        return 1
    mutated = list(candidate)
    data = bytearray(mutated[0].data)
    data[-1] ^= 0xFF
    mutated[0] = L0Input(mutated[0].name, bytes(data))
    try:
        run_l0_scenario(scenario, oracle, mutated)
    except L0Error:
        print("negative control rejected", file=sys.stderr)
        return 0
    print("negative control passed; expected a mismatch", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
