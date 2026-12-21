//! Character sheet identity, creation limits and starting calculations.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, GameSettingValue};
use openfnv_save::CharacterProgression;
use openfnv_world::World;

use super::appearance::Appearance;
use super::sex::Sex;
use super::skill::Skill;
use super::special::Special;
use super::{DEFAULT_NAME, DEFAULT_RACE, MAX_NAME_BYTES, PLAYER_BASE, TAG_COUNT, TRAIT_MAX};

/// Shared character identity, SPECIAL, skills, traits and appearance fields.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CharacterFields {
    /// Player name, Hardcore mode, level and experience progression.
    pub(crate) progression: CharacterProgression,

    /// Saved player sex selection.
    pub(crate) sex: Sex,

    /// Saved playable race form.
    pub(crate) race: FormId,

    /// Saved SPECIAL allocation.
    pub(crate) special: Special,

    /// Saved tag skills converted from actor values.
    pub(crate) tags: Vec<Skill>,

    /// Saved trait perk forms.
    pub(crate) traits: Vec<FormId>,

    /// Saved appearance preset selections.
    pub(crate) appearance: Appearance,
}

/// Saved character fields passed to [`CharacterSheet::restore`].
pub(crate) type CharacterRestore = CharacterFields;

/// Signed deviation from the neutral SPECIAL midpoint.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpecialDeviation {
    /// Signed deviation from the neutral 5.5 midpoint in SPECIAL points.
    pub deviation: f32,
}

/// The SPECIAL attribute farthest from the neutral 5.5 midpoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtremeSpecial {
    /// Attribute whose allocation deviates most from 5.5.
    pub attribute: ActorValue,

    /// Signed deviation from the neutral midpoint.
    pub offset: SpecialDeviation,
}

impl std::ops::Deref for ExtremeSpecial {
    type Target = SpecialDeviation;

    fn deref(&self) -> &Self::Target {
        &self.offset
    }
}

impl std::ops::DerefMut for ExtremeSpecial {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.offset
    }
}

/// One player character's creation and identity state.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSheet {
    /// Shared identity, progression, SPECIAL, skill, trait and appearance fields.
    fields: CharacterFields,
}

