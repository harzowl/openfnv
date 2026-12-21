//! Bethesda's 64-bit folder and file name hashes.

use crate::archive::PathKey;
use crate::archive::path::ArchivePath;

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
const EXTENSION_PENULTIMATE_SHIFT: u32 = 7;

/// Known file extensions with their path-hash index.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
enum Extension {
    /// `.nif` model extension, hashed with index 1.
    ///
    /// Folded into the prefix bytes when hashing model paths.
    Nif = 1,

    /// `.kf` animation extension, hashed with index 2.
    ///
    /// Folded into the prefix bytes when hashing animation paths.
    Kf = 2,

    /// `.dds` texture extension, hashed with index 3.
    ///
    /// Folded into the prefix bytes when hashing texture paths.
    Dds = 3,

    /// `.wav` audio extension, hashed with index 4.
    ///
    /// Folded into the prefix bytes when hashing sound paths.
    Wav = 4,

    /// `.adp` audio extension, hashed with index 5.
    ///
    /// Folded into the prefix bytes when hashing compressed audio paths.
    Adp = 5,
}

impl Extension {
    /// Returns the numeric index written into the path hash.
    const fn index(self) -> u8 {
        self as u8
    }

    /// Decodes a path-hash index.
    const fn from_index(index: u8) -> Option<Self> {
        Some(match index {
            1 => Self::Nif,
            2 => Self::Kf,
            3 => Self::Dds,
            4 => Self::Wav,
            5 => Self::Adp,
            _ => return None,
        })
    }

    /// Returns the extension for a lower-case dotted suffix.
    fn from_suffix(suffix: &str) -> Option<Self> {
        Some(match suffix {
            ".nif" => Self::Nif,
            ".kf" => Self::Kf,
            ".dds" => Self::Dds,
            ".wav" => Self::Wav,
            ".adp" => Self::Adp,
            _ => return None,
        })
    }
}

/// A BSA folder or file name hash in its on-disk byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct ArchiveHash {
    /// Last character of the hashed string.
    last: u8,

    /// Second-to-last character of the hashed string.
    penultimate: u8,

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
        penultimate: 0,
        length: 0,
        first: 0,
        crc: 0,
    };

    /// Packs the hash into the on-disk 64-bit representation.
    const fn to_u64(self) -> u64 {
        (self.last as u64)
            | ((self.penultimate as u64) << 8)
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

impl PathKey {
    /// Hashes the folder and root file name of one canonical archive path.
    pub(super) fn from_path(path: &ArchivePath) -> Option<Self> {
        Some(Self {
            folder: folder_hash(path.folder()),
            file: file_hash(path.file_name())?,
        })
    }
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
        hash.penultimate = bytes[bytes.len() - 2];
    }

    if bytes.len() > PREFIX_LENGTH {
        hash.crc = rolling(&bytes[1..bytes.len() - 2]);
    }

    hash
}

/// Stem and dotted suffix split from a file name at its final dot.
struct ExtensionSplit<'a> {
    /// Portion before the last dot, or the whole name when undotted.
    stem: &'a str,

    /// Suffix starting at the last dot including the dot, or empty when
    /// undotted.
    extension: &'a str,
}

/// Hashes a file name, folding in the extension index when known.
fn hash_file(file_name: &str) -> Option<ArchiveHash> {
    let parts = split_extension(file_name);
    let stem = parts.stem;
    let extension = parts.extension;

    if stem.is_empty() || stem.len() >= MAX_STEM_BYTES || extension.len() >= MAX_EXTENSION_BYTES {
        return None;
    }

    let mut hash = hash_directory(stem);
    hash.crc = hash.crc.wrapping_add(rolling(extension.as_bytes()));
    apply_extension_index(&mut hash, extension);

    Some(hash)
}

/// Splits a file name at its last dot.
fn split_extension(file_name: &str) -> ExtensionSplit<'_> {
    match file_name.rfind('.') {
        Some(index) => ExtensionSplit {
            stem: &file_name[..index],
            extension: &file_name[index..],
        },
        None => ExtensionSplit {
            stem: file_name,
            extension: "",
        },
    }
}

/// Adjusts the prefix bytes for a known file extension.
fn apply_extension_index(hash: &mut ArchiveHash, extension: &str) {
    let Some(extension) = Extension::from_suffix(extension) else {
        return;
    };
    let index = extension.index();
    debug_assert_eq!(Extension::from_index(index), Some(extension));

    hash.first = hash
        .first
        .wrapping_add(EXTENSION_FIRST_STEP.wrapping_mul(index & EXTENSION_FIRST_MASK));
    hash.last = hash
        .last
        .wrapping_add((index & EXTENSION_LAST_MASK) << EXTENSION_LAST_SHIFT);
    hash.penultimate = hash
        .penultimate
        .wrapping_add(index << EXTENSION_PENULTIMATE_SHIFT);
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
mod tests;
