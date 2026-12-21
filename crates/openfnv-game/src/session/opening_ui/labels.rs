//! Display labels shared by opening modals and character-creation screens.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use crate::character::Sex;

use super::FormOption;

/// Converts an appearance preset index to a display label.
#[must_use]
pub fn face_preset_label(index: u16) -> String {
    format!("Face Preset {}", index + 1)
}

/// Returns a display label for the selected race form.
#[must_use]
pub fn race_label(races: &[FormOption], race: FormId) -> String {
    races
        .iter()
        .find(|option| option.form == race)
        .map(|option| option.label.clone())
        .unwrap_or_else(|| "Caucasian".to_string())
}

/// Returns a display label for one hair style selection.
#[must_use]
pub fn hair_style_label(options: &[FormOption], selected: Option<FormId>) -> String {
    option_label(options, selected, "Short")
}

/// Returns a display label for one eye colour selection.
#[must_use]
pub fn eye_color_label(options: &[FormOption], selected: Option<FormId>) -> String {
    option_label(options, selected, "Default")
}

/// Returns the display label of one selected appearance option.
fn option_label(options: &[FormOption], selected: Option<FormId>, fallback: &str) -> String {
    options
        .iter()
        .find(|option| Some(option.form) == selected)
        .or_else(|| options.first())
        .map(|option| option.label.clone())
        .unwrap_or_else(|| fallback.to_string())
}

/// Returns the skin tone label for one preset index.
#[must_use]
pub fn skin_tone_label(index: u8) -> &'static str {
    match index {
        0 => "Fair",
        1 => "Light",
        2 => "Medium",
        3 => "Tan",
        4 => "Olive",
        _ => "Deep",
    }
}

/// Returns the SPECIAL attribute corresponding to one allocator row.
#[must_use]
pub const fn special_attribute(row: usize) -> Option<ActorValue> {
    Some(match row {
        0 => ActorValue::Strength,
        1 => ActorValue::Perception,
        2 => ActorValue::Endurance,
        3 => ActorValue::Charisma,
        4 => ActorValue::Intelligence,
        5 => ActorValue::Agility,
        6 => ActorValue::Luck,
        _ => return None,
    })
}

/// Returns a SPECIAL attribute's label.
#[must_use]
pub const fn special_label(attribute: ActorValue) -> &'static str {
    match attribute {
        ActorValue::Strength => "Strength",
        ActorValue::Perception => "Perception",
        ActorValue::Endurance => "Endurance",
        ActorValue::Charisma => "Charisma",
        ActorValue::Intelligence => "Intelligence",
        ActorValue::Agility => "Agility",
        ActorValue::Luck => "Luck",
        _ => "",
    }
}

/// Returns the sex label for the creation screen.
#[must_use]
pub const fn sex_label(sex: Sex) -> &'static str {
    sex.label()
}
