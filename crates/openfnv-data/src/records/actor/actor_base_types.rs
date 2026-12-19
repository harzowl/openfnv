//! Actor base attribute, skill and faction value types.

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

/// One base inventory stack stored on an actor base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorItem {
    /// Item or container form from `CNTO`.
    pub item: FormId,

    /// Signed stack count from `CNTO`.
    pub count: i32,
}
