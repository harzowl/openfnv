//! Saved player identity, SPECIAL attributes and appearance records.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::ActorValue;
use openfnv_data::{ActorAttributes, ByteRgba};
use serde::{Deserialize, Serialize};

/// Saved player sex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SavedSex {
    /// Male player.
    #[default]
    Male,

    /// Female player.
    Female,
}

/// Saved seven SPECIAL attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavedSpecial {
    /// Shared SPECIAL attribute values.
    pub attributes: ActorAttributes,
}

impl Deref for SavedSpecial {
    type Target = ActorAttributes;

    fn deref(&self) -> &Self::Target {
        &self.attributes
    }
}

impl DerefMut for SavedSpecial {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.attributes
    }
}

impl From<ActorAttributes> for SavedSpecial {
    fn from(attributes: ActorAttributes) -> Self {
        Self { attributes }
    }
}

impl From<SavedSpecial> for ActorAttributes {
    fn from(saved: SavedSpecial) -> Self {
        saved.attributes
    }
}

/// Saved face preset and skin tone indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AppearancePreset {
    /// Selected face preset index.
    #[serde(default)]
    pub face_preset: u16,

    /// Selected skin tone index.
    #[serde(default)]
    pub skin_tone: u8,
}

/// Saved committed appearance preset selections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedAppearance {
    /// Selected face preset and skin tone indices.
    #[serde(flatten)]
    pub preset: AppearancePreset,

    /// Selected hair style form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub hair_style: Option<FormId>,

    /// Hair colour as packed red, green, blue and alpha bytes.
    #[serde(default, with = "crate::serde_fields::byte_rgba")]
    pub hair_color: ByteRgba,

    /// Selected eye colour form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub eye_color: Option<FormId>,
}

impl Deref for SavedAppearance {
    type Target = AppearancePreset;

    fn deref(&self) -> &Self::Target {
        &self.preset
    }
}

impl DerefMut for SavedAppearance {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.preset
    }
}

/// Saved player name, Hardcore mode, level and experience progression.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterProgression {
    /// Player full name.
    #[serde(default)]
    pub name: String,

    /// Whether Hardcore survival mechanics are enabled.
    #[serde(default)]
    pub hardcore: bool,

    /// Character level.
    #[serde(default)]
    pub level: u32,

    /// Current experience points.
    #[serde(default)]
    pub xp: u32,
}

/// Saved player identity, character creation and progression state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveCharacterState {
    /// Player name, Hardcore mode, level and experience.
    #[serde(flatten)]
    pub progression: CharacterProgression,

    /// Player sex.
    #[serde(default)]
    pub sex: SavedSex,

    /// Player race form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub race: Option<FormId>,

    /// Allocated SPECIAL attributes.
    #[serde(default)]
    pub special: SavedSpecial,

    /// Committed tag skills in selection order.
    #[serde(default, with = "crate::serde_fields::actor_value_list")]
    pub tags: Vec<ActorValue>,

    /// Selected trait perk forms.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub traits: Vec<FormId>,

    /// Committed appearance preset selections.
    #[serde(default)]
    pub appearance: SavedAppearance,
}

impl Deref for SaveCharacterState {
    type Target = CharacterProgression;

    fn deref(&self) -> &Self::Target {
        &self.progression
    }
}

impl DerefMut for SaveCharacterState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.progression
    }
}

impl Default for SaveCharacterState {
    fn default() -> Self {
        Self {
            progression: CharacterProgression::default(),
            sex: SavedSex::Male,
            race: None,
            special: SavedSpecial::default(),
            tags: Vec::new(),
            traits: Vec::new(),
            appearance: SavedAppearance::default(),
        }
    }
}

impl SaveCharacterState {
    /// Returns whether every field is at its default empty value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.progression == CharacterProgression::default()
            && self.sex == SavedSex::Male
            && self.race.is_none()
            && self.special == SavedSpecial::default()
            && self.tags.is_empty()
            && self.traits.is_empty()
            && self.appearance == SavedAppearance::default()
    }
}
