#!/usr/bin/env python3
"""Canonical structural dump of a Fallout: New Vegas plugin.

The dump records groups, records, header fields, stored-body hashes and
subrecords in file order. It is a parity tool, not part of the game.

Usage:
    python3 -m tools.parity.canonical FalloutNV.esm
"""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
import zlib
from dataclasses import dataclass, field
from pathlib import Path
from typing import Iterable

HEADER_SIZE = 24
COMPRESSED = 0x0004_0000
EXTENDED = b"XXXX"
MAX_DEPTH = 32


class CanonicalError(ValueError):
    """A plugin could not be dumped canonically."""


@dataclass(frozen=True)
class SubrecordDump:
    """One subrecord in file order."""

    signature: bytes
    size: int
    sha256: str


@dataclass(frozen=True)
class RecordDump:
    """One record and its header fields."""

    signature: bytes
    form_id: int
    flags: int
    revision: int
    form_version: int
    unknown: int
    data_size: int
    data_sha256: str
    group: int | None
    subrecords: tuple[SubrecordDump, ...]


@dataclass(frozen=True)
class GroupDump:
    """One group header."""

    label: bytes
    kind: int
    size: int
    depth: int
    parent: int | None


@dataclass
class CanonicalDump:
    """Groups and records in file order."""

    groups: list[GroupDump] = field(default_factory=list)
    records: list[RecordDump] = field(default_factory=list)

    def signature_counts(self) -> dict[bytes, int]:
        """Counts records by signature, including TES4."""
        counts: dict[bytes, int] = {}
        for record in self.records:
            counts[record.signature] = counts.get(record.signature, 0) + 1
        return counts

    def subrecord_signature_counts(self) -> dict[bytes, int]:
        """Counts subrecords by signature."""
        counts: dict[bytes, int] = {}
        for record in self.records:
            for subrecord in record.subrecords:
                counts[subrecord.signature] = counts.get(subrecord.signature, 0) + 1
        return counts

    def digest(self) -> str:
        """Returns a stable digest of the dump."""
        payload = json.dumps(
            {
                "groups": [
                    {
                        "label": group.label.hex(),
                        "kind": group.kind,
                        "size": group.size,
                        "depth": group.depth,
                        "parent": group.parent,
                    }
                    for group in self.groups
                ],
                "records": [
                    {
                        "signature": record.signature.hex(),
                        "form_id": record.form_id,
                        "flags": record.flags,
                        "revision": record.revision,
                        "form_version": record.form_version,
                        "unknown": record.unknown,
                        "data_size": record.data_size,
                        "data_sha256": record.data_sha256,
                        "group": record.group,
                        "subrecords": [
                            {
                                "signature": subrecord.signature.hex(),
                                "size": subrecord.size,
                                "sha256": subrecord.sha256,
                            }
                            for subrecord in record.subrecords
                        ],
                    }
                    for record in self.records
                ],
            },
            sort_keys=True,
            separators=(",", ":"),
        ).encode()
        return "sha256:" + hashlib.sha256(payload).hexdigest()


def read(data: bytes) -> CanonicalDump:
    """Reads a plugin recursively."""
    dump = CanonicalDump()
    _read_range(data, 0, len(data), None, 0, dump)
    return dump


def _read_range(
    data: bytes,
    start: int,
    end: int,
    parent: int | None,
    depth: int,
    dump: CanonicalDump,
) -> None:
    offset = start
    while offset < end:
        signature = _bytes(data, offset, 4)
        if signature == b"GRUP":
            offset = _read_group(data, offset, end, parent, depth, dump)
        else:
            offset = _read_record(data, offset, end, parent, dump)


def _read_group(
    data: bytes,
    offset: int,
    parent_end: int,
    parent: int | None,
    depth: int,
    dump: CanonicalDump,
) -> int:
    if depth >= MAX_DEPTH:
        raise CanonicalError(f"group nesting exceeds {MAX_DEPTH} at {offset}")
    size = _u32(data, offset + 4)
    if size < HEADER_SIZE:
        raise CanonicalError(f"group at {offset} is too small")
    end = offset + size
    if end > parent_end:
        raise CanonicalError(f"group at {offset} overruns its parent")
    label = _bytes(data, offset + 8, 4)
    kind = _i32(data, offset + 12)
    index = len(dump.groups)
    dump.groups.append(GroupDump(label, kind, size, depth, parent))
    _read_range(data, offset + HEADER_SIZE, end, index, depth + 1, dump)
    return end


def _read_record(
    data: bytes,
    offset: int,
    parent_end: int,
    parent: int | None,
    dump: CanonicalDump,
) -> int:
    size = _u32(data, offset + 4)
    data_offset = offset + HEADER_SIZE
    end = data_offset + size
    if end > parent_end:
        raise CanonicalError(f"record at {offset} overruns its parent")
    signature = _bytes(data, offset, 4)
    flags = _u32(data, offset + 8)
    stored = data[data_offset:end]
    body = _decompress(stored, offset) if flags & COMPRESSED else stored
    dump.records.append(
        RecordDump(
            signature=signature,
            form_id=_u32(data, offset + 12),
            flags=flags,
            revision=_u32(data, offset + 16),
            form_version=_u16(data, offset + 20),
            unknown=_u16(data, offset + 22),
            data_size=size,
            data_sha256=_sha256(stored),
            group=parent,
            subrecords=tuple(_read_subrecords(body)),
        )
    )
    return end


