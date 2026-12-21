//! Character sheet identity, creation limits and starting calculations.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, GameSettingValue};
use openfnv_world::World;

use super::appearance::Appearance;
use super::sex::Sex;
use super::skill::Skill;
use super::special::Special;
use super::{DEFAULT_NAME, DEFAULT_RACE, MAX_NAME_BYTES, PLAYER_BASE, TAG_COUNT, TRAIT_MAX};

/// Saved character fields passed to [`CharacterSheet::restore`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CharacterRestore {
    /// Saved player name before validation cleanup.
    pub(crate) name: String,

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

    /// Saved Hardcore mode flag.
    pub(crate) hardcore: bool,

    /// Saved experience level.
    pub(crate) level: u32,

    /// Saved experience points.
    pub(crate) xp: u32,

    /// Saved appearance preset selections.
    pub(crate) appearance: Appearance,
}

/// The SPECIAL attribute farthest from the neutral 5.5 midpoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtremeSpecial {
    /// Attribute whose allocation deviates most from 5.5.
    pub attribute: ActorValue,

    /// Signed deviation from the neutral 5.5 midpoint in SPECIAL points.
    pub deviation: f32,
}

/// One player character's creation and identity state.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSheet {
    /// Player full name shown in dialogs and save headers.
    name: String,

    /// Player sex selected in the Reflectron.
    sex: Sex,

    /// Selected playable race form.
    race: FormId,

    /// Allocated SPECIAL attribute values.
    special: Special,

    /// Tagged skills in selection order.
    tags: Vec<Skill>,

    /// Selected trait perk forms.
    traits: Vec<FormId>,

    /// Whether Hardcore survival rules are enabled.
    hardcore: bool,

    /// Character experience level, starting at one.
    level: u32,

    /// Accumulated experience points.
    xp: u32,

    /// Appearance preset selections from character creation.
    appearance: Appearance,
}

