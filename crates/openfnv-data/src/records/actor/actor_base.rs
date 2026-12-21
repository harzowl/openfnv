//! Actor base configuration, attributes, skills and faction memberships.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{i32_value, text, uni32_value as read_u32};
use crate::error::{DataError, Result};
use crate::records::actor_value::ActorValue;

pub use super::actor_components::{
    ActorAttachments, ActorAttributes, ActorConfiguration, ActorCreature, ActorFaction,
    ActorFactionRank, ActorIdentity, ActorRelations, ActorSkill, ActorSkillValues,
};
use crate::signature::{
    ACBS, CNAM, CREA, DATA, DNAM, EDID, ENAM, FULL, HNAM, INAM, MODL, RNAM, SCRI, SNAM, TPLT, VTCK,
};

/// Number of bytes in one `ACBS` data.
const ACBS_BYTES: usize = 24;

/// Number of bytes in one `SNAM` faction data.
const SNAM_BYTES: usize = 5;

/// Number of bytes in one `DNAM` skill data.
const DNAM_BYTES: usize = 28;

/// Number of skills stored in `DNAM`.
const SKILL_COUNT: usize = 14;

/// Number of SPECIAL attributes in `DATA`.
const ATTRIBUTE_COUNT: usize = 7;

/// `ACBS` flag marking a female NPC.
const FLAG_FEMALE: u32 = 0x0000_0001;

/// `ACBS` flag marking an essential actor.
const FLAG_ESSENTIAL: u32 = 0x0000_0002;

/// `ACBS` flag marking a respawning actor.
const FLAG_RESPAWN: u32 = 0x0000_0008;

/// `ACBS` flag selecting auto-calculated NPC stats.
const FLAG_AUTO_CALC: u32 = 0x0000_0010;

/// `ACBS` flag selecting player-level scaling for the level field.
const FLAG_PC_LEVEL_MULT: u32 = 0x0000_0080;

/// `TESHealthForm` initializer value used when a base record omits `DATA`.
const DEFAULT_HEALTH: i32 = 100;

/// Configuration fields from `NPC_` and `CREA` actor base records.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorBase {
    /// Editor ID, display name and model path.
    pub identity: ActorIdentity,

    /// Configuration values decoded from `ACBS` and `DATA`.
    pub configuration: ActorConfiguration,

    /// SPECIAL attributes from `DATA`.
    pub attributes: ActorAttributes,

    /// Skill values and offsets from `DNAM`.
    pub skills: Vec<ActorSkill>,

    /// Race, class, voice and death-item form links.
    pub relations: ActorRelations,

    /// Template, script and appearance form links.
    pub attachments: ActorAttachments,

    /// Faction memberships from `SNAM`.
    pub factions: Vec<ActorFaction>,

    /// Creature-only type and reach bytes.
    pub creature: ActorCreature,
}

impl Deref for ActorBase {
    type Target = ActorConfiguration;

    fn deref(&self) -> &Self::Target {
        &self.configuration
    }
}

impl DerefMut for ActorBase {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.configuration
    }
}

