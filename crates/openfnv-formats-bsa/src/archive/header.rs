//! The fixed BSA header and the archive flags that change how bytes are read.

use std::io::Read;
use std::path::Path;

use crate::archive::read::{fill, read_u16, read_u32};
use crate::error::BsaError;

/// ASCII `BSA\0`, little-endian.
const SIGNATURE: [u8; 4] = *b"BSA\0";

/// Fixed header size and the only valid folder-record offset.
pub(crate) const HEADER_SIZE: u32 = 0x24;

/// Newest container version this reader accepts.
const MAX_VERSION: u32 = 0x68;

/// Oldest version whose embedded-name flag is meaningful.
const EMBEDDED_NAMES_VERSION: u32 = 0x68;

/// Header bit 0: the folder-name table follows the header.
const FLAG_FOLDER_NAMES: u32 = 0x1;

/// Header bit 1: the file-name table follows the folder table.
const FLAG_FILE_NAMES: u32 = 0x2;

/// Files are compressed unless a record toggles the bit off.
const FLAG_COMPRESSED: u32 = 0x4;

/// Numbers and hashes are byte-swapped.
const FLAG_XBOX: u32 = 0x40;

/// Data blocks begin with the full path as a length-prefixed string.
const FLAG_EMBEDDED_NAMES: u32 = 0x100;

/// Archive fields retained for lookups and diagnostics.
pub(crate) struct Header {
    /// Version word; the embedded-name flag is only trusted from `0x68` on.
    pub(crate) version: u32,

    /// Flags selecting stored name tables, the compression default, Xbox byte
    /// order and embedded names.
    pub(crate) archive_flags: u32,

    /// Asset-kind bits; retained for diagnostics and never consulted.
    pub(crate) content_flags: u16,

    /// Declared folder-record count, checked against the file length before
    /// the table is read.
    pub(crate) folder_count: u32,

    /// Declared file-record count; the per-folder counts must sum to it.
    pub(crate) file_count: u32,

    /// Bytes occupied by folder names, including NUL terminators and excluding
    /// the one-byte length prefixes.
    pub(crate) folder_name_bytes: u32,

    /// Bytes occupied by file names, including NUL terminators; the table has
    /// no length prefixes.
    pub(crate) file_name_bytes: u32,
}

impl Header {
    /// Returns whether an archive-wide flag is set.
    const fn has_flag(&self, flag: u32) -> bool {
        self.archive_flags & flag != 0
    }

    /// Tests archive flag `0x1`; without it every folder is hash-only.
    pub(crate) const fn folder_names(&self) -> bool {
        self.has_flag(FLAG_FOLDER_NAMES)
    }

    /// Tests archive flag `0x2`; without it entries carry no file name.
    pub(crate) const fn file_names(&self) -> bool {
        self.has_flag(FLAG_FILE_NAMES)
    }

    /// Tests archive flag `0x4`; each file record's compression bit toggles
    /// this default.
    pub(crate) const fn compressed_default(&self) -> bool {
        self.has_flag(FLAG_COMPRESSED)
    }

    /// Tests archive flag `0x100`, which only counts from version `0x68` on.
    pub(crate) const fn embedded_names(&self) -> bool {
        self.version >= EMBEDDED_NAMES_VERSION && self.has_flag(FLAG_EMBEDDED_NAMES)
    }
}

impl Header {
    /// Reads and validates the fixed header from the archive start.
    pub(crate) fn read(reader: &mut impl Read, path: &Path) -> Result<Self, BsaError> {
        let mut signature = [0u8; 4];
        fill(reader, path, &mut signature)?;

        if signature != SIGNATURE {
            return Err(BsaError::invalid(path, "bad signature"));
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
            return Err(BsaError::invalid(path, "bad folder-record offset"));
        }

        if version > MAX_VERSION {
            return Err(BsaError::UnsupportedVersion {
                path: path.to_path_buf(),
                version,
            });
        }

        if archive_flags & FLAG_XBOX != 0 {
            return Err(BsaError::Xbox {
                path: path.to_path_buf(),
            });
        }

        Ok(Self {
            version,
            archive_flags,
            content_flags,
            folder_count,
            file_count,
            folder_name_bytes,
            file_name_bytes,
        })
    }
}
