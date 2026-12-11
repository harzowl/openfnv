//! Difficulty damage multipliers.

use bevy::prelude::*;

/// The five shipped difficulty settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Resource)]
pub enum Difficulty {
    /// Very Easy.
    VeryEasy,

    /// Easy.
    Easy,

    /// Normal.
    #[default]
    Normal,

    /// Hard.
    Hard,

    /// Very Hard.
    VeryHard,
}

impl Difficulty {
    /// Converts the settings value to a difficulty.
    #[must_use]
    pub const fn from_setting(value: u8) -> Self {
        match value {
            0 => Self::VeryEasy,
            1 => Self::Easy,
            2 => Self::Normal,
            3 => Self::Hard,
            _ => Self::VeryHard,
        }
    }

    /// Multiplier on player damage to enemies.
    #[must_use]
    pub const fn player_damage(self) -> f32 {
        match self {
            Self::VeryEasy => 2.0,
            Self::Easy => 1.5,
            Self::Normal => 1.0,
            Self::Hard => 0.75,
            Self::VeryHard => 0.5,
        }
    }

    /// Multiplier on enemy damage to the player.
    #[must_use]
    pub const fn incoming_damage(self) -> f32 {
        match self {
            Self::VeryEasy => 0.5,
            Self::Easy => 0.75,
            Self::Normal => 1.0,
            Self::Hard => 1.5,
            Self::VeryHard => 2.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_is_neutral_both_ways() {
        assert!((Difficulty::Normal.player_damage() - 1.0).abs() < 0.001);
        assert!((Difficulty::Normal.incoming_damage() - 1.0).abs() < 0.001);
    }

    #[test]
    fn very_easy_and_very_hard_mirror_each_other() {
        assert!((Difficulty::VeryEasy.player_damage() - 2.0).abs() < 0.001);
        assert!((Difficulty::VeryHard.player_damage() - 0.5).abs() < 0.001);
        assert!((Difficulty::VeryEasy.incoming_damage() - 0.5).abs() < 0.001);
        assert!((Difficulty::VeryHard.incoming_damage() - 2.0).abs() < 0.001);
    }
}
