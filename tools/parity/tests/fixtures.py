"""Synthetic plugin fixtures for the Python tool tests."""

from __future__ import annotations

import struct


def sub(signature: bytes, data: bytes) -> bytes:
    return signature + struct.pack("<H", len(data)) + data


def record(signature: bytes, form_id: int, data: bytes) -> bytes:
    return signature + struct.pack("<III", len(data), 0, form_id) + b"\0" * 8 + data


def group(label: bytes, children: bytes) -> bytes:
    return (
        b"GRUP"
        + struct.pack("<I", 24 + len(children))
        + label
        + struct.pack("<iHH", 0, 0, 0)
        + b"\0" * 4
        + children
    )


def plugin() -> bytes:
    header = record(b"TES4", 0, sub(b"HEDR", struct.pack("<fII", 1.34, 0, 0)))
    weapon = record(b"WEAP", 0x100, sub(b"EDID", b"test\0"))
    return header + group(b"WEAP", weapon)
