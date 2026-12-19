//! Leveled item records and their selection entries.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value};
use crate::error::{DataError, Result};
use crate::signature::{COED, EDID, LVLD, LVLF, LVLG, LVLO};

use super::item_extra::decode as decode_extra;

/// One level-gated `LVLO` entry decoded from a leveled item list.
#[derive(Debug, Clone, PartialEq)]
pub struct LeveledItemEntry {
    /// Minimum level from `LVLO`.
    pub level: i16,

    /// Item or nested leveled-list form from `LVLO`.
    pub item: FormId,

    /// Stack count from `LVLO`.
    pub count: i16,

    /// Optional owner form from `COED`.
    pub owner: Option<FormId>,

    /// Raw second `COED` word, either a global form or required faction rank.
    pub extra: u32,

    /// Optional condition fraction from `COED`.
    pub condition: Option<f32>,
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
    pub fn decode<'a>(records: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut leveled = Self::default();

        for (kind, payload) in records {
            leveled.apply(kind, payload)?;
        }

        Ok(leveled)
    }

    /// Applies one subrecord to this leveled list.
    fn apply(&mut self, kind: Signature, payload: &[u8]) -> Result<()> {
        match kind {
            EDID => self.editor_id = Some(text(kind, payload)?),
            LVLD => self.chance_none = single_byte(kind, payload)?,
            LVLF => self.flags = single_byte(kind, payload)?,
            LVLG => {
                self.chance_global = Some(FormId::from_raw(u32_value(kind, payload)?));
            }
            LVLO => self.push_entry(kind, payload)?,
            COED => self.apply_extra(kind, payload)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes and appends one `LVLO` entry.
    fn push_entry(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        if data.len() < 12 {
            return Err(DataError::WrongSize {
                signature,
                size: data.len(),
                expected: 12,
            });
        }

        let level = i16::from_le_bytes([data[0], data[1]]);
        let item = FormId::from_raw(u32_value(signature, data.get(4..8).unwrap_or_default())?);
        let count = i16::from_le_bytes([data[8], data[9]]);
        self.entries.push(LeveledItemEntry {
            level,
            item,
            count,
            owner: None,
            extra: 0,
            condition: None,
        });

        Ok(())
    }

    /// Attaches `COED` extra data to the latest entry.
    fn apply_extra(&mut self, kind: Signature, payload: &[u8]) -> Result<()> {
        let (owner, rank, health) = decode_extra(kind, payload)?;

        if let Some(entry) = self.entries.last_mut() {
            entry.owner = owner;
            entry.extra = rank;
            entry.condition = Some(health);
        }

        Ok(())
    }
}

/// Reads one required single-byte payload.
fn single_byte(signature: Signature, data: &[u8]) -> Result<u8> {
    data.first().copied().ok_or(DataError::WrongSize {
        signature,
        size: 0,
        expected: 1,
    })
}
