"""CLI tests."""

from __future__ import annotations

import tempfile
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path

from tools.parity.cli import main
from fixtures import plugin


class CliTests(unittest.TestCase):
    def test_matching_sets_pass(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            Path(candidate, "test.esm").write_bytes(plugin())
            with redirect_stdout(StringIO()):
                self.assertEqual(
                    main(["l0", "--oracle", oracle, "--candidate", candidate]), 0
                )

    def test_mutation_fails(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            data = bytearray(plugin())
            data[-1] ^= 0xFF
            Path(candidate, "test.esm").write_bytes(data)
            with redirect_stdout(StringIO()):
                self.assertEqual(
                    main(["l0", "--oracle", oracle, "--candidate", candidate]), 1
                )

    def test_negative_control_rejects_a_mutation(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            Path(candidate, "test.esm").write_bytes(plugin())
            with redirect_stdout(StringIO()):
                self.assertEqual(
                    main(
                        [
                            "l0",
                            "--oracle",
                            oracle,
                            "--candidate",
                            candidate,
                            "--negative-control",
                        ]
                    ),
                    0,
                )


if __name__ == "__main__":
    unittest.main()
