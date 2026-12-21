//! Leveled item records and their selection entries.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{text, uni32_value};
use crate::error::{DataError, Result};
use crate::signature::{COED, EDID, LVLD, LVLF, LVLG, LVLO};

use super::item_extra::ItemExtra;

/// Level, stack count and secondary `COED` word of a leveled-list entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LeveledItemEntryValues {
    /// Minimum level from `LVLO`.
    pub level: i16,

    /// Stack count from `LVLO`.
    pub count: i16,

    /// Raw second `COED` word, either a global form or required faction rank.
    pub extra: u32,
}

/// One level-gated `LVLO` entry decoded from a leveled item list.
#[derive(Debug, Clone, PartialEq)]
pub struct LeveledItemEntry {
    /// Item or nested leveled-list form from `LVLO`.
    pub item: FormId,

    /// Level, stack count and secondary word from `LVLO` and `COED`.
    pub values: LeveledItemEntryValues,

    /// Optional owner form from `COED`.
    pub owner: Option<FormId>,

    /// Optional condition fraction from `COED`.
    pub condition: Option<f32>,
}

impl Deref for LeveledItemEntry {
    type Target = LeveledItemEntryValues;

    fn deref(&self) -> &Self::Target {
        &self.values
    }
}

impl DerefMut for LeveledItemEntry {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.values
    }
}

/// An `LVLI` record describing level-gated item selection.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeveledItem {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Chance of no selection from `LVLD`, or zero when absent.
    pub chance_none: u8,

    /// Selection flags from `LVLF`.
    pub flags: u8,

    /// Global form supplying chance-none when set by `LVLG`.
    pub chance_global: Option<FormId>,

    /// Selection entries in file order.
    pub entries: Vec<LeveledItemEntry>,
}

impl LeveledItem {
    /// Returns whether all levels at or below the selection level are eligible.
    #[must_use]
    pub const fn calculates_all_below(&self) -> bool {
        self.flags & 0x01 != 0
    }

    /// Returns whether each count item is recalculated independently.
    #[must_use]
    pub const fn calculates_each_item(&self) -> bool {
        self.flags & 0x02 != 0
    }

    /// Returns whether everyeligible entry is selected instead of one roll.
    #[must_use]
    pub const fn uses_all_entries(&self) -> bool {
        self.flags & 0x04 != 0
    }

    /// Decodes an `LVLI` subrecord stream.
    pub fn decode<'a>(records: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut leveled = Self::default();

        for crate::RecordField {
            signature: kind,
            data,
        } in records
        {
            leveled.apply(kind, data)?;
        }

        Ok(leveled)
    }

    /// Applies one subrecord to this leveled list.
    fn apply(&mut self, kind: Signature, data: &[u8]) -> Result<()> {
        match kind {
            EDID => self.editor_id = Some(text(kind, data)?),
            LVLD => self.chance_none = single_byte(kind, data)?,
            LVLF => self.flags = single_byte(kind, data)?,
            LVLG => {
                self.chance_global = Some(FormId::from_raw(uni32_value(kind, data)?));
            }
            LVLO => self.push_entry(kind, data)?,
            COED => self.apply_extra(kind, data)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes and appends one `LVLO` entry.
    fn push_entry(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::wrong_size(signature, data.len(), 12));
        }

        let level = i16::from_le_bytes([data[0], data[1]]);
        let item = FormId::from_raw(uni32_value(signature, data.get(4..8).unwrap_or_default())?);
        let count = i16::from_le_bytes([data[8], data[9]]);
        self.entries.push(LeveledItemEntry {
            item,
            values: LeveledItemEntryValues {
                level,
                count,
                extra: 0,
            },
            owner: None,
            condition: None,
        });

        Ok(())
    }

    /// Attaches `COED` extra data to the latest entry.
    fn apply_extra(&mut self, kind: Signature, data: &[u8]) -> Result<()> {
        let decoded = ItemExtra::decode(kind, data)?;

        let Some(entry) = self.entries.last_mut() else {
            return Ok(());
        };
        decoded.apply(
            &mut entry.owner,
            &mut entry.values.extra,
            &mut entry.condition,
        );

        Ok(())
    }
}

/// Reads one required single-byte data.
fn single_byte(signature: Signature, data: &[u8]) -> Result<u8> {
    data.first()
        .copied()
        .ok_or(DataError::wrong_size(signature, 0, 1))
}
