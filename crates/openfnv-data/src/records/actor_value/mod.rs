//! Actor-value identifiers shared by records, script commands and the console.

mod names;
mod table;

pub use table::ActorValue;

impl ActorValue {
    /// Returns the engine index used by compiled actor-value operands.
    #[must_use]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Resolves an engine index, returning `None` outside the 77-value table.
    #[must_use]
    pub fn from_index(index: i32) -> Option<Self> {
        usize::try_from(index)
            .ok()
            .and_then(|slot| Self::ALL.get(slot).copied())
    }

    /// Returns whether a console or script command may change this value.
    ///
    /// Karma and experience point totals carry the no-modify script flag in
    /// the engine registry and are rejected by actor-value commands.
    #[must_use]
    pub const fn is_modifiable(self) -> bool {
        !matches!(self, Self::Karma | Self::Xp)
    }

    /// Returns whether this value is one of the seven SPECIAL attributes.
    #[must_use]
    pub const fn is_attribute(self) -> bool {
        matches!(
            self,
            Self::Strength
                | Self::Perception
                | Self::Endurance
                | Self::Charisma
                | Self::Intelligence
                | Self::Agility
                | Self::Luck
        )
    }

    /// Returns whether this value is one of the fourteen `DNAM` skills.
    #[must_use]
    pub const fn is_skill(self) -> bool {
        matches!(
            self,
            Self::Barter
                | Self::BigGuns
                | Self::EnergyWeapons
                | Self::Explosives
                | Self::Lockpick
                | Self::Medicine
                | Self::MeleeWeapons
                | Self::Repair
                | Self::Science
                | Self::Guns
                | Self::Sneak
                | Self::Speech
                | Self::Survival
                | Self::Unarmed
        )
    }
}
