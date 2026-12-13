import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import guard


class GuardTest(unittest.TestCase):
    def setUp(self) -> None:
        self._temp = tempfile.TemporaryDirectory()
        self.root = Path(self._temp.name)
        (self.root / "parity").mkdir()
        (self.root / "parity/ledger.tsv").write_text(
            "\n".join(
                [
                    "\t".join(
                        [
                            "address",
                            "unit",
                            "area",
                            "scope",
                            "status",
                            "rust_path",
                            "test",
                            "note",
                        ]
                    ),
                    "\t".join(
                        [
                            "0x00401000",
                            "000000000001",
                            "fallout",
                            "game",
                            "partial",
                            "crates/game/src/session.rs",
                            "tests::look",
                            "part",
                        ]
                    ),
                    "\t".join(
                        [
                            "0x00402000",
                            "000000000001",
                            "fallout",
                            "game",
                            "not-started",
                            "",
                            "",
                            "",
                        ]
                    ),
                ]
            )
            + "\n"
        )

    def tearDown(self) -> None:
        self._temp.cleanup()

    def test_covered_paths_reads_only_covered_rows(self) -> None:
        self.assertEqual(
            guard.covered_paths(self.root),
            {"crates/game/src/session.rs"},
        )

    def test_parity_trailer_is_recognized(self) -> None:
        self.assertTrue(guard.has_parity_trailer("feat: x\n\nParity: reviewed\n"))
        self.assertFalse(guard.has_parity_trailer("feat: x\n"))

    def test_touching_a_covered_file_needs_a_decision(self) -> None:
        touched = guard.needs_decision(
            {"crates/game/src/session.rs"},
            {"crates/game/src/session.rs"},
            False,
            "feat: x\n",
        )

        self.assertEqual(touched, ["crates/game/src/session.rs"])

    def test_a_ledger_update_or_trailer_satisfies_the_guard(self) -> None:
        covered = {"crates/game/src/session.rs"}
        staged = {"crates/game/src/session.rs"}

        self.assertEqual(guard.needs_decision(staged, covered, True, "feat: x\n"), [])
        self.assertEqual(
            guard.needs_decision(
                staged, covered, False, "feat: x\n\nParity: reviewed\n"
            ),
            [],
        )

    def test_unrelated_files_need_no_decision(self) -> None:
        self.assertEqual(
            guard.needs_decision(
                {"crates/other/src/lib.rs"},
                {"crates/game/src/session.rs"},
                False,
                "feat: x\n",
            ),
            [],
        )


if __name__ == "__main__":
    unittest.main()
