"""Fingerprint tests."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from tools.parity.fingerprint import content_fingerprint, sha256_bytes, sha256_file


class FingerprintTests(unittest.TestCase):
    def test_order_independent(self) -> None:
        first = ("a.esm", sha256_bytes(b"a"))
        second = ("b.bsa", sha256_bytes(b"b"))
        self.assertEqual(
            content_fingerprint([first, second]),
            content_fingerprint([second, first]),
        )

    def test_change_changes_digest(self) -> None:
        self.assertNotEqual(
            content_fingerprint([("a.esm", sha256_bytes(b"a"))]),
            content_fingerprint([("a.esm", sha256_bytes(b"b"))]),
        )

    def test_file_matches_bytes(self) -> None:
        with tempfile.NamedTemporaryFile() as handle:
            handle.write(b"content")
            handle.flush()
            self.assertEqual(sha256_file(Path(handle.name)), sha256_bytes(b"content"))


if __name__ == "__main__":
    unittest.main()
