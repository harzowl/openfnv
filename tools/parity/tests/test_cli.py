"""CLI tests."""

from __future__ import annotations

import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path

from tools.parity.cli import main
from fixtures import plugin


def run(*args: str) -> tuple[int, str, str]:
    """Runs the CLI with both streams captured."""
    stdout = StringIO()
    stderr = StringIO()
    with redirect_stdout(stdout), redirect_stderr(stderr):
        code = main(list(args))
    return code, stdout.getvalue(), stderr.getvalue()


class CliTests(unittest.TestCase):
    def test_matching_sets_pass(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            Path(candidate, "test.esm").write_bytes(plugin())
            code, _, stderr = run("l0", "--oracle", oracle, "--candidate", candidate)

            self.assertEqual(code, 0)
            self.assertEqual(stderr, "")

    def test_mutation_fails(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            data = bytearray(plugin())
            data[-1] ^= 0xFF
            Path(candidate, "test.esm").write_bytes(data)
            code, _, stderr = run("l0", "--oracle", oracle, "--candidate", candidate)

            self.assertEqual(code, 1)
            self.assertIn("plugin test.esm differs", stderr)

    def test_negative_control_rejects_a_mutation(self) -> None:
        with tempfile.TemporaryDirectory() as oracle, tempfile.TemporaryDirectory() as candidate:
            Path(oracle, "test.esm").write_bytes(plugin())
            Path(candidate, "test.esm").write_bytes(plugin())
            code, _, stderr = run(
                "l0",
                "--oracle",
                oracle,
                "--candidate",
                candidate,
                "--negative-control",
            )

            self.assertEqual(code, 0)
            self.assertIn("negative control rejected", stderr)


if __name__ == "__main__":
    unittest.main()
