//! `LVLI` leveled item lists.

use super::super::error::Result as FormatResult;
use super::super::game_string::GameString as LeveledString;
use super::super::signature::Signature;
use super::parse::RecordData;
use crate::FormId as RecordId;

/// One leveled-list entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeveledItemEntry {
    /// Minimum player level for the entry.
    pub level: i16,

    /// The item or nested list.
    pub item: RecordId,

    /// Stack count.
    pub count: i16,
}

/// A `LVLI` leveled item list.
#[derive(Debug, Clone, PartialEq)]
pub struct LeveledItem {
    /// The file-local FormID.
    pub form_id: RecordId,

    /// The editor identifier.
    pub editor_id: Option<LeveledString>,

    /// Percent chance that the list produces nothing.
    pub chance_none: u8,

    /// Raw list flags.
    pub flags: u8,

    /// Optional global that adjusts the roll.
    pub global: Option<RecordId>,

    /// The list entries.
    pub entries: Vec<LeveledItemEntry>,
}

impl LeveledItem {
    /// Returns whether this list uses every eligible entry.
    #[must_use]
    pub const fn uses_all_entries(&self) -> bool {
        self.flags & 0x04 != 0
    }

    /// Returns whether the count is rolled once per requested item.
    #[must_use]
    pub const fn rolls_per_item(&self) -> bool {
        self.flags & 0x02 != 0
    }

    /// Returns whether entries from every level up to the player's are valid.
    #[must_use]
    pub const fn uses_all_levels(&self) -> bool {
        self.flags & 0x01 != 0
    }
}

impl RecordData<'_> {
    /// Parses a `LVLI` record.
    pub(super) fn leveled_item(self) -> FormatResult<LeveledItem> {
        let mut entries = Vec::new();

        for field in self.fields.all(Signature::LVLO) {
            if field.data.len() < 12 {
                continue;
            }

            entries.push(LeveledItemEntry {
                level: field.i16_at(0)?,
                item: RecordId::from_raw(field.u32_at(4)?),
                count: field.i16_at(8)?,
            });
        }

        Ok(LeveledItem {
            form_id: self.form_id,
            editor_id: self.fields.string(Signature::EDID),
            chance_none: self.fields.u8(Signature::LVLD)?.unwrap_or(0),
            flags: self.fields.u8(Signature::LVLF)?.unwrap_or(0),
            global: self.fields.form_id(Signature::LVLG)?,
            entries,
        })
    }
}