#[bon::bon]
impl CharacterSheet {
    /// Creates a new level-one character with default identity and SPECIAL.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn create(name: impl Into<String>, default_race: FormId) -> Self {
        Self {
            name: name.into(),
            sex: Sex::Male,
            race: default_race,
            special: Special::default(),
            tags: Vec::new(),
            traits: Vec::new(),
            hardcore: false,
            level: 1,
            xp: 0,
            appearance: Appearance::default(),
        }
    }

    /// Restores a complete character state from save data.
    ///
    /// Invalid name text falls back to the retail default name, and the
    /// selectable tag and trait lists keep their saved order up to the model
    /// limits. Used only by save restoration.
    #[must_use]
    pub(crate) fn restore(state: CharacterRestore) -> Self {
        let name = if Self::valid_name(&state.name) {
            state.name
        } else {
            DEFAULT_NAME.to_string()
        };
        let mut tags = state.tags;

        tags.truncate(TAG_COUNT);
        tags.dedup();

        let mut traits = state.traits;

        traits.truncate(TRAIT_MAX);

        Self {
            name,
            sex: state.sex,
            race: state.race,
            special: state.special,
            tags,
            traits,
            hardcore: state.hardcore,
            level: state.level.max(1),
            xp: state.xp,
            appearance: state.appearance,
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
        &self.name
    }

    /// Replaces the name when it passes the name-entry validation.
    pub fn set_name(&mut self, name: impl Into<String>) -> bool {
        let name = name.into();

        if !Self::valid_name(&name) {
            return false;
        }

        self.name = name;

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
        self.sex
    }

    /// Sets the player sex.
    pub fn set_sex(&mut self, sex: Sex) {
        self.sex = sex;
    }

    /// Returns the selected race form.
    #[must_use]
    pub const fn race(&self) -> FormId {
        self.race
    }

    /// Selects a playable race form.
    pub fn set_race(&mut self, race: FormId) {
        self.race = race;
    }

    /// Returns the current SPECIAL allocation.
    #[must_use]
    pub const fn special(&self) -> &Special {
        &self.special
    }

    /// Returns the mutable SPECIAL allocation for the creation screen.
    #[must_use]
    pub fn special_mut(&mut self) -> &mut Special {
        &mut self.special
    }

    /// Returns the committed tag skills in selection order.
    #[must_use]
    pub fn tags(&self) -> &[Skill] {
        &self.tags
    }

    /// Returns tagged skills converted to actor-value indices in slot order.
    pub(crate) fn tag_actor_values(&self) -> Vec<ActorValue> {
        self.tags.iter().map(|skill| skill.actor_value()).collect()
    }

    /// Returns whether a skill is tagged.
    #[must_use]
    pub fn is_tagged(&self, skill: Skill) -> bool {
        self.tags.contains(&skill)
    }

    /// Toggles one tag skill while keeping the three-tag maximum.
    pub fn toggle_tag(&mut self, skill: Skill) -> bool {
        if let Some(index) = self.tags.iter().position(|entry| *entry == skill) {
            self.tags.remove(index);

            return true;
        }

        if self.tags.len() >= TAG_COUNT {
            return false;
        }

        self.tags.push(skill);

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

        self.tags = tags.to_vec();

        true
    }

    /// Clears all selected tag skills.
    pub fn reset_tags(&mut self) {
        self.tags.clear();
    }

    /// Returns whether all three tag points are assigned.
    #[must_use]
    pub fn tags_complete(&self) -> bool {
        self.tags.len() == TAG_COUNT
    }

    /// Returns the selected trait perk forms.
    #[must_use]
    pub fn traits(&self) -> &[FormId] {
        &self.traits
    }

    /// Returns whether a trait is selected.
    #[must_use]
    pub fn has_trait(&self, trait_id: FormId) -> bool {
        self.traits.contains(&trait_id)
    }

    /// Toggles one trait up to the two-trait maximum.
    pub fn toggle_trait(&mut self, trait_id: FormId) -> bool {
        if let Some(index) = self.traits.iter().position(|entry| *entry == trait_id) {
            self.traits.remove(index);

            return true;
        }

        if self.traits.len() >= TRAIT_MAX {
            return false;
        }

        self.traits.push(trait_id);

        true
    }

    /// Clears all selected traits.
    pub fn reset_traits(&mut self) {
        self.traits.clear();
    }

    /// Returns whether Hardcore mode is enabled.
    #[must_use]
    pub const fn hardcore(&self) -> bool {
        self.hardcore
    }

    /// Enables or disables Hardcore survival rules.
    pub fn set_hardcore(&mut self, enabled: bool) {
        self.hardcore = enabled;
    }

    /// Returns the character experience level, starting at one.
    #[must_use]
    pub const fn level(&self) -> u32 {
        self.level
    }

    /// Returns current experience points.
    #[must_use]
    pub const fn xp(&self) -> u32 {
        self.xp
    }

    /// Returns the committed appearance selections.
    #[must_use]
    pub const fn appearance(&self) -> &Appearance {
        &self.appearance
    }

    /// Replaces the committed appearance preset selections.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
    }

    /// Replaces the selected trait perks up to the two-trait limit.
    pub fn set_traits(&mut self, traits: &[FormId]) {
        self.traits = traits.iter().copied().take(TRAIT_MAX).collect();
    }

    /// Returns mutable appearance selections for the preview screen.
    #[must_use]
    pub fn appearance_mut(&mut self) -> &mut Appearance {
        &mut self.appearance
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
            deviation: self.special.intelligence as f32 - 5.5,
        };
        let mut magnitude = best.deviation.abs();

        for attribute in order.into_iter().skip(1) {
            let value = self.special.get(attribute).map_or(0.0, f32::from) - 5.5;
            let next = value.abs();

            if next > magnitude {
                magnitude = next;
                best = ExtremeSpecial {
                    attribute,
                    deviation: value,
                };
            }
        }

        best
    }
}
