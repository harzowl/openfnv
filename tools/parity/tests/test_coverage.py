"""Coverage tests."""

from __future__ import annotations

import unittest

from tools.parity.canonical import CanonicalError
from tools.parity.coverage import coverage

from fixtures import plugin


class CoverageTests(unittest.TestCase):
    def test_counts_structure(self) -> None:
        result = coverage(plugin())
        self.assertEqual(result.groups, 1)
        self.assertEqual(result.records, 2)
        self.assertIn(b"TES4", result.signatures)
        self.assertIn(b"WEAP", result.signatures)
        self.assertGreaterEqual(result.subrecords, 2)

    def test_truncated_is_rejected(self) -> None:
        with self.assertRaises(CanonicalError):
            coverage(plugin()[:20])


if __name__ == "__main__":
    unittest.main()
