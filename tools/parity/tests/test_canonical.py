"""Canonical dump tests."""

from __future__ import annotations

import struct
import unittest
from pathlib import Path

from tools.parity.canonical import CanonicalError, read, read_independent


def sub(signature: bytes, data: bytes) -> bytes:
    return signature + struct.pack("<H", len(data)) + data


def record(signature: bytes, flags: int, form_id: int, data: bytes) -> bytes:
    header = bytearray(24)
    header[:4] = signature
    struct.pack_into("<I", header, 4, len(data))
    struct.pack_into("<I", header, 8, flags)
    struct.pack_into("<I", header, 12, form_id)
    struct.pack_into("<H", header, 20, 15)
    return bytes(header) + data


def group(kind: int, label: bytes, children: bytes) -> bytes:
    header = bytearray(24)
    header[:4] = b"GRUP"
    struct.pack_into("<I", header, 4, 24 + len(children))
    header[8:12] = label
    struct.pack_into("<i", header, 12, kind)
    return bytes(header) + children


def plugin() -> bytes:
    header_data = sub(b"HEDR", struct.pack("<fII", 1.34, 0, 0))
    header_data += sub(b"MAST", b"FalloutNV.esm\0")
    header = record(b"TES4", 0, 0, header_data)
    weapon = record(
        b"WEAP",
        0,
        0x100,
        sub(b"EDID", b"WeapNV9mmPistol\0")
        + sub(b"DATA", b"\x01\x02\x03\x04")
        + sub(b"ZZZZ", b"unknown"),
    )
    return header + group(0, b"WEAP", weapon)


class CanonicalTests(unittest.TestCase):
    def test_dump_order(self) -> None:
        dump = read(plugin())
        self.assertEqual(len(dump.groups), 1)
        self.assertEqual(len(dump.records), 2)
        self.assertEqual(dump.records[0].signature, b"TES4")
        self.assertEqual(dump.records[1].signature, b"WEAP")
        self.assertEqual(dump.records[1].form_id, 0x100)
        self.assertEqual(dump.records[1].group, 0)
        self.assertEqual(len(dump.records[1].subrecords), 3)

    def test_independent_reader_agrees(self) -> None:
        self.assertEqual(read(plugin()), read_independent(plugin()))

    def test_one_byte_change_changes_digest(self) -> None:
        data = bytearray(plugin())
        digest = read(data).digest()
        data[-1] ^= 0xFF
        self.assertNotEqual(digest, read(data).digest())

    def test_truncated_is_rejected(self) -> None:
        with self.assertRaises(CanonicalError):
            read(plugin()[:20])

    def test_unknown_subrecords_are_counted(self) -> None:
        dump = read(plugin())
        self.assertEqual(dump.subrecord_signature_counts()[b"ZZZZ"], 1)


if __name__ == "__main__":
    unittest.main()
