//! Player sex values and script flag conversion.

/// Player sex as shown in character creation and engine queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Sex {
    /// Male player (`Player.SexChange male`).
    #[default]
    Male,

    /// Female player (`Player.SexChange female`).
    Female,
}

impl Sex {
    /// Returns the engine sex code (`0` male, `1` female).
    #[must_use]
    pub const fn code(self) -> i32 {
        match self {
            Self::Male => 0,
            Self::Female => 1,
        }
    }

    /// Returns whether this is the female sex.
    #[must_use]
    pub const fn is_female(self) -> bool {
        matches!(self, Self::Female)
    }

    /// Returns the label used by the creation screen and dialogue.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
        }
    }

    /// Converts a script `SexChange` male flag to a sex.
    #[must_use]
    pub const fn from_male_flag(is_male: bool) -> Self {
        if is_male { Self::Male } else { Self::Female }
    }
}
