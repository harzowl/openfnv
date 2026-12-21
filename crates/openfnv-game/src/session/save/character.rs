//! Conversion between runtime character state and saved character state.

use openfnv_data::ActorAttributes;
use openfnv_save::{
    CharacterProgression, SaveCharacterState, SavedAppearance, SavedSex, SavedSpecial,
};

use crate::character::{Appearance, CharacterRestore, CharacterSheet, Sex, Skill, Special};

/// Converts runtime character state into the save document representation.
pub(crate) fn save_character(sheet: &CharacterSheet) -> SaveCharacterState {
    let special = ActorAttributes::from(*sheet.special());
    let appearance = *sheet.appearance();

    SaveCharacterState {
        progression: CharacterProgression {
            name: sheet.name().to_string(),
            hardcore: sheet.hardcore(),
            level: sheet.level(),
            xp: sheet.xp(),
        },
        sex: match sheet.sex() {
            Sex::Male => SavedSex::Male,
            Sex::Female => SavedSex::Female,
        },
        race: Some(sheet.race()),
        special: SavedSpecial::from(special),
        tags: sheet.tag_actor_values(),
        traits: sheet.traits().to_vec(),
        appearance: SavedAppearance::from(appearance),
    }
}

/// Restores runtime character state from a saved character block.
pub(crate) fn restore_character(saved: &SaveCharacterState) -> CharacterSheet {
    let special = Special::from(saved.special.attributes);
    let tags = saved
        .tags
        .iter()
        .filter_map(|value| Skill::from_actor_value(*value))
        .collect();
    let sex = match saved.sex {
        SavedSex::Male => Sex::Male,
        SavedSex::Female => Sex::Female,
    };
    let appearance = Appearance::from(saved.appearance);

    CharacterSheet::restore(CharacterRestore {
        progression: saved.progression.clone(),
        sex,
        race: saved.race.unwrap_or_else(CharacterSheet::default_race),
        special,
        tags,
        traits: saved.traits.clone(),
        appearance,
    })
}
