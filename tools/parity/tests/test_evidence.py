"""Evidence store tests."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from tools.parity.evidence import EvidenceError, EvidenceFile, EvidenceStore

def manifest() -> dict:
    return {
        "schema": "openfnv.parity.manifest/1",
        "scenario": "fnv/base/l0",
        "scenario_hash": "sha256:" + "a" * 64,
        "side": "candidate",
        "oracle_class": "runtime",
        "build": {"name": "OpenFNV", "version": "0.1.0", "sha256": "sha256:" + "b" * 64},
        "plugins": [{"name": "FalloutNV.esm", "sha256": "sha256:" + "c" * 64}],
        "settings_hash": "sha256:" + "d" * 64,
        "environment": {},
        "capture": {"tool": "test", "version": "1", "mode": "clean"},
        "inputs_hash": "sha256:" + "e" * 64,
        "started_utc": "2026-12-10T00:00:00Z",
        "finished_utc": "2026-12-10T00:00:01Z",
        "result": "pass",
        "metrics": {},
        "files": [],
    }



class EvidenceTests(unittest.TestCase):
    def test_public_run_is_deterministic(self) -> None:
        with tempfile.TemporaryDirectory() as public, tempfile.TemporaryDirectory() as private:
            store = EvidenceStore(Path(public), Path(private))
            files = [EvidenceFile("state/0001.json", b"{}")]
            first = store.write_run("run-1", manifest(), files)
            first_manifest = (first.run_dir / "manifest.json").read_bytes()
            second = store.write_run("run-1", manifest(), files)
            self.assertEqual(first_manifest, (second.run_dir / "manifest.json").read_bytes())
            self.assertNotIn(public, first_manifest.decode())

    def test_absolute_path_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as root:
            store = EvidenceStore(Path(root))
            with self.assertRaises(EvidenceError):
                store.write_run("run-1", manifest(), [EvidenceFile("/tmp/leak", b"x")])

    def test_private_file_goes_to_private_root(self) -> None:
        with tempfile.TemporaryDirectory() as public, tempfile.TemporaryDirectory() as private:
            store = EvidenceStore(Path(public), Path(private))
            record = store.write_run(
                "run-1",
                manifest(),
                [
                    EvidenceFile("state/0001.json", b"{}"),
                    EvidenceFile("audio/0001.wav", b"riff", private=True),
                ],
            )
            self.assertEqual(len(record.private_hashes), 1)
            self.assertTrue(
                (Path(private) / "fnv/base/l0/candidate/run-1/audio/0001.wav").is_file()
            )


if __name__ == "__main__":
    unittest.main()
