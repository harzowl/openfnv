"""Content fingerprints over named files."""

from __future__ import annotations

import hashlib
from collections.abc import Iterable
from pathlib import Path

CHUNK = 64 * 1024


def sha256_bytes(data: bytes) -> str:
    """Hashes bytes as ``sha256:<hex>``."""
    return "sha256:" + hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    """Hashes a file without loading it whole."""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while chunk := handle.read(CHUNK):
            digest.update(chunk)
    return "sha256:" + digest.hexdigest()


def content_fingerprint(entries: Iterable[tuple[str, str]]) -> str:
    """Builds a deterministic fingerprint over named content hashes."""
    digest = hashlib.sha256()
    for name, value in sorted(entries):
        encoded = name.encode()
        digest.update(len(encoded).to_bytes(8, "little"))
        digest.update(encoded)
        encoded = value.encode()
        digest.update(len(encoded).to_bytes(8, "little"))
        digest.update(encoded)
    return "sha256:" + digest.hexdigest()
