//! Shared actor base components for SPECIAL, skills and memberships.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;

use crate::records::actor_value::ActorValue;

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

/// Stored `DNAM` skill value and designer offset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorSkillValues {
    /// Stored skill value byte.
    pub value: u8,

    /// Stored skill offset byte added to the base value.
    pub offset: u8,
}

impl ActorSkillValues {
    /// Returns the effective base skill value before temporary modifiers.
    #[must_use]
    pub const fn base(self) -> u16 {
        self.value as u16 + self.offset as u16
    }
}

/// One `DNAM` skill value and its designer offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorSkill {
    /// Actor value identifying the skill.
    pub skill: ActorValue,

    /// Stored skill value and offset bytes.
    pub values: ActorSkillValues,
}

impl Deref for ActorSkill {
    type Target = ActorSkillValues;

    fn deref(&self) -> &Self::Target {
        &self.values
    }
}

impl DerefMut for ActorSkill {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.values
    }
}

impl ActorSkill {
    /// Returns the effective base skill value before temporary modifiers.
    #[must_use]
    pub const fn base(self) -> u16 {
        self.values.base()
    }
}

/// Signed rank byte recorded on one actor faction membership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorFactionRank {
    /// Signed rank byte, or `-1` when absent.
    pub rank: i8,
}

/// One `SNAM` faction membership and rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorFaction {
    /// Faction form named by the record.
    pub faction: FormId,

    /// Membership rank for the faction.
    pub membership: ActorFactionRank,
}

impl Deref for ActorFaction {
    type Target = ActorFactionRank;

    fn deref(&self) -> &Self::Target {
        &self.membership
    }
}

impl DerefMut for ActorFaction {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.membership
    }
}

/// Editor ID, display name and model path decoded for an actor base.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorIdentity {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Skeleton model path from `MODL`.
    pub model: Option<String>,
}

/// `ACBS` and `DATA` configuration values shared by NPC and creature bases.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorConfiguration {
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

    /// Whether the level field is a player-level multiplier.
    pub pc_level_mult: bool,
}

/// Form links from an actor base to its race, class, voice and death item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorRelations {
    /// Race form from `RNAM`.
    pub race: Option<FormId>,

    /// Class form from `CNAM`.
    pub class: Option<FormId>,

    /// Voice type from `VTCK`.
    pub voice_type: Option<FormId>,

    /// Death item list from `INAM`.
    pub death_item: Option<FormId>,
}

/// Template, script and appearance links attached to an actor base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorAttachments {
    /// Template actor or leveled list from `TPLT`.
    pub template: Option<FormId>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<FormId>,

    /// Default hair style from `HNAM`.
    pub hair: Option<FormId>,

    /// Default eye colour from `ENAM`.
    pub eyes: Option<FormId>,
}

/// Creature-only bytes decoded from `CREA` `DATA` and `RNAM`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActorCreature {
    /// Creature family byte from `CREA` `DATA`, absent for `NPC_`.
    pub creature_type: Option<u8>,

    /// Attack reach byte from `CREA` `RNAM`, absent for `NPC_`.
    pub attack_reach: Option<u8>,
}
