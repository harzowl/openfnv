//! SPECIAL attribute allocation and budget tracking.

use openfnv_data::{ActorAttributes, ActorValue};

/// Lowest SPECIAL value allowed by the allocator.
const SPECIAL_MIN: u8 = 1;

/// Highest SPECIAL value allowed by the allocator.
const SPECIAL_MAX: u8 = 10;

/// Total SPECIAL points accepted by the allocator, including the base 35.
const SPECIAL_BUDGET: u32 = 40;

/// The seven SPECIAL attributes allocated in character creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Special {
    /// Strength SPECIAL score driving melee damage and carry weight.
    pub strength: u8,

    /// Perception SPECIAL score governing accuracy and exploration skills.
    pub perception: u8,

    /// Endurance SPECIAL score driving health and survival skills.
    pub endurance: u8,

    /// Charisma SPECIAL score governing dialogue and barter skills.
    pub charisma: u8,

    /// Intelligence SPECIAL score governing technical and medical skills.
    pub intelligence: u8,

    /// Agility SPECIAL score driving action points and ranged skills.
    pub agility: u8,

    /// Luck SPECIAL score affecting critical chance and all skills.
    pub luck: u8,
}

impl Default for Special {
    fn default() -> Self {
        Self {
            strength: 5,
            perception: 5,
            endurance: 5,
            charisma: 5,
            intelligence: 5,
            agility: 5,
            luck: 5,
        }
    }
}

impl Special {
    /// Returns the value of one SPECIAL attribute, or `None` for non-attributes.
    #[must_use]
    pub const fn get(&self, attribute: ActorValue) -> Option<u8> {
        let entries = [
            (ActorValue::Strength, self.strength),
            (ActorValue::Perception, self.perception),
            (ActorValue::Endurance, self.endurance),
            (ActorValue::Charisma, self.charisma),
            (ActorValue::Intelligence, self.intelligence),
            (ActorValue::Agility, self.agility),
            (ActorValue::Luck, self.luck),
        ];
        let mut index = 0;

        while index < entries.len() {
            let (value, amount) = entries[index];

            if value as u8 == attribute as u8 {
                return Some(amount);
            }

            index += 1;
        }

        None
    }

    /// Returns the sum of all seven SPECIAL attributes.
    #[must_use]
    pub const fn total(&self) -> u32 {
        self.strength as u32
            + self.perception as u32
            + self.endurance as u32
            + self.charisma as u32
            + self.intelligence as u32
            + self.agility as u32
            + self.luck as u32
    }

    /// Returns the remaining allocator points, possibly negative after restore.
    #[must_use]
    pub const fn remaining(&self) -> i32 {
        SPECIAL_BUDGET as i32 - self.total() as i32
    }

    /// Returns whether the attributes total the required budget within bounds.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.total() == SPECIAL_BUDGET
            && ActorValue::ALL
                .into_iter()
                .filter(|value| value.is_attribute())
                .all(|value| {
                    self.get(value)
                        .is_some_and(|amount| (SPECIAL_MIN..=SPECIAL_MAX).contains(&amount))
                })
    }

    /// Returns whether one attribute can receive a point.
    #[must_use]
    pub fn can_increase(&self, attribute: ActorValue) -> bool {
        self.get(attribute).is_some_and(|value| value < SPECIAL_MAX) && self.remaining() > 0
    }

    /// Adds one point to an attribute when budget and bounds allow it.
    pub fn increase(&mut self, attribute: ActorValue) -> bool {
        if !self.can_increase(attribute) {
            return false;
        }

        self.change(attribute, 1)
    }

    /// Returns whether one attribute can lose a point.
    #[must_use]
    pub fn can_decrease(&self, attribute: ActorValue) -> bool {
        self.get(attribute).is_some_and(|value| value > SPECIAL_MIN)
    }

    /// Removes one point from an attribute down to the minimum.
    pub fn decrease(&mut self, attribute: ActorValue) -> bool {
        if !self.can_decrease(attribute) {
            return false;
        }

        self.change(attribute, -1)
    }

    /// Restores the five-point default distribution.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Applies a signed delta to one attribute field.
    fn change(&mut self, attribute: ActorValue, delta: i8) -> bool {
        let slot = match attribute {
            ActorValue::Strength => &mut self.strength,
            ActorValue::Perception => &mut self.perception,
            ActorValue::Endurance => &mut self.endurance,
            ActorValue::Charisma => &mut self.charisma,
            ActorValue::Intelligence => &mut self.intelligence,
            ActorValue::Agility => &mut self.agility,
            ActorValue::Luck => &mut self.luck,
            _ => return false,
        };

        if delta < 0 {
            *slot = slot.saturating_sub(delta.unsigned_abs());
        } else {
            *slot = slot.saturating_add(delta as u8);
        }

        true
    }
}

impl From<Special> for ActorAttributes {
    fn from(value: Special) -> Self {
        Self {
            strength: value.strength,
            perception: value.perception,
            endurance: value.endurance,
            charisma: value.charisma,
            intelligence: value.intelligence,
            agility: value.agility,
            luck: value.luck,
        }
    }
}

impl From<ActorAttributes> for Special {
    fn from(value: ActorAttributes) -> Self {
        let ActorAttributes {
            strength,
            perception,
            endurance,
            charisma,
            intelligence,
            agility,
            luck,
        } = value;

        Self {
            strength,
            perception,
            endurance,
            charisma,
            intelligence,
            agility,
            luck,
        }
    }
}