#[bon::bon]
impl CharacterSheet {
    /// Creates a new level-one character with default identity and SPECIAL.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn create(name: impl Into<String>, default_race: FormId) -> Self {
        Self {
            fields: CharacterFields {
                progression: CharacterProgression {
                    name: name.into(),
                    hardcore: false,
                    level: 1,
                    xp: 0,
                },
                sex: Sex::Male,
                race: default_race,
                special: Special::default(),
                tags: Vec::new(),
                traits: Vec::new(),
                appearance: Appearance::default(),
            },
        }
    }

    /// Restores a complete character state from save data.
    ///
    /// Invalid name text falls back to the retail default name, and the
    /// selectable tag and trait lists keep their saved order up to the model
    /// limits. Used only by save restoration.
    #[must_use]
    pub(crate) fn restore(state: CharacterRestore) -> Self {
        let CharacterFields {
            mut progression,
            sex,
            race,
            special,
            mut tags,
            mut traits,
            appearance,
        } = state;
        progression.name = if Self::valid_name(&progression.name) {
            progression.name
        } else {
            DEFAULT_NAME.to_string()
        };
        progression.level = progression.level.max(1);
        tags.truncate(TAG_COUNT);
        tags.dedup();
        traits.truncate(TRAIT_MAX);

        Self {
            fields: CharacterFields {
                progression,
                sex,
                race,
                special,
                tags,
                traits,
                appearance,
            },
        }
    }

    /// Creates the default Courier identity from loaded game settings.
    #[must_use]
    pub fn for_world(world: &World) -> Self {
        let name = world
            .game_setting_value("sDefaultPlayerName")
            .and_then(|value| match value {
                GameSettingValue::String { value } => Some(value),
                _ => None,
            })
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_NAME.to_string());

        Self::builder()
            .name(name)
            .default_race(DEFAULT_RACE)
            .build()
    }

    /// Returns the player base actor form.
    #[must_use]
    pub const fn player_base() -> FormId {
        PLAYER_BASE
    }

    /// Returns the default player race.
    #[must_use]
    pub const fn default_race() -> FormId {
        DEFAULT_RACE
    }

    /// Returns the current player name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.fields.progression.name
    }

    /// Replaces the name when it passes the name-entry validation.
    pub fn set_name(&mut self, name: impl Into<String>) -> bool {
        let name = name.into();

        if !Self::valid_name(&name) {
            return false;
        }

        self.fields.progression.name = name;

        true
    }

    /// Returns whether a name is accepted by the name-entry UI.
    ///
    /// Names must contain a non-whitespace character, stay within the text
    /// input limit and exclude the two retail forbidden characters `\` and `~`.
    #[must_use]
    pub fn valid_name(name: &str) -> bool {
        !name.trim().is_empty()
            && name.len() <= MAX_NAME_BYTES
            && !name.contains('\\')
            && !name.contains('~')
    }

    /// Returns the player sex.
    #[must_use]
    pub const fn sex(&self) -> Sex {
        self.fields.sex
    }

    /// Sets the player sex.
    pub fn set_sex(&mut self, sex: Sex) {
        self.fields.sex = sex;
    }

    /// Returns the selected race form.
    #[must_use]
    pub const fn race(&self) -> FormId {
        self.fields.race
    }

    /// Selects a playable race form.
    pub fn set_race(&mut self, race: FormId) {
        self.fields.race = race;
    }

    /// Returns the current SPECIAL allocation.
    #[must_use]
    pub const fn special(&self) -> &Special {
        &self.fields.special
    }

    /// Returns the mutable SPECIAL allocation for the creation screen.
    #[must_use]
    pub fn special_mut(&mut self) -> &mut Special {
        &mut self.fields.special
    }

    /// Returns the committed tag skills in selection order.
    #[must_use]
    pub fn tags(&self) -> &[Skill] {
        &self.fields.tags
    }

    /// Returns tagged skills converted to actor-value indices in slot order.
    pub(crate) fn tag_actor_values(&self) -> Vec<ActorValue> {
        self.fields
            .tags
            .iter()
            .map(|skill| skill.actor_value())
            .collect()
    }

    /// Returns whether a skill is tagged.
    #[must_use]
    pub fn is_tagged(&self, skill: Skill) -> bool {
        self.fields.tags.contains(&skill)
    }

    /// Toggles one tag skill while keeping the three-tag maximum.
    pub fn toggle_tag(&mut self, skill: Skill) -> bool {
        if let Some(index) = self.fields.tags.iter().position(|entry| *entry == skill) {
            self.fields.tags.remove(index);

            return true;
        }

        if self.fields.tags.len() >= TAG_COUNT {
            return false;
        }

        self.fields.tags.push(skill);

        true
    }

    /// Replaces the tagged skills when there are exactly three distinct skills.
    pub fn set_tags(&mut self, tags: &[Skill]) -> bool {
        let mut unique = tags.to_vec();

        unique.sort();
        unique.dedup();

        if tags.len() != TAG_COUNT || unique.len() != TAG_COUNT {
            return false;
        }

        self.fields.tags = tags.to_vec();

        true
    }

    /// Clears all selected tag skills.
    pub fn reset_tags(&mut self) {
        self.fields.tags.clear();
    }

    /// Returns whether all three tag points are assigned.
    #[must_use]
    pub fn tags_complete(&self) -> bool {
        self.fields.tags.len() == TAG_COUNT
    }

    /// Returns the selected trait perk forms.
    #[must_use]
    pub fn traits(&self) -> &[FormId] {
        &self.fields.traits
    }

    /// Returns whether a trait is selected.
    #[must_use]
    pub fn has_trait(&self, trait_id: FormId) -> bool {
        self.fields.traits.contains(&trait_id)
    }

    /// Toggles one trait up to the two-trait maximum.
    pub fn toggle_trait(&mut self, trait_id: FormId) -> bool {
        if let Some(index) = self
            .fields
            .traits
            .iter()
            .position(|entry| *entry == trait_id)
        {
            self.fields.traits.remove(index);

            return true;
        }

        if self.fields.traits.len() >= TRAIT_MAX {
            return false;
        }

        self.fields.traits.push(trait_id);

        true
    }

    /// Clears all selected traits.
    pub fn reset_traits(&mut self) {
        self.fields.traits.clear();
    }

    /// Returns whether Hardcore mode is enabled.
    #[must_use]
    pub const fn hardcore(&self) -> bool {
        self.fields.progression.hardcore
    }

    /// Enables or disables Hardcore survival rules.
    pub fn set_hardcore(&mut self, enabled: bool) {
        self.fields.progression.hardcore = enabled;
    }

    /// Returns the character experience level, starting at one.
    #[must_use]
    pub const fn level(&self) -> u32 {
        self.fields.progression.level
    }

    /// Returns current experience points.
    #[must_use]
    pub const fn xp(&self) -> u32 {
        self.fields.progression.xp
    }

    /// Returns the committed appearance selections.
    #[must_use]
    pub const fn appearance(&self) -> &Appearance {
        &self.fields.appearance
    }

    /// Replaces the committed appearance preset selections.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.fields.appearance = appearance;
    }

    /// Replaces the selected trait perks up to the two-trait limit.
    pub fn set_traits(&mut self, traits: &[FormId]) {
        self.fields.traits = traits.iter().copied().take(TRAIT_MAX).collect();
    }

    /// Returns mutable appearance selections for the preview screen.
    #[must_use]
    pub fn appearance_mut(&mut self) -> &mut Appearance {
        &mut self.fields.appearance
    }

    /// Returns the most extreme SPECIAL attribute and its signed deviation.
    ///
    /// Ties keep the earlier attribute in the script's comparison order:
    /// Intelligence, Luck, Strength, Endurance, Charisma, Perception, Agility.
    #[must_use]
    pub fn most_extreme_special(&self) -> ExtremeSpecial {
        let order = [
            ActorValue::Intelligence,
            ActorValue::Luck,
            ActorValue::Strength,
            ActorValue::Endurance,
            ActorValue::Charisma,
            ActorValue::Perception,
            ActorValue::Agility,
        ];
        let mut best = ExtremeSpecial {
            attribute: ActorValue::Intelligence,
            offset: SpecialDeviation {
                deviation: self.fields.special.intelligence as f32 - 5.5,
            },
        };
        let mut magnitude = best.deviation.abs();

        for attribute in order.into_iter().skip(1) {
            let value = self.fields.special.get(attribute).map_or(0.0, f32::from) - 5.5;
            let next = value.abs();

            if next > magnitude {
                magnitude = next;
                best = ExtremeSpecial {
                    attribute,
                    offset: SpecialDeviation { deviation: value },
                };
            }
        }

        best
    }
}
