import argparse
import io
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import ledger


class LedgerCheckTest(unittest.TestCase):
    def setUp(self) -> None:
        self._temp = tempfile.TemporaryDirectory()
        self.root = Path(self._temp.name)
        (self.root / "parity").mkdir()
        (self.root / "README.md").write_text("present\n")
        (self.root / "tests").mkdir()
        (self.root / "tests/example.py").write_text("def test_ok():\n    pass\n")
        self.write_pin()
        self.write_baseline(not_started=1)

    def tearDown(self) -> None:
        self._temp.cleanup()

    def write_pin(self) -> None:
        (self.root / "parity/pin.toml").write_text(
            """[reference]
repository = "momusdigital/fnv_decomp"
commit = "test"
manifest_sha256 = "test"

[manifest]
units = 1
unique_units = 1
unique_functions = 1
duplicate_addresses = 0
"""
        )

    def write_baseline(
        self,
        not_started: int = 0,
        partial: int = 0,
        implemented: int = 0,
        partial_verified: int = 0,
        verified: int = 0,
        replacement: int = 0,
        excluded: int = 0,
        triage: int = 0,
        game: int = 1,
        middleware: int = 0,
    ) -> None:
        (self.root / "parity/baseline.toml").write_text(
            f"""[meta]
total = 1
units = 1
unique_units = 1
duplicate_addresses = 0

[scopes]
game = {game}
middleware = {middleware}
generated = 0
staging = 0
unmapped = 0

[statuses]
not-started = {not_started}
partial = {partial}
implemented = {implemented}
partial-verified = {partial_verified}
verified = {verified}
replacement = {replacement}
excluded = {excluded}
triage = {triage}
"""
        )

    def write_ledger(
        self,
        status: str = "not-started",
        rust_path: str = "",
        test: str = "",
        note: str = "",
        scope: str = "game",
        address: str = "0x00401000",
        extra_row: str = "",
    ) -> None:
        row = "\t".join(
            [
                address,
                "000000000001",
                "fallout",
                scope,
                status,
                rust_path,
                test,
                note,
            ]
        )
        (self.root / "parity/ledger.tsv").write_text(
            "\n".join(
                [
                    "# OpenFNV parity ledger",
                    "# reference=momusdigital/fnv_decomp",
                    "# commit=test",
                    "# manifest_sha256=test",
                    "# units=1",
                    "# unique_units=1",
                    "# functions=1",
                    "# duplicates=0",
                    "\t".join(ledger.HEADER),
                    row,
                ]
                + ([extra_row] if extra_row else [])
            )
            + "\n"
        )

    def write_confirmations(
        self,
        address: str = "0x00401000",
        scope: str = "full",
        extra: str = "",
    ) -> None:
        (self.root / "parity/confirmations.toml").write_text(
            f"""[address."{address}"]
by = "harzo"
date = "2026-12-13"
scope = "{scope}"
evidence = "issue #1 comment"
{extra}"""
        )

    def check(self) -> None:
        args = argparse.Namespace(root=str(self.root))

        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            ledger.check(args)

    def assert_check_fails(self) -> None:
        args = argparse.Namespace(root=str(self.root))

        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit):
                ledger.check(args)

    def test_not_started_row_passes(self) -> None:
        self.write_ledger()
        self.check()

    def test_partial_row_with_evidence_and_note_passes(self) -> None:
        self.write_baseline(partial=1)
        self.write_ledger(
            status="partial",
            rust_path="README.md",
            test="tests/example.py::test_ok",
            note="first-person path only",
        )
        self.check()

    def test_partial_row_without_note_fails(self) -> None:
        self.write_baseline(partial=1)
        self.write_ledger(
            status="partial",
            rust_path="README.md",
            test="tests/example.py::test_ok",
        )
        self.assert_check_fails()

    def test_partial_row_without_test_fails(self) -> None:
        self.write_baseline(partial=1)
        self.write_ledger(
            status="partial",
            rust_path="README.md",
            note="first-person path only",
        )
        self.assert_check_fails()

    def test_partial_middleware_row_passes(self) -> None:
        self.write_baseline(partial=1, game=0, middleware=1)
        self.write_ledger(
            status="partial",
            rust_path="README.md",
            test="tests/example.py::test_ok",
            note="matrix path only",
            scope="middleware",
        )
        self.check()

    def test_implemented_row_with_existing_test_path_passes(self) -> None:
        self.write_baseline(implemented=1)
        self.write_ledger(
            status="implemented",
            rust_path="README.md",
            test="tests/example.py::test_ok",
        )
        self.check()

    def test_implemented_row_without_test_fails(self) -> None:
        self.write_baseline(implemented=1)
        self.write_ledger(status="implemented", rust_path="README.md")
        self.assert_check_fails()

    def test_implemented_row_with_missing_test_path_fails(self) -> None:
        self.write_baseline(implemented=1)
        self.write_ledger(
            status="implemented",
            rust_path="README.md",
            test="tests/missing.py::test_ok",
        )
        self.assert_check_fails()

    def test_verified_row_requires_confirmation(self) -> None:
        self.write_baseline(verified=1)
        self.write_ledger(
            status="verified",
            rust_path="README.md",
            test="tests/example.py::test_ok",
        )
        self.assert_check_fails()

    def test_verified_row_with_full_confirmation_passes(self) -> None:
        self.write_baseline(verified=1)
        self.write_ledger(
            status="verified",
            rust_path="README.md",
            test="tests/example.py::test_ok",
        )
        self.write_confirmations()
        self.check()

    def test_partial_verified_row_with_partial_confirmation_passes(self) -> None:
        self.write_baseline(partial_verified=1)
        self.write_ledger(
            status="partial-verified",
            rust_path="README.md",
            test="tests/example.py::test_ok",
            note="first half confirmed",
        )
        self.write_confirmations(scope="partial")
        self.check()

    def test_partial_verified_row_needs_partial_confirmation(self) -> None:
        self.write_baseline(partial_verified=1)
        self.write_ledger(
            status="partial-verified",
            rust_path="README.md",
            test="tests/example.py::test_ok",
            note="first half confirmed",
        )
        self.write_confirmations(scope="full")
        self.assert_check_fails()

    def test_confirmation_for_uncovered_row_fails(self) -> None:
        self.write_ledger()
        self.write_confirmations()
        self.assert_check_fails()

    def test_duplicate_address_fails(self) -> None:
        duplicate = "\t".join(
            [
                "0x00401000",
                "000000000001",
                "fallout",
                "game",
                "not-started",
                "",
                "",
                "",
            ]
        )
        self.write_ledger(extra_row=duplicate)
        self.assert_check_fails()

    def test_invalid_scope_fails(self) -> None:
        self.write_ledger(scope="bogus")
        self.assert_check_fails()

    def test_baseline_mismatch_fails(self) -> None:
        self.write_baseline(not_started=1)
        self.write_ledger(
            status="implemented",
            rust_path="README.md",
            test="tests/example.py::test_ok",
        )
        self.assert_check_fails()


if __name__ == "__main__":
    unittest.main()
