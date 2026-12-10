//! Content fingerprints over named files.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

/// One named content hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintEntry {
    /// Logical file name, not a host path.
    pub name: String,

    /// SHA-256 of the content.
    pub sha256: String,
}

/// Hashes bytes as `sha256:<lowercase hex>`.
#[must_use]
pub fn sha256_bytes(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// Hashes a file without loading it whole.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(format!("sha256:{:x}", hasher.finalize()))
}

/// Builds a deterministic fingerprint over named content hashes.
#[must_use]
pub fn content_fingerprint(entries: &[FingerprintEntry]) -> String {
    let mut entries = entries.to_vec();
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    let mut hasher = Sha256::new();
    for entry in entries {
        hasher.update((entry.name.len() as u64).to_le_bytes());
        hasher.update(entry.name.as_bytes());
        hasher.update((entry.sha256.len() as u64).to_le_bytes());
        hasher.update(entry.sha256.as_bytes());
    }

    format!("sha256:{:x}", hasher.finalize())
}