#[bon::bon]
impl ActorBase {
    /// Decodes a `NPC_` subrecord stream.
    pub fn decode<'a>(records: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        Self::decode_kind(false, records)
    }

    /// Decodes an actor base stream using its signature and record-kind `DATA` layout.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn decode_for_signature<'a>(
        signature: Signature,
        records: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        Self::decode_kind(signature == CREA, records)
    }

    /// Applies the record-kind-specific `DATA` layout while decoding fields.
    fn decode_kind<'a>(
        creature: bool,
        records: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        let mut actor = Self::default();

        for crate::RecordField {
            signature: kind,
            data,
        } in records
        {
            actor.apply_field(kind, data, creature)?;
        }

        Ok(actor)
    }

    /// Applies one subrecord to this actor base.
    fn apply_field(&mut self, field: Signature, data: &[u8], creature: bool) -> Result<()> {
        match field {
            EDID => self.identity.editor_id = Some(text(field, data)?),
            FULL => self.identity.name = Some(text(field, data)?),
            SCRI => self.attachments.script = Some(link(field, data)?),
            ACBS => self.apply_configuration(data)?,
            DATA if creature => self.apply_creature_data(data)?,
            DATA => self.apply_npc_data(data)?,
            DNAM => self.apply_skills(data)?,
            SNAM => self.apply_faction(data)?,
            VTCK => self.relations.voice_type = Some(link(field, data)?),
            INAM => self.relations.death_item = Some(link(field, data)?),
            TPLT => self.attachments.template = Some(link(field, data)?),
            RNAM if creature => self.creature.attack_reach = data.first().copied(),
            RNAM => self.relations.race = Some(link(field, data)?),
            CNAM => self.relations.class = Some(link(field, data)?),
            MODL => self.identity.model = Some(text(field, data)?),
            HNAM => self.attachments.hair = Some(link(field, data)?),
            ENAM => self.attachments.eyes = Some(link(field, data)?),
            _ => {}
        }

        Ok(())
    }

    /// Decodes the fixed 24-byte actor configuration data from `ACBS`.
    fn apply_configuration(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < ACBS_BYTES {
            return Err(DataError::wrong_size(ACBS, data.len(), ACBS_BYTES));
        }

        self.flags = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        self.pc_level_mult = self.flags & FLAG_PC_LEVEL_MULT != 0;
        self.fatigue = u16::from_le_bytes([data[4], data[5]]);
        self.barter_gold = u16::from_le_bytes([data[6], data[7]]);
        self.level = i16::from_le_bytes([data[8], data[9]]);
        self.calc_level_min = u16::from_le_bytes([data[10], data[11]]);
        self.calc_level_max = u16::from_le_bytes([data[12], data[13]]);
        self.speed_multiplier = u16::from_le_bytes([data[14], data[15]]);
        self.karma = f32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        self.disposition = i16::from_le_bytes([data[20], data[21]]);
        self.template_flags = u16::from_le_bytes([data[22], data[23]]);

        Ok(())
    }

    /// Decodes `NPC_` `DATA` health followed by the seven SPECIAL bytes.
    fn apply_npc_data(&mut self, data: &[u8]) -> Result<()> {
        let size = data.len();

        if size < 4 {
            return Err(DataError::wrong_size(DATA, size, 4));
        }

        self.base_health = i32_value(DATA, &data[..4])?;

        if data.len() >= 4 + ATTRIBUTE_COUNT {
            self.attributes = ActorAttributes::from_bytes(&data[4..4 + ATTRIBUTE_COUNT]);
        }

        Ok(())
    }

    /// Decodes `CREA` `DATA`: type, skills, signed health, damage and SPECIAL.
    fn apply_creature_data(&mut self, data: &[u8]) -> Result<()> {
        const CREATURE_DATA_BYTES: usize = 17;
        const HEALTH_OFFSET: usize = 4;
        const ATTRIBUTE_OFFSET: usize = 10;

        if data.len() < CREATURE_DATA_BYTES {
            return Err(DataError::wrong_size(DATA, data.len(), CREATURE_DATA_BYTES));
        }

        self.creature.creature_type = Some(data[0]);
        self.base_health = i32::from(i16::from_le_bytes([
            data[HEALTH_OFFSET],
            data[HEALTH_OFFSET + 1],
        ]));
        self.attributes = ActorAttributes::from_bytes(
            &data[ATTRIBUTE_OFFSET..ATTRIBUTE_OFFSET + ATTRIBUTE_COUNT],
        );

        Ok(())
    }

    /// Decodes fourteen skill values and fourteen offsets from `DNAM`.
    fn apply_skills(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < DNAM_BYTES {
            return Err(DataError::wrong_size(DNAM, data.len(), DNAM_BYTES));
        }

        self.skills.clear();

        for (index, skill) in ActorValue::ALL
            .into_iter()
            .filter(|skill| skill.is_skill())
            .enumerate()
        {
            let offset_index = SKILL_COUNT + index;

            self.skills.push(ActorSkill {
                skill,
                values: ActorSkillValues {
                    value: data[index],
                    offset: data[offset_index],
                },
            });
        }

        Ok(())
    }

    /// Decodes one `SNAM` faction form and signed rank byte.
    fn apply_faction(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < SNAM_BYTES {
            return Err(DataError::wrong_size(SNAM, data.len(), SNAM_BYTES));
        }

        self.factions.push(ActorFaction {
            faction: link(SNAM, &data[..4])?,
            membership: ActorFactionRank {
                rank: data[4] as i8,
            },
        });

        Ok(())
    }

    /// Returns whether `ACBS` marks the NPC as female.
    #[must_use]
    pub const fn is_female(&self) -> bool {
        self.configuration.flags & FLAG_FEMALE != 0
    }

    /// Returns whether `ACBS` marks the actor as essential.
    #[must_use]
    pub const fn is_essential(&self) -> bool {
        self.configuration.flags & FLAG_ESSENTIAL != 0
    }

    /// Sets or clears the essential flag in the decoded `ACBS` flags word.
    pub fn set_essential(&mut self, essential: bool) {
        if essential {
            self.flags |= FLAG_ESSENTIAL;
        } else {
            self.flags &= !FLAG_ESSENTIAL;
        }
    }

    /// Returns whether `ACBS` marks the actor as respawning.
    #[must_use]
    pub const fn respawns(&self) -> bool {
        self.configuration.flags & FLAG_RESPAWN != 0
    }

    /// Returns whether `ACBS` selects auto-calculated stats.
    #[must_use]
    pub const fn auto_calculates_stats(&self) -> bool {
        self.configuration.flags & FLAG_AUTO_CALC != 0
    }

    /// Returns effective base health, using the default when unset.
    #[must_use]
    pub const fn max_health(&self) -> i32 {
        if self.configuration.base_health > 0 {
            self.configuration.base_health
        } else {
            DEFAULT_HEALTH
        }
    }

    /// Returns one base actor value before runtime modifiers.
    #[must_use]
    pub fn base_actor_value(&self, value: ActorValue) -> f32 {
        if let Some(attribute) = self.attributes.get(value) {
            return f32::from(attribute);
        }

        match value {
            ActorValue::Health => self.max_health() as f32,
            ActorValue::Fatigue => f32::from(self.configuration.fatigue),
            ActorValue::SpeedMult => f32::from(self.configuration.speed_multiplier),
            ActorValue::Karma => self.configuration.karma,
            ActorValue::PerceptionCondition
            | ActorValue::EnduranceCondition
            | ActorValue::LeftAttackCondition
            | ActorValue::RightAttackCondition
            | ActorValue::LeftMobilityCondition
            | ActorValue::RightMobilityCondition
            | ActorValue::BrainCondition => 100.0,
            _ => self
                .skills
                .iter()
                .find(|entry| entry.skill == value)
                .map_or(0.0, |entry| f32::from(entry.base())),
        }
    }

    /// Returns the faction rank recorded on the base actor for one faction.
    #[must_use]
    pub fn faction_rank(&self, faction: FormId) -> Option<i8> {
        self.factions
            .iter()
            .find(|entry| entry.faction == faction)
            .map(|entry| entry.rank)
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

/// Reads a four-byte form link from a subrecord.
fn link(signature: Signature, data: &[u8]) -> Result<FormId> {
    Ok(FormId::from_raw(read_u32(signature, data)?))
}
