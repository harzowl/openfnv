//! Conversion between runtime character state and saved character state.

use openfnv_save::{SaveCharacterState, SavedAppearance, SavedSex, SavedSpecial};

use crate::character::{Appearance, CharacterRestore, CharacterSheet, Sex, Skill, Special};

/// Converts runtime character state into the save document representation.
pub(crate) fn save_character(sheet: &CharacterSheet) -> SaveCharacterState {
    let special = sheet.special();
    let appearance = sheet.appearance();

    SaveCharacterState {
        name: sheet.name().to_string(),
        sex: match sheet.sex() {
            Sex::Male => SavedSex::Male,
            Sex::Female => SavedSex::Female,
        },
        race: Some(sheet.race()),
        special: SavedSpecial {
            strength: special.strength,
            perception: special.perception,
            endurance: special.endurance,
            charisma: special.charisma,
            intelligence: special.intelligence,
            agility: special.agility,
            luck: special.luck,
        },
        tags: sheet.tag_actor_values(),
        traits: sheet.traits().to_vec(),
        xp: sheet.xp(),
        hardcore: sheet.hardcore(),
        level: sheet.level(),
        appearance: SavedAppearance {
            face_preset: appearance.face_preset,
            hair_style: appearance.hair_style,
            hair_color: appearance.hair_color,
            eye_color: appearance.eye_color,
            skin_tone: appearance.skin_tone,
        },
    }
}

/// Restores runtime character state from a saved character block.
pub(crate) fn restore_character(saved: &SaveCharacterState) -> CharacterSheet {
    let special = Special {
        strength: saved.special.strength,
        perception: saved.special.perception,
        endurance: saved.special.endurance,
        charisma: saved.special.charisma,
        intelligence: saved.special.intelligence,
        agility: saved.special.agility,
        luck: saved.special.luck,
    };
    let tags = saved
        .tags
        .iter()
        .filter_map(|value| Skill::from_actor_value(*value))
        .collect();
    let sex = match saved.sex {
        SavedSex::Male => Sex::Male,
        SavedSex::Female => Sex::Female,
    };
    let appearance = Appearance {
        face_preset: saved.appearance.face_preset,
        hair_style: saved.appearance.hair_style,
        hair_color: saved.appearance.hair_color,
        eye_color: saved.appearance.eye_color,
        skin_tone: saved.appearance.skin_tone,
    };

    CharacterSheet::restore(CharacterRestore {
        name: saved.name.clone(),
        sex,
        race: saved.race.unwrap_or_else(CharacterSheet::default_race),
        special,
        tags,
        traits: saved.traits.clone(),
        hardcore: saved.hardcore,
        level: saved.level,
        xp: saved.xp,
        appearance,
    })
}
