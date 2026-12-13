#!/usr/bin/env python3
"""Require a parity decision when a covered implementation file changes."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
COVERED = {"partial", "implemented", "partial-verified", "verified", "replacement"}
TRAILER = re.compile(r"^Parity:\s*(\S.*)$", re.MULTILINE)


def covered_paths(root: Path = ROOT) -> set[str]:
    """Returns rust paths named by covered ledger rows."""
    path = root / "parity/ledger.tsv"
    covered: set[str] = set()

    for line in path.read_text().splitlines():
        if not line or line.startswith("#"):
            continue

        fields = line.split("\t")

        if len(fields) < 8 or fields[0] == "address":
            continue

        if fields[4] in COVERED and fields[5]:
            covered.add(fields[5])

    return covered


def staged_paths(root: Path = ROOT) -> set[str]:
    """Returns paths staged in the index."""
    result = subprocess.run(
        [
            "git",
            "-C",
            str(root),
            "diff",
            "--cached",
            "--name-only",
            "--diff-filter=ACM",
        ],
        check=True,
        capture_output=True,
        text=True,
    )

    return {line for line in result.stdout.splitlines() if line}


def has_parity_trailer(message: str) -> bool:
    """Returns whether the message records a parity decision."""
    return TRAILER.search(message) is not None


def needs_decision(
    staged: set[str],
    covered: set[str],
    ledger_staged: bool,
    message: str,
) -> list[str]:
    """Returns covered files that need a parity decision."""
    touched = staged & covered

    if not touched or ledger_staged or has_parity_trailer(message):
        return []

    return sorted(touched)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--message", required=True, help="commit message file")
    parser.add_argument("--root", default=str(ROOT))
    args = parser.parse_args()
    root = Path(args.root).resolve()
    staged = staged_paths(root)
    covered = covered_paths(root)
    message = Path(args.message).read_text()
    touched = needs_decision(staged, covered, "parity/ledger.tsv" in staged, message)

    if not touched:
        return

    print(
        "parity: covered implementation files changed without a decision:",
        file=sys.stderr,
    )

    for path in touched:
        print(f"  {path}", file=sys.stderr)

    print(
        "Update the matching ledger rows and commit them, or add a "
        "'Parity: reviewed' trailer when behaviour is unchanged.",
        file=sys.stderr,
    )
    raise SystemExit(1)


if __name__ == "__main__":
    main()
