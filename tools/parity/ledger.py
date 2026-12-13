#!/usr/bin/env python3
"""Generate, check and baseline the OpenFNV parity ledger.

The ledger is a TSV with one row per unique function address. It is generated
from the pinned reference manifest. Status, rust_path, test and note survive a
regeneration, because those are the fields a contributor edits.

Usage:
    python3 tools/parity/ledger.py generate --reference <checkout>
    python3 tools/parity/ledger.py baseline
    python3 tools/parity/ledger.py check

The reference checkout is external. Never commit it, its source paths or its
symbol names. The public ledger uses an opaque unit hash and an area label.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:
    print("ledger: Python 3.11 or newer is required (tomllib)", file=sys.stderr)
    raise SystemExit(1)

ROOT = Path(__file__).resolve().parents[2]

HEADER = ["address", "unit", "area", "scope", "status", "rust_path", "test", "note"]
SCOPES = ("game", "middleware", "generated", "staging", "unmapped")
STATUSES = (
    "not-started",
    "partial",
    "implemented",
    "partial-verified",
    "verified",
    "replacement",
    "excluded",
    "triage",
)
EVIDENCE = ("partial", "implemented", "partial-verified", "verified", "replacement")
ADDRESS = re.compile(r"^0x[0-9a-f]{8}$")
UNIT = re.compile(r"^[0-9a-f]{12}$")
AREA = re.compile(r"^[a-z0-9-]+$")
METADATA = (
    "reference",
    "commit",
    "manifest_sha256",
    "units",
    "unique_units",
    "functions",
    "duplicates",
)


def fail(message: str) -> None:
    print(f"ledger: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_toml(path: Path) -> dict:
    with path.open("rb") as handle:
        return tomllib.load(handle)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def normalise_address(value: str) -> str:
    try:
        number = int(value, 16)
    except ValueError:
        fail(f"not a hex address: {value!r}")
    return f"0x{number:08x}"


def unit_id(source: str) -> str:
    return hashlib.sha256(source.encode("utf-8")).hexdigest()[:12]


def normalise_area(name: str) -> str:
    text = "".join(
        character.lower() if character.isalnum() else "-" for character in name
    )
    return text.strip("-") or "other"


def area_for(source: str) -> str:
    if source.startswith("third_party/zlib-1.2.1/"):
        return "zlib"

    parts = source.split("/")

    if parts[0] != "src" or len(parts) < 2:
        return "other"

    if len(parts) == 2:
        return "top-level"

    if parts[1] == "gamebryo2.2":
        return "gamebryo"

    return normalise_area(parts[1])


def classify(source: str, classification: dict) -> str:
    for scope in ("generated", "staging", "unmapped", "middleware"):
        for prefix in classification["scope"].get(scope, []):
            if source.startswith(prefix):
                return scope

    return "game"


def read_ledger(path: Path) -> tuple[list[str], dict[str, str], dict[str, dict]]:
    meta: dict[str, str] = {}
    rows: dict[str, dict] = {}
    header: list[str] | None = None

    for number, raw in enumerate(path.read_text().splitlines(), start=1):
        line = raw.rstrip("\r\n")

        if not line:
            continue

        if line.startswith("#"):
            body = line[1:].strip()

            if "=" in body:
                key, value = body.split("=", 1)
                meta[key.strip()] = value.strip()

            continue

        fields = line.split("\t")

        if header is None:
            header = fields

            if header != HEADER:
                fail(f"{path}:{number}: unexpected header {header}")

            continue

        if len(fields) != len(HEADER):
            fail(f"{path}:{number}: expected {len(HEADER)} columns, got {len(fields)}")

        row = dict(zip(HEADER, fields))

        if row["address"] in rows:
            fail(f"{path}:{number}: duplicate address {row['address']}")

        rows[row["address"]] = row

    if header is None:
        fail(f"{path}: no header")

    return header, meta, rows


def write_ledger(
    path: Path, pin: dict, rows: list[dict], duplicates: int, unit_count: int
) -> None:
    reference = pin["reference"]
    manifest = pin["manifest"]
    lines = [
        "# OpenFNV parity ledger",
        f"# reference={reference['repository']}",
        f"# commit={reference['commit']}",
        f"# manifest_sha256={reference['manifest_sha256']}",
        f"# units={manifest['units']}",
        f"# unique_units={unit_count}",
        f"# functions={len(rows)}",
        f"# duplicates={duplicates}",
        "\t".join(HEADER),
    ]

    for row in rows:
        lines.append("\t".join(row[column] for column in HEADER))

    path.write_text("\n".join(lines) + "\n")


def count_rows(rows: list[dict]) -> tuple[dict[str, int], dict[str, int]]:
    scopes = dict.fromkeys(SCOPES, 0)
    statuses = dict.fromkeys(STATUSES, 0)

    for row in rows:
        scopes[row["scope"]] += 1
        statuses[row["status"]] += 1

    return scopes, statuses


def validate_metadata(meta: dict[str, str], pin: dict, path: Path) -> None:
    reference = pin["reference"]
    manifest = pin["manifest"]
    expected = {
        "reference": reference["repository"],
        "commit": reference["commit"],
        "manifest_sha256": reference["manifest_sha256"],
        "units": str(manifest["units"]),
        "unique_units": str(manifest["unique_units"]),
        "functions": str(manifest["unique_functions"]),
        "duplicates": str(manifest["duplicate_addresses"]),
    }

    for key, value in expected.items():
        if meta.get(key) != value:
            fail(f"{path}: metadata {key}={meta.get(key)!r}, expected {value!r}")


def load_manifest(reference: Path, pin: dict) -> dict:
    manifest_path = reference / pin["reference"]["manifest"]

    if not manifest_path.is_file():
        fail(f"manifest not found: {manifest_path}")

    actual = sha256_file(manifest_path)
    expected = pin["reference"]["manifest_sha256"]

    if actual != expected:
        fail(
            f"manifest hash {actual} does not match the pin {expected}; "
            "update parity/pin.toml only with a new reviewed reference revision"
        )

    return json.loads(manifest_path.read_text())


def generate(args: argparse.Namespace) -> None:
    root = Path(args.root).resolve()
    pin = read_toml(root / "parity/pin.toml")
    classification = read_toml(root / "parity/classification.toml")
    reference = args.reference or os.environ.get("OPENFNV_REFERENCE_DIR")

    if not reference:
        fail("pass --reference or set OPENFNV_REFERENCE_DIR")

    data = load_manifest(Path(reference).resolve(), pin)
    units = data["units"]

    if len(units) != pin["manifest"]["units"]:
        fail(
            f"manifest has {len(units)} units, pin says {pin['manifest']['units']}; "
            "update parity/pin.toml"
        )

    ordered_units = sorted(
        units, key=lambda unit: (unit["source"], unit["compiler"], unit["flags"])
    )
    seen: dict[str, dict] = {}
    duplicates = 0
    unit_map: dict[str, tuple[str, str, str]] = {}

    for unit in ordered_units:
        source = unit["source"]
        scope = classify(source, classification)
        area = area_for(source)
        identity = unit_id(source)
        unit_map[identity] = (area, scope, source)

        for function in unit["functions"]:
            address = normalise_address(function["address"])
            current = {
                "address": address,
                "unit": identity,
                "area": area,
                "scope": scope,
            }

            if address in seen:
                duplicates += 1
                previous = seen[address]

                if (
                    previous["unit"] != identity
                    or previous["area"] != area
                    or previous["scope"] != scope
                ):
                    fail(
                        f"{address} appears in conflicting units: "
                        f"{previous['unit']}/{previous['scope']} and "
                        f"{identity}/{scope}"
                    )

                continue

            seen[address] = current

    if len(seen) != pin["manifest"]["unique_functions"]:
        fail(
            f"ledger has {len(seen)} unique functions, "
            f"pin says {pin['manifest']['unique_functions']}"
        )

    if duplicates != pin["manifest"]["duplicate_addresses"]:
        fail(
            f"ledger has {duplicates} duplicate rows, "
            f"pin says {pin['manifest']['duplicate_addresses']}"
        )

    if len(unit_map) != pin["manifest"]["unique_units"]:
        fail(
            f"ledger has {len(unit_map)} unique units, "
            f"pin says {pin['manifest']['unique_units']}"
        )

    ledger_path = root / "parity/ledger.tsv"
    existing: dict[str, dict] = {}

    if ledger_path.exists():
        _, _, existing = read_ledger(ledger_path)

    rows = []

    for address in sorted(seen, key=lambda value: int(value, 16)):
        fresh = seen[address]
        old = existing.get(address)

        if (
            old
            and old["unit"] == fresh["unit"]
            and old["area"] == fresh["area"]
            and old["scope"] == fresh["scope"]
        ):
            row = {
                **fresh,
                "status": old["status"],
                "rust_path": old["rust_path"],
                "test": old["test"],
                "note": old["note"],
            }
        else:
            row = {
                **fresh,
                "status": classification["defaults"][fresh["scope"]],
                "rust_path": "",
                "test": "",
                "note": classification["notes"].get(fresh["scope"], ""),
            }

        rows.append(row)

    write_ledger(ledger_path, pin, rows, duplicates, len(unit_map))

    if args.unit_map:
        map_path = Path(args.unit_map)
        lines = ["unit\tarea\tscope\tsource"]

        for identity in sorted(unit_map):
            area, scope, source = unit_map[identity]
            lines.append(f"{identity}\t{area}\t{scope}\t{source}")

        map_path.write_text("\n".join(lines) + "\n")
        print(f"unit map written to {map_path} (keep it local)")

    scopes, statuses = count_rows(rows)
    print(f"ledger: {len(rows)} functions in {ledger_path}")
    print("scopes: " + ", ".join(f"{key}={value}" for key, value in scopes.items()))
    print("statuses: " + ", ".join(f"{key}={value}" for key, value in statuses.items()))


def baseline(args: argparse.Namespace) -> None:
    root = Path(args.root).resolve()
    pin = read_toml(root / "parity/pin.toml")
    ledger_path = root / "parity/ledger.tsv"

    if not ledger_path.exists():
        fail(f"ledger not found: {ledger_path}")

    _, meta, rows_by_address = read_ledger(ledger_path)
    validate_metadata(meta, pin, ledger_path)
    rows = list(rows_by_address.values())
    scopes, statuses = count_rows(rows)
    manifest = pin["manifest"]
    lines = [
        "[meta]",
        f"total = {len(rows)}",
        f"units = {manifest['units']}",
        f"unique_units = {manifest['unique_units']}",
        f"duplicate_addresses = {manifest['duplicate_addresses']}",
        "",
        "[scopes]",
    ]

    lines.extend(f"{scope} = {scopes[scope]}" for scope in SCOPES)
    lines.append("")
    lines.append("[statuses]")
    lines.extend(f"{status} = {statuses[status]}" for status in STATUSES)
    (root / "parity/baseline.toml").write_text("\n".join(lines) + "\n")
    print(f"baseline: {len(rows)} functions")
    print("scopes: " + ", ".join(f"{key}={value}" for key, value in scopes.items()))
    print("statuses: " + ", ".join(f"{key}={value}" for key, value in statuses.items()))


def read_confirmations(root: Path) -> dict:
    path = root / "parity/confirmations.toml"

    if not path.exists():
        return {}

    data = read_toml(path)
    entries = data.get("address", {})

    if not isinstance(entries, dict):
        fail(f"{path}: [address] must be a table")

    return entries


def validate_confirmations(root: Path, rows: list[dict]) -> None:
    entries = read_confirmations(root)
    known = {row["address"] for row in rows}

    for address, entry in entries.items():
        if not ADDRESS.match(address):
            fail(f"{address}: invalid confirmation address")
        if address not in known:
            fail(f"{address}: confirmation for an unknown function")
        if not isinstance(entry, dict):
            fail(f"{address}: confirmation must be a table")

        for field in ("by", "date", "scope", "evidence"):
            value = entry.get(field)
            if not isinstance(value, str) or not value:
                fail(f"{address}: confirmation needs {field}")

        if not re.match(r"^\d{4}-\d{2}-\d{2}$", entry["date"]):
            fail(f"{address}: confirmation date must be YYYY-MM-DD")
        if entry["scope"] not in ("full", "partial"):
            fail(f"{address}: confirmation scope must be full or partial")

    for row in rows:
        address = row["address"]
        status = row["status"]
        entry = entries.get(address)

        if status in ("verified", "partial-verified"):
            if entry is None:
                fail(f"{address}: {status} needs an end-user confirmation")
            expected = "full" if status == "verified" else "partial"
            if entry["scope"] != expected:
                fail(
                    f"{address}: {status} needs a {expected} confirmation, "
                    f"found {entry['scope']}"
                )
        elif entry is not None:
            fail(f"{address}: confirmation exists but status is {status}")


def check(args: argparse.Namespace) -> None:
    root = Path(args.root).resolve()
    pin = read_toml(root / "parity/pin.toml")
    baseline = read_toml(root / "parity/baseline.toml")
    ledger_path = root / "parity/ledger.tsv"

    if not ledger_path.exists():
        fail(f"ledger not found: {ledger_path}")

    _, meta, rows_by_address = read_ledger(ledger_path)
    validate_metadata(meta, pin, ledger_path)
    rows = list(rows_by_address.values())

    if len(rows) != pin["manifest"]["unique_functions"]:
        fail(
            f"ledger has {len(rows)} rows, "
            f"pin says {pin['manifest']['unique_functions']}"
        )

    previous = None

    for row in rows:
        address = row["address"]
        scope = row["scope"]
        status = row["status"]

        if not ADDRESS.match(address):
            fail(f"{address}: invalid address")
        if previous is not None and int(address, 16) <= int(previous, 16):
            fail(f"{address}: addresses are not strictly sorted")
        previous = address

        if not UNIT.match(row["unit"]):
            fail(f"{address}: invalid unit id {row['unit']!r}")
        if not AREA.match(row["area"]):
            fail(f"{address}: invalid area {row['area']!r}")
        if scope not in SCOPES:
            fail(f"{address}: invalid scope {scope!r}")
        if status not in STATUSES:
            fail(f"{address}: invalid status {status!r}")

        if scope == "generated" and status != "excluded":
            fail(f"{address}: generated rows must be excluded")
        if scope in ("staging", "unmapped") and status != "triage":
            fail(f"{address}: {scope} rows must be triaged")
        if scope == "game" and status not in (
            "not-started",
            "partial",
            "implemented",
            "partial-verified",
            "verified",
        ):
            fail(f"{address}: invalid game status {status!r}")
        if scope == "middleware" and status not in (
            "not-started",
            "partial",
            "partial-verified",
            "replacement",
            "verified",
        ):
            fail(f"{address}: invalid middleware status {status!r}")

        if status in EVIDENCE:
            if not row["rust_path"]:
                fail(f"{address}: {status} needs a rust_path")
            if not row["test"]:
                fail(f"{address}: {status} needs a test")

            rust_path = root / row["rust_path"]

            if not rust_path.exists():
                fail(f"{address}: rust_path does not exist: {row['rust_path']}")

            test_path = row["test"].split("::", 1)[0].split("#", 1)[0]
            looks_like_path = "/" in test_path or test_path.endswith(
                (".rs", ".json", ".toml", ".py")
            )

            if looks_like_path and not (root / test_path).exists():
                fail(f"{address}: test path does not exist: {test_path}")
        else:
            if row["rust_path"] or row["test"]:
                fail(f"{address}: {status} must not have a rust_path or test")

        if (
            status in ("excluded", "triage", "partial", "partial-verified")
            and not row["note"]
        ):
            fail(f"{address}: {status} needs a note")

    validate_confirmations(root, rows)

    units = {row["unit"] for row in rows}

    if len(units) != pin["manifest"]["unique_units"]:
        fail(
            f"ledger has {len(units)} unique units, "
            f"pin says {pin['manifest']['unique_units']}"
        )

    scopes, statuses = count_rows(rows)
    expected_scopes = baseline["scopes"]
    expected_statuses = baseline["statuses"]

    if scopes != expected_scopes:
        fail(f"scope counts {scopes} do not match baseline {expected_scopes}")
    if statuses != expected_statuses:
        fail(f"status counts {statuses} do not match baseline {expected_statuses}")

    expected_meta = baseline["meta"]

    if expected_meta["total"] != len(rows):
        fail("baseline total does not match the ledger")
    if expected_meta["units"] != pin["manifest"]["units"]:
        fail("baseline units do not match the pin")
    if expected_meta["unique_units"] != pin["manifest"]["unique_units"]:
        fail("baseline unique_units do not match the pin")
    if expected_meta["duplicate_addresses"] != pin["manifest"]["duplicate_addresses"]:
        fail("baseline duplicates do not match the pin")

    print(f"ledger check: {len(rows)} functions, {len(units)} units")
    print("scopes: " + ", ".join(f"{key}={value}" for key, value in scopes.items()))
    print("statuses: " + ", ".join(f"{key}={value}" for key, value in statuses.items()))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=str(ROOT), help="repository root")
    sub = parser.add_subparsers(dest="command", required=True)

    generate_parser = sub.add_parser("generate", help="regenerate parity/ledger.tsv")
    generate_parser.add_argument("--reference", help="pinned reference checkout")
    generate_parser.add_argument(
        "--unit-map", help="write the local unit id to source path map here"
    )
    generate_parser.set_defaults(func=generate)

    baseline_parser = sub.add_parser("baseline", help="rewrite parity/baseline.toml")
    baseline_parser.set_defaults(func=baseline)

    check_parser = sub.add_parser("check", help="validate the ledger against the pin")
    check_parser.set_defaults(func=check)

    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