def _read_subrecords(data: bytes) -> Iterable[SubrecordDump]:
    offset = 0
    while offset + 6 <= len(data):
        signature = _bytes(data, offset, 4)
        size = _u16(data, offset + 4)
        data_offset = offset + 6
        if signature == EXTENDED and size == 4:
            size = _u32(data, offset + 6)
            data_offset = offset + 16
            signature = _bytes(data, offset + 10, 4)
        end = data_offset + size
        if end > len(data):
            raise CanonicalError(f"subrecord at {offset} overruns its record")
        yield SubrecordDump(signature, size, _sha256(data[data_offset:end]))
        offset = end


def _decompress(stored: bytes, offset: int) -> bytes:
    if len(stored) < 4:
        raise CanonicalError(f"compressed record at {offset} is too short")
    expected = struct.unpack_from("<I", stored)[0]
    try:
        output = zlib.decompress(stored[4:])
    except zlib.error:
        # Some shipped records carry a zlib header but no Adler-32 trailer.
        try:
            output = zlib.decompress(stored[6:], -15)
        except zlib.error as error:
            raise CanonicalError(f"compressed record at {offset} is invalid") from error
    if len(output) != expected:
        raise CanonicalError(f"compressed record at {offset} has the wrong size")
    return output


def _sha256(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def _bytes(data: bytes, offset: int, count: int) -> bytes:
    end = offset + count
    if end > len(data):
        raise CanonicalError(f"truncated at {offset}")
    return data[offset:end]


def _u16(data: bytes, offset: int) -> int:
    return struct.unpack_from("<H", _bytes(data, offset, 2))[0]


def _u32(data: bytes, offset: int) -> int:
    return struct.unpack_from("<I", _bytes(data, offset, 4))[0]


def _i32(data: bytes, offset: int) -> int:
    return struct.unpack_from("<i", _bytes(data, offset, 4))[0]


def read_independent(data: bytes) -> CanonicalDump:
    """Reads the same dump with an explicit stack and a separate loop."""
    dump = CanonicalDump()
    stack: list[tuple[int, int, int | None, int]] = [(0, len(data), None, 0)]
    while stack:
        offset, end, parent, depth = stack.pop()
        while offset < end:
            signature = _bytes(data, offset, 4)
            if signature != b"GRUP":
                offset = _read_record_independent(data, offset, end, parent, dump)
                continue
            if depth >= MAX_DEPTH:
                raise CanonicalError(f"group nesting exceeds {MAX_DEPTH} at {offset}")
            size = _u32(data, offset + 4)
            if size < HEADER_SIZE or offset + size > end:
                raise CanonicalError(f"invalid group at {offset}")
            index = len(dump.groups)
            dump.groups.append(
                GroupDump(
                    _bytes(data, offset + 8, 4),
                    _i32(data, offset + 12),
                    size,
                    depth,
                    parent,
                )
            )
            stack.append((offset + size, end, parent, depth))
            offset += HEADER_SIZE
            end = offset + size - HEADER_SIZE
            parent = index
            depth += 1
    return dump


def _read_record_independent(
    data: bytes,
    offset: int,
    parent_end: int,
    parent: int | None,
    dump: CanonicalDump,
) -> int:
    size = _u32(data, offset + 4)
    end = offset + HEADER_SIZE + size
    if end > parent_end:
        raise CanonicalError(f"record at {offset} overruns its parent")
    flags = _u32(data, offset + 8)
    stored = data[offset + HEADER_SIZE : end]
    body = _decompress(stored, offset) if flags & COMPRESSED else stored
    dump.records.append(
        RecordDump(
            _bytes(data, offset, 4),
            _u32(data, offset + 12),
            flags,
            _u32(data, offset + 16),
            _u16(data, offset + 20),
            _u16(data, offset + 22),
            size,
            _sha256(stored),
            parent,
            tuple(_read_subrecords(body)),
        )
    )
    return end


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plugin", type=Path, help="plugin file")
    args = parser.parse_args()
    try:
        dump = read(args.plugin.read_bytes())
    except (OSError, CanonicalError) as error:
        print(f"{args.plugin.name}: {error}", file=sys.stderr)
        return 1
    print(
        json.dumps(
            {
                "plugin": args.plugin.name,
                "digest": dump.digest(),
                "records": len(dump.records),
                "groups": len(dump.groups),
                "signatures": len(dump.signature_counts()),
                "subrecord_signatures": len(dump.subrecord_signature_counts()),
            },
            indent=2,
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
