//! Player identity, character-creation state and derived starting values.
//!
//! The model is Bevy-free so the creation screens, script runtime and save
//! layer all share one source for SPECIAL allocation, tag skills, traits and
//! starting derived stats.

use openfnv_core::FormId;

mod appearance;
mod sex;
mod sheet;
mod skill;
mod special;
mod stats;

#[cfg(test)]
mod tests;

pub use appearance::Appearance;
pub use sex::Sex;
pub(crate) use sheet::CharacterRestore;
pub use sheet::{CharacterSheet, ExtremeSpecial, SpecialDeviation};
pub use skill::{CombatSkillValues, GeneralSkillValues, Skill, SkillSheet};
pub use special::Special;
pub(crate) use stats::game_setting_or;
pub use stats::{DerivedStats, StatSettings};

/// Player base actor form in `FalloutNV.esm`.
const PLAYER_BASE: FormId = FormId::from_raw(0x0000_0007);

/// Default playable human race (`Caucasian`) in `FalloutNV.esm`.
const DEFAULT_RACE: FormId = FormId::from_raw(0x0000_0019);

/// Retail default name fallback when `sDefaultPlayerName` is not loaded.
const DEFAULT_NAME: &str = "Courier";

/// Number of skills that must be tagged.
const TAG_COUNT: usize = 3;

/// Maximum number of traits selectable on the trait form.
const TRAIT_MAX: usize = 2;

/// Maximum accepted UTF-8 bytes for a player name.
const MAX_NAME_BYTES: usize = 32;
