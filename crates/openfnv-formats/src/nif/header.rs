//! NIF header fields and version checks.

use super::error::{NifError, Result};
use super::reader::Cursor;

/// The only file version the reader accepts: 20.2.0.7.
const SUPPORTED_VERSION: u32 = 0x1402_0007;

/// The only endian flag the reader accepts: little-endian.
const LITTLE_ENDIAN: u8 = 1;

/// The Fallout 3 and New Vegas user version.
const FALLOUT_USER_VERSION: u32 = 11;

/// Oldest accepted Bethesda stream version.
const MIN_BS_VERSION: u32 = 21;

/// Newest accepted Bethesda stream version.
const MAX_BS_VERSION: u32 = 34;

/// Text every supported header line contains.
const HEADER_TEXT: &str = "File Format";

/// Metadata from the NIF header.
#[derive(Debug, Clone)]
pub struct NifHeader {
    /// The file version word, fixed at 20.2.0.7.
    pub version: u32,

    /// The endian flag, fixed at little-endian.
    pub endian: u8,

    /// The user version, fixed at 11.
    pub user_version: u32,

    /// Number of blocks in the file.
    pub block_count: u32,

    /// The Bethesda stream version, between 21 and 34.
    pub bs_version: u32,

    /// The optional author string.
    pub author: Option<String>,

    /// The optional process-script string.
    pub process_script: Option<String>,

    /// The optional export-script string.
    pub export_script: Option<String>,

    /// Number of entries in the block type-name table.
    pub block_type_count: u16,

    /// Number of entries in the fixed-string table.
    pub string_count: u32,

    /// The header's maximum fixed-string length hint.
    pub max_string_length: u32,
}

/// The header fields read before the type-name table.
pub(crate) struct HeaderPrefix {
    /// The version word.
    pub(crate) version: u32,

    /// The endian flag.
    pub(crate) endian: u8,

    /// The user version.
    pub(crate) user_version: u32,

    /// The block count.
    pub(crate) block_count: u32,

    /// The Bethesda stream version.
    pub(crate) bs_version: u32,

    /// The optional author string.
    pub(crate) author: Option<String>,

    /// The optional process-script string.
    pub(crate) process_script: Option<String>,

    /// The optional export-script string.
    pub(crate) export_script: Option<String>,

    /// The block type-name count.
    pub(crate) block_type_count: u16,
}

impl HeaderPrefix {
    /// Reads and validates the header through the type-name count.
    pub(crate) fn parse(cursor: &mut Cursor<'_>) -> Result<Self> {
        let line = cursor.read_line()?;

        if !line.contains(HEADER_TEXT) {
            return Err(NifError::InvalidHeaderLine { offset: 0 });
        }

        let version_offset = cursor.position();
        let version = cursor.read_u32()?;

        if version != SUPPORTED_VERSION {
            return Err(NifError::UnsupportedVersion {
                version,
                offset: version_offset,
            });
        }

        let endian_offset = cursor.position();
        let endian = cursor.read_u8()?;

        if endian != LITTLE_ENDIAN {
            return Err(NifError::UnsupportedEndian {
                endian,
                offset: endian_offset,
            });
        }

        let user_offset = cursor.position();
        let user_version = cursor.read_u32()?;

        if user_version != FALLOUT_USER_VERSION {
            return Err(NifError::UnsupportedUserVersion {
                version: user_version,
                offset: user_offset,
            });
        }

        let block_count = cursor.read_u32()?;

        let bs_offset = cursor.position();
        let bs_version = cursor.read_u32()?;

        if !(MIN_BS_VERSION..=MAX_BS_VERSION).contains(&bs_version) {
            return Err(NifError::UnsupportedBsVersion {
                version: bs_version,
                offset: bs_offset,
            });
        }

        let author = optional_string(cursor.read_short_string()?);
        let process_script = optional_string(cursor.read_short_string()?);
        let export_script = optional_string(cursor.read_short_string()?);
        let block_type_count = cursor.read_u16()?;

        Ok(Self {
            version,
            endian,
            user_version,
            block_count,
            bs_version,
            author,
            process_script,
            export_script,
            block_type_count,
        })
    }
}

impl NifHeader {
    /// Builds the public header from the prefix and the later string-table size.
    pub(crate) fn from_prefix(prefix: HeaderPrefix, string_count: u32, max_length: u32) -> Self {
        Self {
            version: prefix.version,
            endian: prefix.endian,
            user_version: prefix.user_version,
            block_count: prefix.block_count,
            bs_version: prefix.bs_version,
            author: prefix.author,
            process_script: prefix.process_script,
            export_script: prefix.export_script,
            block_type_count: prefix.block_type_count,
            string_count,
            max_string_length: max_length,
        }
    }
}

/// Drops an empty header string.
fn optional_string(text: String) -> Option<String> {
    if text.is_empty() { None } else { Some(text) }
}
