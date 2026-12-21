//! Faction records (`FACT`): flags, reactions, rank names and reputation link.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{i32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::signature::{DATA, EDID, FNAM, FULL, INAM, MNAM, RNAM, XNAM};

/// Number of bytes in one `XNAM` reaction data.
const RELATION_BYTES: usize = 12;

/// Group-combat reaction value from `XNAM`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FactionReaction {
    /// Neutral reaction, raw value zero.
    #[default]
    Neutral,

    /// Hostile reaction, raw value one.
    Enemy,

    /// Allied reaction, raw value two.
    Ally,

    /// Friendly reaction, raw value three.
    Friend,
}

impl FactionReaction {
    /// Decodes the raw `XNAM` reaction word, defaulting unknown values neutral.
    #[must_use]
    pub const fn from_raw(value: u32) -> Self {
        match value {
            1 => Self::Enemy,
            2 => Self::Ally,
            3 => Self::Friend,
            _ => Self::Neutral,
        }
    }

    /// Returns the raw `XNAM` reaction code.
    #[must_use]
    pub const fn raw(self) -> u32 {
        match self {
            Self::Neutral => 0,
            Self::Enemy => 1,
            Self::Ally => 2,
            Self::Friend => 3,
        }
    }
}

/// Signed reaction modifier carried by one faction relation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FactionRelationModifier {
    /// Signed reaction modifier kept by the record.
    pub modifier: i32,
}

/// One `XNAM` relation entry stored by a faction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactionRelation {
    /// Target faction form.
    pub faction: FormId,

    /// Signed reaction modifier kept by the record.
    pub standing: FactionRelationModifier,

    /// Group combat reaction toward the target faction.
    pub fight_reaction: FactionReaction,
}

impl Deref for FactionRelation {
    type Target = FactionRelationModifier;

    fn deref(&self) -> &Self::Target {
        &self.standing
    }
}

impl DerefMut for FactionRelation {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.standing
    }
}

/// One `RNAM`/`MNAM`/`FNAM`/`INAM` rank presentation entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FactionRank {
    /// Rank number from `RNAM`.
    pub value: i32,

    /// Male rank title from `MNAM`.
    pub male_name: Option<String>,

    /// Female rank title from `FNAM`.
    pub female_name: Option<String>,

    /// Rank insignia texture path from `INAM`.
    pub insignia: Option<String>,
}

/// A decoded `FACT` record used by faction queries and crime state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Faction {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Raw low-byte flags from `DATA`; bit 1 is evil, bit 2 special combat,
    /// and bit 0 hides the faction from the player.
    pub flags: u32,

    /// Relations from `XNAM` in record order.
    pub relations: Vec<FactionRelation>,

    /// Rank presentation entries in record order.
    pub ranks: Vec<FactionRank>,
}

impl Faction {
    /// Decodes a `FACT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut faction = Self::default();

        for crate::RecordField { signature, data } in fields {
            faction.apply(signature, data)?;
        }

        Ok(faction)
    }

    /// Applies one faction subrecord.
    fn apply(&mut self, field: Signature, body: &[u8]) -> Result<()> {
        match field {
            EDID => self.editor_id = Some(text(field, body)?),
            FULL => self.name = Some(text(field, body)?),
            DATA => self.flags = decode_flags(body),
            XNAM => self.apply_relation(body)?,
            RNAM => self.ranks.push(FactionRank {
                value: i32_value(RNAM, body)?,
                ..FactionRank::default()
            }),
            MNAM => self.set_rank_name(body, true)?,
            FNAM => self.set_rank_name(body, false)?,
            INAM => self.set_rank_insignia(body)?,
            _ => {}
        }

        Ok(())
    }

    /// Decodes one twelve-byte `XNAM` faction relation.
    fn apply_relation(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < RELATION_BYTES {
            return Err(DataError::wrong_size(XNAM, data.len(), RELATION_BYTES));
        }

        let reaction = uni32_value(XNAM, &data[8..12])?;
        self.relations.push(FactionRelation {
            faction: FormId::from_raw(uni32_value(XNAM, &data[..4])?),
            standing: FactionRelationModifier {
                modifier: i32_value(XNAM, &data[4..8])?,
            },
            fight_reaction: FactionReaction::from_raw(reaction),
        });

        Ok(())
    }

    /// Applies a rank title to the most recently opened rank entry.
    fn set_rank_name(&mut self, data: &[u8], male: bool) -> Result<()> {
        let title = text(if male { MNAM } else { FNAM }, data)?;

        if let Some(rank) = self.ranks.last_mut() {
            if male {
                rank.male_name = Some(title);
            } else {
                rank.female_name = Some(title);
            }
        }

        Ok(())
    }

    /// Applies a rank insignia path to the most recently opened rank entry.
    fn set_rank_insignia(&mut self, data: &[u8]) -> Result<()> {
        let path = text(INAM, data)?;

        if let Some(rank) = self.ranks.last_mut() {
            rank.insignia = Some(path);
        }

        Ok(())
    }

    /// Returns whether the hidden-from-player flag is set.
    #[must_use]
    pub const fn is_hidden(&self) -> bool {
        self.flags & 0x01 != 0
    }

    /// Returns whether the evil flag is set.
    #[must_use]
    pub const fn is_evil(&self) -> bool {
        self.flags & 0x02 != 0
    }

    /// Returns whether the special-combat flag is set.
    #[must_use]
    pub const fn is_special_combat(&self) -> bool {
        self.flags & 0x04 != 0
    }

    /// Returns the first relation toward another faction, when present.
    #[must_use]
    pub fn relation(&self, target: FormId) -> Option<FactionRelation> {
        self.relations
            .iter()
            .find(|relation| relation.faction == target)
            .copied()
    }

    /// Returns the display title for one rank and sex, falling back to the
    /// other sex's title when the requested one is absent.
    #[must_use]
    pub fn rank_title(&self, rank: i32, female: bool) -> Option<&str> {
        let entry = self.ranks.iter().find(|entry| entry.value == rank)?;
        let primary = if female {
            entry.female_name.as_deref()
        } else {
            entry.male_name.as_deref()
        };
        let fallback = if female {
            entry.male_name.as_deref()
        } else {
            entry.female_name.as_deref()
        };

        primary.or(fallback)
    }
}

/// Decodes `DATA` faction flags from either the pre-version-9 byte or the
/// four-byte flags word.
fn decode_flags(data: &[u8]) -> u32 {
    if let Some(byte) = data.first() {
        if data.len() < 4 {
            return u32::from(*byte);
        }

        return u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    }

    0
}
