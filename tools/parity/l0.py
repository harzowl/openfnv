"""L0 dataset comparison."""

from __future__ import annotations

import hashlib
from dataclasses import dataclass

from .canonical import CanonicalDump, CanonicalError, read


class L0Error(ValueError):
    """The dataset comparison was refused or failed."""


@dataclass(frozen=True)
class L0Input:
    """One named plugin on one side."""

    name: str
    data: bytes


@dataclass(frozen=True)
class L0Report:
    """Summary of a passing L0 comparison."""

    plugins: int
    records: int
    groups: int
    signatures: int
    digest: str


def compare_l0(oracle: list[L0Input], candidate: list[L0Input]) -> L0Report:
    """Compares two plugin sets by canonical dump."""
    if len(oracle) != len(candidate):
        raise L0Error(
            f"plugin sets differ: oracle {len(oracle)}, candidate {len(candidate)}"
        )

    records = 0
    groups = 0
    signatures: set[bytes] = set()
    digests: list[str] = []
    for expected, actual in zip(oracle, candidate, strict=True):
        if expected.name != actual.name:
            raise L0Error(
                f"plugin name differs: oracle {expected.name}, candidate {actual.name}"
            )
        try:
            expected_dump = read(expected.data)
            actual_dump = read(actual.data)
        except CanonicalError as error:
            raise L0Error(f"plugin {expected.name}: {error}") from error
        if expected_dump != actual_dump:
            raise L0Error(
                f"plugin {expected.name} differs: "
                f"oracle {expected_dump.digest()}, candidate {actual_dump.digest()}"
            )
        records += len(expected_dump.records) - 1
        groups += len(expected_dump.groups)
        signatures.update(
            signature
            for signature in expected_dump.signature_counts()
            if signature != b"TES4"
        )
        digests.append(expected_dump.digest())

    digest = hashlib.sha256()
    for value in digests:
        digest.update(value.encode())
    return L0Report(
        plugins=len(oracle),
        records=records,
        groups=groups,
        signatures=len(signatures),
        digest="sha256:" + digest.hexdigest(),
    )


def run_l0_scenario(
    scenario: dict[str, object], oracle: list[L0Input], candidate: list[L0Input]
) -> L0Report:
    """Runs an L0 scenario after checking its evidence policy."""
    if scenario.get("schema") != "openfnv.parity.scenario/1":
        raise L0Error("unexpected scenario schema")
    if scenario.get("layer") != "L0":
        raise L0Error("scenario layer is not L0")
    if scenario.get("oracle") not in {"runtime", "documented"}:
        raise L0Error(
            f"oracle class {scenario.get('oracle')!r} is not acceptance evidence"
        )
    if scenario.get("determinism") != "exact":
        raise L0Error("L0 requires the exact lane")
    if not scenario.get("negative_control"):
        raise L0Error("scenario has no negative control")

    return compare_l0(oracle, candidate)
