//! Parsing and building the outer `.fos` container.

mod parse;
mod write;

use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::table::RefId;

/// The 11-byte save magic kept from Fallout 3.
pub const MAGIC: &[u8; 11] = b"FO3SAVEGAME";

/// The header version the 1.4.0.525 game writes.
pub const VERSION: u32 = 0x30;

/// The minor version the game writes after the screenshot.
pub const MINOR_VERSION: u8 = 0x1B;

/// Size of the raw file location table.
pub(super) const LOCATION_TABLE_SIZE: usize = 0x6E;

/// One global data entry: its type and raw pipe buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalData {
    /// Global data type id.
    pub kind: u32,

    /// Raw pipe buffer bytes.
    pub data: Vec<u8>,
}

/// One changed form record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeForm {
    /// Save reference id for the form.
    pub ref_id: RefId,

    /// Change flags selecting which fields are written.
    pub flags: u32,

    /// Save type (low six bits of the type byte).
    pub save_type: u8,

    /// Change-form minor version.
    pub version: u8,

    /// Raw change-form pipe buffer.
    pub data: Vec<u8>,
}

/// A parsed `.fos` file with owned sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FosFile {
    /// Parsed header.
    pub header: Header,

    /// Raw RGB screenshot pixels.
    pub screenshot: Vec<u8>,

    /// Minor version after the screenshot.
    pub minor_version: u8,

    /// Plugin names in save load order.
    pub plugins: Vec<String>,

    /// Global data entries before change forms.
    pub globals_before: Vec<GlobalData>,

    /// Changed form records.
    pub change_forms: Vec<ChangeForm>,

    /// Global data entries after change forms.
    pub globals_after: Vec<GlobalData>,

    /// Form id array; element `i` is reference id `i + 1`.
    pub form_ids: Vec<u32>,

    /// Worldspace id array indexed by exterior cell initial data.
    pub worldspaces: Vec<u32>,

    /// Save history notes.
    pub history: Vec<String>,
}

/// Parsed or serialized file location table fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LocationTable {
    /// Offset of the form id array.
    pub(super) form_ids: u32,

    /// Offset of the history block.
    pub(super) history: u32,

    /// Offset of the global data before change forms.
    pub(super) globals_before: u32,

    /// Offset of the change forms.
    pub(super) change_forms: u32,

    /// Offset of the global data after change forms.
    pub(super) globals_after: u32,

    /// Number of entries in the first global data block.
    pub(super) before_count: u32,

    /// Number of entries in the second global data block.
    pub(super) after_count: u32,

    /// Number of change forms.
    pub(super) change_count: u32,
}

impl LocationTable {
    /// Parses the raw 0x6E-byte table.
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < LOCATION_TABLE_SIZE {
            return Err(SaveError::malformed(0, "file location table is truncated"));
        }

        if bytes[0x20..LOCATION_TABLE_SIZE]
            .iter()
            .any(|&byte| byte != 0)
        {
            return Err(SaveError::malformed(
                0x20,
                "file location table reserved bytes are not zero",
            ));
        }

        let word = |offset: usize| {
            let slice = &bytes[offset..offset + 4];

            u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])
        };

        Ok(Self {
            form_ids: word(0x00),
            history: word(0x04),
            globals_before: word(0x08),
            change_forms: word(0x0C),
            globals_after: word(0x10),
            before_count: word(0x14),
            after_count: word(0x18),
            change_count: word(0x1C),
        })
    }

    /// Serializes the table with its zero padding.
    pub(super) fn to_bytes(self) -> [u8; LOCATION_TABLE_SIZE] {
        let mut bytes = [0u8; LOCATION_TABLE_SIZE];
        let fields = [
            (0x00, self.form_ids),
            (0x04, self.history),
            (0x08, self.globals_before),
            (0x0C, self.change_forms),
            (0x10, self.globals_after),
            (0x14, self.before_count),
            (0x18, self.after_count),
            (0x1C, self.change_count),
        ];

        for (offset, value) in fields {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }

        bytes
    }
}

impl FosFile {
    /// Parses a complete `.fos` file and validates every section boundary.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        parse::parse(bytes)
    }

    /// Serializes the container and patches the file location table.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        write::to_bytes(self)
    }
}
