//! Actor base configuration decoded for barter and leveled-list levels.

use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value as read_u32};
use crate::error::{DataError, Result};
use crate::signature::{ACBS, EDID, FULL, SCRI};

/// Configuration fields from `NPC_` and `CREA` actor base records.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorBase {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Base barter gold from `ACBS`.
    pub barter_gold: u16,

    /// Base level or level multiplier from `ACBS`.
    pub level: i16,

    /// Minimum calculated level from `ACBS`.
    pub calc_level_min: u16,

    /// Maximum calculated level from `ACBS`.
    pub calc_level_max: u16,

    /// Whether the level field is a player-level multiplier.
    pub pc_level_mult: bool,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<openfnv_core::FormId>,
}

impl ActorBase {
    /// Decodes an actor base subrecord stream.
    pub fn decode<'a>(records: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut actor = Self::default();

        for (kind, payload) in records {
            actor.apply_field(kind, payload)?;
        }

        Ok(actor)
    }

    /// Applies one subrecord to this actor base.
    fn apply_field(&mut self, field: Signature, data: &[u8]) -> Result<()> {
        match field {
            EDID => self.editor_id = Some(text(field, data)?),
            FULL => self.name = Some(text(field, data)?),
            SCRI => self.script = Some(openfnv_core::FormId::from_raw(read_u32(field, data)?)),
            ACBS => self.apply_configuration(data)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes the actor configuration payload from `ACBS`.
    fn apply_configuration(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 16 {
            return Err(DataError::WrongSize {
                signature: ACBS,
                size: data.len(),
                expected: 16,
            });
        }

        let flags = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        self.pc_level_mult = flags & 0x0000_0080 != 0;
        self.barter_gold = u16::from_le_bytes([data[6], data[7]]);
        self.level = i16::from_le_bytes([data[8], data[9]]);
        self.calc_level_min = u16::from_le_bytes([data[10], data[11]]);
        self.calc_level_max = u16::from_le_bytes([data[12], data[13]]);

        Ok(())
    }

    /// Computes the effective level for a holder with the supplied player level.
    #[must_use]
    pub fn effective_level(&self, player_level: u32) -> u32 {
        let scaled = if self.pc_level_mult {
            let multiplier = f32::from(self.level) / 1000.0;

            (player_level as f32 * multiplier).floor() as i32
        } else {
            i32::from(self.level)
        };
        let minimum = i32::from(self.calc_level_min);
        let maximum = i32::from(self.calc_level_max);
        let mut level = scaled.max(minimum);

        if maximum > 0 {
            level = level.min(maximum);
        }

        level.max(1) as u32
    }
}
