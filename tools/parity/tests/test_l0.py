"""L0 comparison tests."""

from __future__ import annotations

import struct
import unittest

from tools.parity.l0 import L0Error, L0Input, compare_l0, run_l0_scenario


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


def input(name: str, data: bytes) -> L0Input:
    return L0Input(name, data)


class L0Tests(unittest.TestCase):
    def test_identical_passes(self) -> None:
        report = compare_l0([input("test.esm", plugin())], [input("test.esm", plugin())])
        self.assertEqual(report.plugins, 1)
        self.assertEqual(report.records, 1)
        self.assertEqual(report.signatures, 1)

    def test_mutation_fails(self) -> None:
        data = bytearray(plugin())
        data[-1] ^= 0xFF
        with self.assertRaises(L0Error):
            compare_l0([input("test.esm", plugin())], [input("test.esm", bytes(data))])

    def test_counts_differ(self) -> None:
        with self.assertRaises(L0Error):
            compare_l0([input("a.esm", plugin())], [])

    def test_scenario_policy(self) -> None:
        scenario = {
            "schema": "openfnv.parity.scenario/1",
            "layer": "L0",
            "oracle": "runtime",
            "determinism": "exact",
            "negative_control": {"mutate": "one byte"},
        }
        run_l0_scenario(scenario, [input("test.esm", plugin())], [input("test.esm", plugin())])
        with self.assertRaises(L0Error):
            run_l0_scenario(
                {**scenario, "oracle": "hypothesis"},
                [input("test.esm", plugin())],
                [input("test.esm", plugin())],
            )


if __name__ == "__main__":
    unittest.main()
