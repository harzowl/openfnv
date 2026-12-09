use crate::asset::path::AssetPath;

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

/// Extension index for `.nif`.
const EXTENSION_NIF: u8 = 1;

/// Extension index for `.kf`.
const EXTENSION_KF: u8 = 2;

/// Extension index for `.dds`.
const EXTENSION_DDS: u8 = 3;

/// Extension index for `.wav`.
const EXTENSION_WAV: u8 = 4;

/// Extension index for `.adp`.
const EXTENSION_ADP: u8 = 5;

/// A BSA folder or file name hash.
///
/// The four prefix bytes are stored before the rolling value so the numeric
/// value matches the eight little-endian bytes on disk.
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
pub(crate) fn path_hashes(path: &AssetPath) -> Option<(u64, u64)> {
    let folder = folder_hash(path.folder());
    let file = file_hash(path.file_name())?;

    Some((folder, file))
}

fn hash_directory(name: &str) -> ArchiveHash {
    let bytes = name.as_bytes();
    let mut hash = ArchiveHash::ZERO;

    // The length is a single byte in the prefix. Folder names are long enough
    // to be truncated only in malformed archives, matching the original reader.
    hash.length = bytes.len() as u8;

    if bytes.is_empty() {
        return hash;
    }

    hash.first = bytes[0];
    hash.last = bytes[bytes.len() - 1];

    if bytes.len() >= PREFIX_LENGTH {
        hash.last2 = bytes[bytes.len() - 2];
    }

    // The prefix already encodes the first character and the last two, so the
    // rolling hash covers only the middle.
    if bytes.len() > PREFIX_LENGTH {
        hash.crc = rolling(&bytes[1..bytes.len() - 2]);
    }

    hash
}

fn hash_file(file_name: &str) -> Option<ArchiveHash> {
    let (stem, extension) = split_extension(file_name);

    if stem.is_empty() || stem.len() >= MAX_STEM_BYTES || extension.len() >= MAX_EXTENSION_BYTES {
        return None;
    }

    let mut hash = hash_directory(stem);

    // The file hash adds two independent rolling hashes: one over the stem and
    // one over the extension, including its dot.
    hash.crc = hash.crc.wrapping_add(rolling(extension.as_bytes()));

    apply_extension_index(&mut hash, extension);

    Some(hash)
}

fn split_extension(file_name: &str) -> (&str, &str) {
    match file_name.rfind('.') {
        Some(index) => (&file_name[..index], &file_name[index..]),
        None => (file_name, ""),
    }
}

fn apply_extension_index(hash: &mut ArchiveHash, extension: &str) {
    let index = match extension {
        ".nif" => EXTENSION_NIF,
        ".kf" => EXTENSION_KF,
        ".dds" => EXTENSION_DDS,
        ".wav" => EXTENSION_WAV,
        ".adp" => EXTENSION_ADP,
        _ => return,
    };

    // This odd packing reproduces how the original loader folds the extension
    // index into the high bits of the three character prefix bytes. The
    // arithmetic is byte-sized and wraps.
    hash.first = hash
        .first
        .wrapping_add(EXTENSION_FIRST_STEP.wrapping_mul(index & EXTENSION_FIRST_MASK));
    hash.last = hash
        .last
        .wrapping_add((index & EXTENSION_LAST_MASK) << EXTENSION_LAST_SHIFT);
    hash.last2 = hash.last2.wrapping_add(index << EXTENSION_LAST2_SHIFT);
}

fn rolling(bytes: &[u8]) -> u32 {
    let mut crc = 0u32;

    for &byte in bytes {
        crc = crc
            .wrapping_mul(HASH_MULTIPLIER)
            .wrapping_add(u32::from(byte));
    }

    crc
}
