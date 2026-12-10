//! Content fingerprint tests.

use std::fs;

use openfnv_parity::{FingerprintEntry, content_fingerprint, sha256_bytes, sha256_file};
use tempfile::NamedTempFile;

#[test]
fn a_fingerprint_is_order_independent() {
    let first = FingerprintEntry {
        name: "a.esm".to_string(),
        sha256: sha256_bytes(b"a"),
    };
    let second = FingerprintEntry {
        name: "b.bsa".to_string(),
        sha256: sha256_bytes(b"b"),
    };

    assert_eq!(
        content_fingerprint(&[first.clone(), second.clone()]),
        content_fingerprint(&[second, first])
    );
}

#[test]
fn a_changed_hash_changes_the_fingerprint() {
    let original = FingerprintEntry {
        name: "a.esm".to_string(),
        sha256: sha256_bytes(b"a"),
    };
    let changed = FingerprintEntry {
        name: "a.esm".to_string(),
        sha256: sha256_bytes(b"b"),
    };

    assert_ne!(
        content_fingerprint(&[original]),
        content_fingerprint(&[changed])
    );
}

#[test]
fn file_hashing_matches_byte_hashing() {
    let file = NamedTempFile::new().expect("temporary file");
    fs::write(file.path(), b"content").expect("write");
    let hashed = sha256_file(file.path()).expect("hash file");

    assert_eq!(hashed, sha256_bytes(b"content"));
}
