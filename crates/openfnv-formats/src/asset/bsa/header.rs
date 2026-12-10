use std::io::Read;
use std::path::Path;

use crate::asset::error::AssetError;
use crate::asset::io::{read_array, read_u16, read_u32};

/// ASCII `BSA\0`, little-endian.
const SIGNATURE: [u8; 4] = *b"BSA\0";

/// Fixed header size and the only valid folder-record offset.
pub(crate) const HEADER_SIZE: u32 = 0x24;

/// Newest container version this reader accepts.
const MAX_VERSION: u32 = 0x68;

/// Oldest version whose embedded-name flag is meaningful.
const EMBEDDED_NAMES_VERSION: u32 = 0x68;

/// Folder names are present.
const FLAG_FOLDER_NAMES: u32 = 0x1;

/// File names are present.
const FLAG_FILE_NAMES: u32 = 0x2;

/// Files are compressed unless a record toggles the bit off.
const FLAG_COMPRESSED: u32 = 0x4;

/// Numbers and hashes are byte-swapped.
const FLAG_XBOX: u32 = 0x40;

/// Data blocks begin with the full path as a length-prefixed string.
const FLAG_EMBEDDED_NAMES: u32 = 0x100;

/// Archive fields retained for lookups and diagnostics.
pub(crate) struct BsaHeader {
    /// Container version.
    pub(crate) version: u32,

    /// Archive-wide flags.
    pub(crate) archive_flags: u32,

    /// Declared content-type bits.
    pub(crate) content_flags: u16,

    /// Number of folder records.
    pub(crate) folder_count: u32,

    /// Number of file records.
    pub(crate) file_count: u32,

    /// Bytes occupied by folder names, including NUL terminators.
    pub(crate) folder_name_bytes: u32,

    /// Bytes occupied by file names, including NUL terminators.
    pub(crate) file_name_bytes: u32,
}

impl BsaHeader {
    /// Returns whether an archive-wide flag is set.
    pub(crate) const fn has_flag(&self, flag: u32) -> bool {
        self.archive_flags & flag != 0
    }

    /// Returns whether folder names are stored.
    pub(crate) const fn folder_names(&self) -> bool {
        self.has_flag(FLAG_FOLDER_NAMES)
    }

    /// Returns whether file names are stored.
    pub(crate) const fn file_names(&self) -> bool {
        self.has_flag(FLAG_FILE_NAMES)
    }

    /// Returns whether files are compressed by default.
    pub(crate) const fn compressed_default(&self) -> bool {
        self.has_flag(FLAG_COMPRESSED)
    }

    /// Returns whether data blocks begin with an embedded full path.
    pub(crate) const fn embedded_names(&self) -> bool {
        self.version >= EMBEDDED_NAMES_VERSION && self.has_flag(FLAG_EMBEDDED_NAMES)
    }
}

/// Reads and validates the fixed header.
pub(crate) fn read_header(reader: &mut impl Read, path: &Path) -> Result<BsaHeader, AssetError> {
    let signature = read_array::<4>(reader, path)?;

    if signature != SIGNATURE {
        return Err(invalid(path, "bad signature"));
    }

    let version = read_u32(reader, path)?;
    let folder_offset = read_u32(reader, path)?;
    let archive_flags = read_u32(reader, path)?;
    let folder_count = read_u32(reader, path)?;
    let file_count = read_u32(reader, path)?;
    let folder_name_bytes = read_u32(reader, path)?;
    let file_name_bytes = read_u32(reader, path)?;
    let content_flags = read_u16(reader, path)?;
    let _padding = read_u16(reader, path)?;

    if folder_offset != HEADER_SIZE {
        return Err(invalid(path, "bad folder-record offset"));
    }

    if version > MAX_VERSION {
        return Err(AssetError::UnsupportedVersion {
            path: path.to_path_buf(),
            version,
        });
    }

    if archive_flags & FLAG_XBOX != 0 {
        return Err(AssetError::UnsupportedXbox {
            path: path.to_path_buf(),
        });
    }

    Ok(BsaHeader {
        version,
        archive_flags,
        content_flags,
        folder_count,
        file_count,
        folder_name_bytes,
        file_name_bytes,
    })
}

/// Builds an [`AssetError::InvalidArchive`].
pub(crate) fn invalid(path: &Path, reason: &'static str) -> AssetError {
    AssetError::InvalidArchive {
        path: path.to_path_buf(),
        reason,
    }
}
