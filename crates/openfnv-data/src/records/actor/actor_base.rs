//! Actor base configuration, attributes, skills and faction memberships.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{i32_value, text, u32_value as read_u32};
use crate::error::{DataError, Result};
use crate::records::actor_value::ActorValue;
use crate::signature::{
    ACBS, CNAM, CREA, DATA, DNAM, EDID, ENAM, FULL, HNAM, INAM, MODL, RNAM, SCRI, SNAM, TPLT, VTCK,
};

/// Number of bytes in one `ACBS` payload.
const ACBS_BYTES: usize = 24;

/// Number of bytes in one `SNAM` faction payload.
const SNAM_BYTES: usize = 5;

/// Number of bytes in one `DNAM` skill payload.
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

/// The seven SPECIAL attributes stored in `NPC_`/`CREA` `DATA`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorAttributes {
    /// Strength attribute.
    pub strength: u8,

    /// Perception attribute.
    pub perception: u8,

    /// Endurance attribute.
    pub endurance: u8,

    /// Charisma attribute.
    pub charisma: u8,

    /// Intelligence attribute.
    pub intelligence: u8,

    /// Agility attribute.
    pub agility: u8,

    /// Luck attribute.
    pub luck: u8,
}

impl ActorAttributes {
    /// Builds attributes from the seven bytes after the `DATA` health field.
    pub(crate) fn from_bytes(data: &[u8]) -> Self {
        Self {
            strength: data.first().copied().unwrap_or(0),
            perception: data.get(1).copied().unwrap_or(0),
            endurance: data.get(2).copied().unwrap_or(0),
            charisma: data.get(3).copied().unwrap_or(0),
            intelligence: data.get(4).copied().unwrap_or(0),
            agility: data.get(5).copied().unwrap_or(0),
            luck: data.get(6).copied().unwrap_or(0),
        }
    }

    /// Returns one SPECIAL attribute, or `None` for another actor value.
    #[must_use]
    pub const fn get(self, value: ActorValue) -> Option<u8> {
        match value {
            ActorValue::Strength => Some(self.strength),
            ActorValue::Perception => Some(self.perception),
            ActorValue::Endurance => Some(self.endurance),
            ActorValue::Charisma => Some(self.charisma),
            ActorValue::Intelligence => Some(self.intelligence),
            ActorValue::Agility => Some(self.agility),
            ActorValue::Luck => Some(self.luck),
            _ => None,
        }
    }
}

/// One `DNAM` skill value and its designer offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorSkill {
    /// Actor value identifying the skill.
    pub skill: ActorValue,

    /// Stored skill value byte.
    pub value: u8,

    /// Stored skill offset byte added to the base value.
    pub offset: u8,
}

impl ActorSkill {
    /// Returns the effective base skill value before temporary modifiers.
    #[must_use]
    pub const fn base(self) -> u16 {
        self.value as u16 + self.offset as u16
    }
}

/// One `SNAM` faction membership and rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorFaction {
    /// Faction form named by the record.
    pub faction: FormId,

    /// Signed rank byte, or `-1` when absent.
    pub rank: i8,
}

/// Configuration fields from `NPC_` and `CREA` actor base records.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorBase {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Raw flags word from `ACBS`.
    pub flags: u32,

    /// Base fatigue from `ACBS`.
    pub fatigue: u16,

    /// Base barter gold from `ACBS`.
    pub barter_gold: u16,

    /// Base level or level multiplier from `ACBS`.
    pub level: i16,

    /// Minimum calculated level from `ACBS`.
    pub calc_level_min: u16,

    /// Maximum calculated level from `ACBS`.
    pub calc_level_max: u16,

    /// Speed multiplier from `ACBS`; 100 is the unmodified unit scale.
    pub speed_multiplier: u16,

    /// Base karma from `ACBS`.
    pub karma: f32,

    /// Base disposition from `ACBS`.
    pub disposition: i16,

    /// Raw template-use flags from `ACBS`.
    pub template_flags: u16,

    /// Base health from `DATA`, or zero when the record has no health field.
    pub base_health: i32,

    /// SPECIAL attributes from `DATA`.
    pub attributes: ActorAttributes,

    /// Skill values and offsets from `DNAM`.
    pub skills: Vec<ActorSkill>,

    /// Race form from `RNAM`.
    pub race: Option<FormId>,

    /// Class form from `CNAM`.
    pub class: Option<FormId>,

    /// Voice type from `VTCK`.
    pub voice_type: Option<FormId>,

    /// Death item list from `INAM`.
    pub death_item: Option<FormId>,

    /// Template actor or leveled list from `TPLT`.
    pub template: Option<FormId>,

    /// Faction memberships from `SNAM`.
    pub factions: Vec<ActorFaction>,

    /// Whether the level field is a player-level multiplier.
    pub pc_level_mult: bool,

    /// Creature family byte from `CREA` `DATA`, absent for `NPC_`.
    pub creature_type: Option<u8>,

    /// Attack reach byte from `CREA` `RNAM`, absent for `NPC_`.
    pub attack_reach: Option<u8>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<FormId>,

    /// Skeleton model path from `MODL`.
    pub model: Option<String>,

    /// Default hair style from `HNAM`.
    pub hair: Option<FormId>,

    /// Default eye colour from `ENAM`.
    pub eyes: Option<FormId>,
}

