"""Bounded structural coverage without storing a full dump."""

from __future__ import annotations

from dataclasses import dataclass

from .canonical import (
    COMPRESSED,
    EXTENDED,
    HEADER_SIZE,
    MAX_DEPTH,
    CanonicalError,
    _bytes,
    _decompress,
    _i32,
    _u16,
    _u32,
)


@dataclass(frozen=True)
class Coverage:
    """Counts from a bounded walk."""

    records: int
    groups: int
    signatures: set[bytes]
    subrecords: int
    subrecord_signatures: set[bytes]


def coverage(data: bytes) -> Coverage:
    """Walks a plugin and counts structure without retaining records."""
    records = 0
    groups = 0
    signatures: set[bytes] = set()
    subrecords = 0
    subrecord_signatures: set[bytes] = set()
    stack: list[tuple[int, int, int]] = [(0, len(data), 0)]
    while stack:
        offset, end, depth = stack.pop()
        while offset < end:
            signature = _bytes(data, offset, 4)
            if signature != b"GRUP":
                size = _u32(data, offset + 4)
                data_offset = offset + HEADER_SIZE
                record_end = data_offset + size
                if record_end > end:
                    raise CanonicalError(f"record at {offset} overruns its parent")
                flags = _u32(data, offset + 8)
                stored = data[data_offset:record_end]
                body = _decompress(stored, offset) if flags & COMPRESSED else stored
                records += 1
                signatures.add(signature)
                try:
                    found, found_signatures = _count_subrecords(body)
                except CanonicalError as error:
                    raise CanonicalError(
                        f"record {signature!r} at {offset}: {error}"
                    ) from error
                subrecords += found
                subrecord_signatures.update(found_signatures)
                offset = record_end
                continue
            if depth >= MAX_DEPTH:
                raise CanonicalError(f"group nesting exceeds {MAX_DEPTH} at {offset}")
            size = _u32(data, offset + 4)
            if size < HEADER_SIZE or offset + size > end:
                raise CanonicalError(f"invalid group at {offset}")
            groups += 1
            # The group's children end at offset + size; the outer range resumes there.
            stack.append((offset + size, end, depth))
            offset += HEADER_SIZE
            end = offset + size - HEADER_SIZE
            depth += 1
    return Coverage(records, groups, signatures, subrecords, subrecord_signatures)


def _count_subrecords(data: bytes) -> tuple[int, set[bytes]]:
    count = 0
    signatures: set[bytes] = set()
    offset = 0
    while offset + 6 <= len(data):
        signature = _bytes(data, offset, 4)
        size = _u16(data, offset + 4)
        data_offset = offset + 6
        if signature == EXTENDED and size == 4:
            size = _u32(data, offset + 6)
            data_offset = offset + 12
            signature = _bytes(data, offset + 10, 4)
        end = data_offset + size
        if end > len(data):
            raise CanonicalError(f"subrecord at {offset} overruns its record")
        count += 1
        signatures.add(signature)
        offset = end
    return count, signatures
