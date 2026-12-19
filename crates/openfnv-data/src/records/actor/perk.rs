//! Perk records (`PERK`): availability flags and rank count.

use openfnv_formats_esm::Signature;

use crate::bytes::text;
use crate::error::{DataError, Result};
use crate::signature::{DATA, EDID, FULL, PRKE};

/// Minimum `DATA` header bytes shared by four- and five-byte parity payloads.
const PERK_DATA_BYTES: usize = 4;

/// A decoded `PERK` record used by actor perk queries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Perk {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Whether the perk is a trait.
    pub is_trait: bool,

    /// Minimum level required by the perk.
    pub min_level: u8,

    /// Number of ranks the perk defines.
    pub ranks: u8,

    /// Whether the perk is marked playable.
    pub is_playable: bool,

    /// Whether the perk is marked hidden.
    pub is_hidden: bool,
}

impl Perk {
    /// Decodes a `PERK` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut perk = Self::default();
        let mut in_effects = false;

        for (signature, data) in fields {
            match signature {
                EDID => perk.editor_id = Some(text(signature, data)?),
                FULL => perk.name = Some(text(signature, data)?),
                PRKE => in_effects = true,
                DATA if !in_effects => perk.apply_data(data)?,
                _ => {}
            }
        }

        Ok(perk)
    }

    /// Decodes the four- or five-byte `DATA` header before the effect list.
    fn apply_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < PERK_DATA_BYTES {
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: PERK_DATA_BYTES,
            });
        }

        self.is_trait = data[0] != 0;
        self.min_level = data[1];
        self.ranks = data[2];
        self.is_playable = data[3] != 0;
        self.is_hidden = data.get(4).is_some_and(|byte| *byte != 0);

        Ok(())
    }

    /// Returns the maximum achievable rank, at least one for a loaded perk.
    #[must_use]
    pub const fn max_rank(&self) -> u8 {
        if self.ranks == 0 { 1 } else { self.ranks }
    }
}
