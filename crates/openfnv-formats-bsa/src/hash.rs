//! Bethesda's 64-bit folder and file name hashes.

use crate::path::ArchivePath;

/// Bethesda's rolling hash multiplier.
const HASH_MULTIPLIER: u32 = 0x1003F;

/// A name needs more than this many bytes before the rolling hash starts.
const PREFIX_LENGTH: usize = 3;

/// A file stem this long produces a zero hash and cannot be looked up.
const MAX_STEM_BYTES: usize = 260;

/// A file extension this long (including the dot) produces a zero hash.
const MAX_EXTENSION_BYTES: usize = 16;

/// Mask for the extension-index adjustment to the first prefix byte.
const EXTENSION_FIRST_MASK: u8 = 0xFC;

/// Step applied to the first prefix byte for the extension index.
const EXTENSION_FIRST_STEP: u8 = 32;

/// Mask for the extension-index adjustment to the last prefix byte.
const EXTENSION_LAST_MASK: u8 = 0xFE;

/// Shift applied to the last prefix byte for the extension index.
const EXTENSION_LAST_SHIFT: u32 = 6;

/// Shift applied to the second-to-last prefix byte for the extension index.
const EXTENSION_LAST2_SHIFT: u32 = 7;

/// Index written into the path hash for `.nif` files.
const EXTENSION_NIF: u8 = 1;

/// Index written into the path hash for `.kf` files.
const EXTENSION_KF: u8 = 2;

/// Index written into the path hash for `.dds` files.
const EXTENSION_DDS: u8 = 3;

/// Index written into the path hash for `.wav` files.
const EXTENSION_WAV: u8 = 4;

/// Index written into the path hash for `.adp` files.
const EXTENSION_ADP: u8 = 5;

/// A BSA folder or file name hash in its on-disk byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct ArchiveHash {
    /// Last character of the hashed string.
    last: u8,

    /// Second-to-last character of the hashed string.
    last2: u8,

    /// Length of the hashed string before the extension.
    length: u8,

    /// First character of the hashed string.
    first: u8,

    /// Rolling hash over the middle of the string plus the extension.
    crc: u32,
}

impl ArchiveHash {
    /// An all-zero hash, used for empty and unusable names.
    const ZERO: Self = Self {
        last: 0,
        last2: 0,
        length: 0,
        first: 0,
        crc: 0,
    };

    /// Packs the hash into the on-disk 64-bit representation.
    const fn to_u64(self) -> u64 {
        (self.last as u64)
            | ((self.last2 as u64) << 8)
            | ((self.length as u64) << 16)
            | ((self.first as u64) << 24)
            | ((self.crc as u64) << 32)
    }
}

/// Hashes a canonical folder path.
pub(crate) fn folder_hash(folder: &str) -> u64 {
    hash_directory(folder).to_u64()
}

/// Hashes a canonical file name, or returns `None` when its hash is unusable.
pub(crate) fn file_hash(file_name: &str) -> Option<u64> {
    hash_file(file_name).map(ArchiveHash::to_u64)
}

/// Returns the folder and file hashes for a canonical path.
pub(crate) fn path_hashes(path: &ArchivePath) -> Option<(u64, u64)> {
    Some((folder_hash(path.folder()), file_hash(path.file_name())?))
}

/// Hashes a folder name or file stem with the prefix bytes and rolling hash.
fn hash_directory(name: &str) -> ArchiveHash {
    let bytes = name.as_bytes();
    let mut hash = ArchiveHash::ZERO;

    hash.length = bytes.len() as u8;

    if bytes.is_empty() {
        return hash;
    }

    hash.first = bytes[0];
    hash.last = bytes[bytes.len() - 1];

    if bytes.len() >= PREFIX_LENGTH {
        hash.last2 = bytes[bytes.len() - 2];
    }

    if bytes.len() > PREFIX_LENGTH {
        hash.crc = rolling(&bytes[1..bytes.len() - 2]);
    }

    hash
}

/// Hashes a file name, folding in the extension index when known.
fn hash_file(file_name: &str) -> Option<ArchiveHash> {
    let (stem, extension) = split_extension(file_name);

    if stem.is_empty() || stem.len() >= MAX_STEM_BYTES || extension.len() >= MAX_EXTENSION_BYTES {
        return None;
    }

    let mut hash = hash_directory(stem);
    hash.crc = hash.crc.wrapping_add(rolling(extension.as_bytes()));
    apply_extension_index(&mut hash, extension);

    Some(hash)
}

/// Splits a file name at its last dot.
fn split_extension(file_name: &str) -> (&str, &str) {
    match file_name.rfind('.') {
        Some(index) => (&file_name[..index], &file_name[index..]),
        None => (file_name, ""),
    }
}

/// Adjusts the prefix bytes for a known file extension.
fn apply_extension_index(hash: &mut ArchiveHash, extension: &str) {
    let index = match extension {
        ".nif" => EXTENSION_NIF,
        ".kf" => EXTENSION_KF,
        ".dds" => EXTENSION_DDS,
        ".wav" => EXTENSION_WAV,
        ".adp" => EXTENSION_ADP,
        _ => return,
    };

    hash.first = hash
        .first
        .wrapping_add(EXTENSION_FIRST_STEP.wrapping_mul(index & EXTENSION_FIRST_MASK));
    hash.last = hash
        .last
        .wrapping_add((index & EXTENSION_LAST_MASK) << EXTENSION_LAST_SHIFT);
    hash.last2 = hash.last2.wrapping_add(index << EXTENSION_LAST2_SHIFT);
}

/// Computes the rolling hash for the middle of a name.
fn rolling(bytes: &[u8]) -> u32 {
    let mut crc = 0u32;

    for &byte in bytes {
        crc = crc
            .wrapping_mul(HASH_MULTIPLIER)
            .wrapping_add(u32::from(byte));
    }

    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_folder_and_file_hashes() {
        assert_eq!(folder_hash("textures\\effects"), 0x6dc9_e1b3_7410_7473);
        assert_eq!(file_hash("foo.dds"), Some(0x8ddb_a9c5_6603_efef));
        assert_eq!(file_hash("foo.nif"), Some(0x92cd_45fd_6603_ef6f));
        assert_eq!(file_hash("foo.kf"), Some(0x1711_e3e9_6603_6fef));
        assert_eq!(file_hash("foo.wav"), Some(0x9733_cf9e_e603_6f6f));
        assert_eq!(file_hash("doortemplate01.hkx"), Some(0x4e8c_8353_640e_3031));
        assert_eq!(file_hash("race_sex_menu.xml"), Some(0xfd13_78d6_720d_6e75));
    }

    #[test]
    fn rejects_names_with_unusable_hashes() {
        assert_eq!(file_hash(""), None);
        assert_eq!(file_hash(&"a".repeat(260)), None);
        assert_eq!(file_hash(&format!("a.{}", "d".repeat(15))), None);
    }
}
