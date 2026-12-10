"""Deterministic evidence storage."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

from .fingerprint import sha256_bytes
from .schemas import SchemaError, validate_manifest


class EvidenceError(ValueError):
    """A run record could not be written."""


@dataclass(frozen=True)
class EvidenceFile:
    """One file to store for a run."""

    path: str
    data: bytes
    private: bool = False


@dataclass(frozen=True)
class RunRecord:
    """A written run record."""

    run_dir: Path
    manifest: dict
    private_hashes: tuple[dict[str, str], ...]


class EvidenceStore:
    """Public and optional private evidence roots."""

    def __init__(self, root: Path, private_root: Path | None = None) -> None:
        self.root = root
        self.private_root = private_root

    def write_run(
        self, run_id: str, manifest: dict, files: list[EvidenceFile]
    ) -> RunRecord:
        """Writes one run under ``<root>/<scenario>/<side>/<run_id>``."""
        try:
            validate_manifest(manifest)
        except SchemaError as error:
            raise EvidenceError(str(error)) from error
        _segment("run_id", run_id)
        _relative("scenario", manifest["scenario"])
        side = manifest["side"]
        run_dir = self.root / manifest["scenario"] / side / run_id
        private_dir = (
            self.private_root / manifest["scenario"] / side / run_id
            if self.private_root
            else None
        )
        public: list[dict[str, str]] = []
        private: list[dict[str, str]] = []
        for item in files:
            _relative("files.path", item.path)
            if item.private:
                if private_dir is None:
                    raise EvidenceError("private evidence root is not configured")
                _write(private_dir / item.path, item.data)
                private.append({"path": item.path, "sha256": sha256_bytes(item.data)})
            else:
                _write(run_dir / item.path, item.data)
                public.append({"path": item.path, "sha256": sha256_bytes(item.data)})
        public.sort(key=lambda item: item["path"])
        private.sort(key=lambda item: item["path"])
        manifest = {**manifest, "files": public}
        manifest_bytes = json.dumps(manifest, indent=2, sort_keys=True).encode()
        _write(run_dir / "manifest.json", manifest_bytes)
        lines = [f"{item['sha256']}  {item['path']}" for item in public]
        lines.append(f"{sha256_bytes(manifest_bytes)}  manifest.json")
        _write(run_dir / "hashes.sha256", "\n".join(lines).encode())
        if private:
            _write(
                run_dir / "private-hashes.sha256",
                "\n".join(f"{item['sha256']}  {item['path']}" for item in private).encode(),
            )
        return RunRecord(run_dir, manifest, tuple(private))


def _write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def _segment(field: str, value: str) -> None:
    if not value or value in {".", ".."} or any(char in value for char in ("/", "\\", ":")):
        raise EvidenceError(f"invalid path segment in {field}")


def _relative(field: str, value: str) -> None:
    if (
        not value
        or value.startswith(("/", "\\"))
        or ":" in value
        or any(part == ".." for part in value.replace("\\", "/").split("/"))
    ):
        raise EvidenceError(f"invalid relative path in {field}: {value}")