impl ActorBase {
    /// Decodes a `NPC_` subrecord stream.
    pub fn decode<'a>(records: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        Self::decode_kind(false, records)
    }

    /// Decodes an actor base stream using its signature and record-kind `DATA` layout.
    pub fn decode_for_signature<'a>(
        signature: Signature,
        records: impl IntoIterator<Item = (Signature, &'a [u8])>,
    ) -> Result<Self> {
        Self::decode_kind(signature == CREA, records)
    }

    /// Applies the record-kind-specific `DATA` layout while decoding fields.
    fn decode_kind<'a>(
        creature: bool,
        records: impl IntoIterator<Item = (Signature, &'a [u8])>,
    ) -> Result<Self> {
        let mut actor = Self::default();

        for (kind, payload) in records {
            actor.apply_field(kind, payload, creature)?;
        }

        Ok(actor)
    }

    /// Applies one subrecord to this actor base.
    fn apply_field(&mut self, field: Signature, data: &[u8], creature: bool) -> Result<()> {
        match field {
            EDID => self.editor_id = Some(text(field, data)?),
            FULL => self.name = Some(text(field, data)?),
            SCRI => self.script = Some(link(field, data)?),
            ACBS => self.apply_configuration(data)?,
            DATA if creature => self.apply_creature_data(data)?,
            DATA => self.apply_npc_data(data)?,
            DNAM => self.apply_skills(data)?,
            SNAM => self.apply_faction(data)?,
            VTCK => self.voice_type = Some(link(field, data)?),
            INAM => self.death_item = Some(link(field, data)?),
            TPLT => self.template = Some(link(field, data)?),
            RNAM if creature => self.attack_reach = data.first().copied(),
            RNAM => self.race = Some(link(field, data)?),
            CNAM => self.class = Some(link(field, data)?),
            MODL => self.model = Some(text(field, data)?),
            HNAM => self.hair = Some(link(field, data)?),
            ENAM => self.eyes = Some(link(field, data)?),
            _ => {}
        }

        Ok(())
    }

    /// Decodes the fixed 24-byte actor configuration payload from `ACBS`.
    fn apply_configuration(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < ACBS_BYTES {
            return Err(DataError::WrongSize {
                signature: ACBS,
                size: data.len(),
                expected: ACBS_BYTES,
            });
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
            return Err(DataError::WrongSize {
                signature: DATA,
                size,
                expected: 4,
            });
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
            return Err(DataError::WrongSize {
                signature: DATA,
                size: data.len(),
                expected: CREATURE_DATA_BYTES,
            });
        }

        self.creature_type = Some(data[0]);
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
            return Err(DataError::WrongSize {
                signature: DNAM,
                size: data.len(),
                expected: DNAM_BYTES,
            });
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
                value: data[index],
                offset: data[offset_index],
            });
        }

        Ok(())
    }

    /// Decodes one `SNAM` faction form and signed rank byte.
    fn apply_faction(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < SNAM_BYTES {
            return Err(DataError::WrongSize {
                signature: SNAM,
                size: data.len(),
                expected: SNAM_BYTES,
            });
        }

        self.factions.push(ActorFaction {
            faction: link(SNAM, &data[..4])?,
            rank: data[4] as i8,
        });

        Ok(())
    }

    /// Returns whether `ACBS` marks the NPC as female.
    #[must_use]
    pub const fn is_female(&self) -> bool {
        self.flags & FLAG_FEMALE != 0
    }

    /// Returns whether `ACBS` marks the actor as essential.
    #[must_use]
    pub const fn is_essential(&self) -> bool {
        self.flags & FLAG_ESSENTIAL != 0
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
        self.flags & FLAG_RESPAWN != 0
    }

    /// Returns whether `ACBS` selects auto-calculated stats.
    #[must_use]
    pub const fn auto_calculates_stats(&self) -> bool {
        self.flags & FLAG_AUTO_CALC != 0
    }

    /// Returns effective base health, using the default when unset.
    #[must_use]
    pub const fn max_health(&self) -> i32 {
        if self.base_health > 0 {
            self.base_health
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
            ActorValue::Fatigue => f32::from(self.fatigue),
            ActorValue::SpeedMult => f32::from(self.speed_multiplier),
            ActorValue::Karma => self.karma,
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
