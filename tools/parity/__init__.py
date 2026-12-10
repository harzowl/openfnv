"""OpenFNV parity tools.

Pure-standard-library helpers for dataset, evidence and L0 comparisons. They
are development tools, not part of the game binary.
"""

from .canonical import CanonicalDump, CanonicalError, read, read_independent

__all__ = ["CanonicalDump", "CanonicalError", "read", "read_independent"]
