//! Unit tests for character creation, allocation and derived start stats.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, ByteRgba};
use openfnv_world::World;

use super::*;
use crate::tests::add_setting;

/// Builds a level-one character sheet for tests.
fn sheet(name: &str, default_race: FormId) -> CharacterSheet {
    CharacterSheet::builder()
        .name(name)
        .default_race(default_race)
        .build()
}

/// Builds settings with the retail plugin GMST overrides.
fn retail_settings() -> StatSettings {
    let mut world = World::new();

    for (raw, name, value) in [
        (0x100, "fAVDTagSkillBonus", 15.0),
        (0x101, "fAVDHealthEnduranceMult", 20.0),
        (0x102, "fAVDHealthEnduranceOffset", 0.0),
        (0x103, "fAVDHealthLevelMult", 5.0),
        (0x104, "fAVDActionPointsMult", 3.0),
        (0x105, "fAVDActionPointsBase", 65.0),
        (0x106, "fAVDCarryWeightMult", 10.0),
        (0x107, "fAVDCarryWeightsBase", 150.0),
        (0x108, "fAVDCritLuckBase", 0.0),
        (0x109, "fAVDMeleeDamageStrengthMult", 0.5),
        (0x10a, "fAVDMeleeDamageStrengthOffset", 0.0),
        (0x110, "fAVDSkillBarterBase", 2.0),
        (0x111, "fAVDSkillEnergyWeaponsBase", 2.0),
        (0x112, "fAVDSkillExplosivesBase", 2.0),
        (0x113, "fAVDSkillLockpickBase", 2.0),
        (0x114, "fAVDSkillMedicineBase", 2.0),
        (0x115, "fAVDSkillMeleeWeaponsBase", 2.0),
        (0x116, "fAVDSkillRepairBase", 2.0),
        (0x117, "fAVDSkillScienceBase", 2.0),
        (0x118, "fAVDSkillSmallGunsBase", 2.0),
        (0x119, "fAVDSkillSneakBase", 2.0),
        (0x11a, "fAVDSkillSpeechBase", 2.0),
        (0x11b, "fAVDSkillSurvivalBase", 2.0),
        (0x11c, "fAVDSkillUnarmedBase", 2.0),
    ] {
        let value: f32 = value;
        add_setting(&mut world, raw, name, value.to_le_bytes().to_vec());
    }

    StatSettings::from_world(&world)
}

#[test]
fn special_allocator_enforces_budget_bounds_and_reset() {
    let mut special = Special::default();

    assert_eq!(special.total(), 35);
    assert_eq!(special.remaining(), 5);

    for _ in 0..5 {
        assert!(special.increase(ActorValue::Luck));
    }

    assert_eq!(special.luck, 10);
    assert_eq!(special.remaining(), 0);
    assert!(!special.increase(ActorValue::Strength));
    assert!(special.is_complete());

    special.reset();
    assert_eq!(special, Special::default());
    assert!(!special.is_complete());

    for _ in 0..4 {
        assert!(special.decrease(ActorValue::Charisma));
    }

    assert_eq!(special.charisma, 1);
    assert!(!special.decrease(ActorValue::Charisma));
}

#[test]
fn validates_names_and_enforces_tag_and_trait_limits() {
    assert!(CharacterSheet::valid_name("Courier"));
    assert!(!CharacterSheet::valid_name("   "));
    assert!(!CharacterSheet::valid_name("Bad\\Name"));
    assert!(!CharacterSheet::valid_name("Bad~Name"));

    let mut sheet = sheet("Courier", CharacterSheet::default_race());

    assert!(sheet.set_name("Vault Dweller"));
    assert!(!sheet.set_name(" "));
    assert_eq!(sheet.name(), "Vault Dweller");

    assert!(sheet.toggle_tag(Skill::Guns));
    assert!(sheet.toggle_tag(Skill::Lockpick));
    assert!(sheet.toggle_tag(Skill::Speech));
    assert!(!sheet.toggle_tag(Skill::Sneak));
    assert!(sheet.tags_complete());
    assert!(sheet.toggle_tag(Skill::Lockpick));
    assert_eq!(sheet.tags().len(), 2);
    assert!(sheet.toggle_tag(Skill::Sneak));
    assert!(sheet.tags_complete());
    assert!(!sheet.set_tags(&[Skill::Guns, Skill::Guns, Skill::Speech]));
    sheet.reset_tags();
    assert!(sheet.tags().is_empty());

    let first = FormId::from_raw(0x0013_7afe);
    let second = FormId::from_raw(0x0013_7b02);
    let third = FormId::from_raw(0x0013_5ec7);
    assert!(sheet.toggle_trait(first));
    assert!(sheet.toggle_trait(second));
    assert!(!sheet.toggle_trait(third));
    assert_eq!(sheet.traits(), &[first, second]);
    assert!(sheet.toggle_trait(first));
    assert_eq!(sheet.traits(), &[second]);
}

#[test]
fn derives_exact_retail_starting_stats_at_base_special() {
    let settings = retail_settings();
    let mut sheet = sheet("Courier", CharacterSheet::default_race());

    let skills = sheet.skills(&settings);

    for skill in Skill::ALL {
        assert_eq!(skills.get(skill), 15.0, "{skill:?}");
    }

    let derived = sheet.derived(&settings);

    assert_eq!(derived.health, 100.0);
    assert_eq!(derived.action_points, 80.0);
    assert_eq!(derived.carry_weight, 200.0);
    assert_eq!(derived.crit_chance, 5.0);
    assert_eq!(derived.melee_damage, 2.0);
    assert_eq!(derived.fatigue, 200.0);

    sheet.toggle_tag(Skill::Guns);
    sheet.toggle_tag(Skill::Lockpick);
    sheet.toggle_tag(Skill::Speech);

    assert_eq!(sheet.skill(Skill::Guns, &settings), 30.0);
    assert_eq!(sheet.skill(Skill::Lockpick, &settings), 30.0);
    assert_eq!(sheet.skill(Skill::Speech, &settings), 30.0);
    assert_eq!(sheet.skill(Skill::Sneak, &settings), 15.0);
}

#[test]
fn skill_rounding_uses_attribute_floor_and_luck_ceil() {
    let settings = retail_settings();
    let mut sheet = sheet("Courier", CharacterSheet::default_race());

    sheet.special_mut().luck = 7;
    sheet.special_mut().agility = 8;

    assert_eq!(sheet.skill(Skill::Guns, &settings), 2.0 + 16.0 + 4.0);

    sheet.special_mut().luck = 6;

    assert_eq!(sheet.skill(Skill::Guns, &settings), 2.0 + 16.0 + 3.0);
}

#[test]
fn derived_stats_follow_allocated_special() {
    let settings = retail_settings();
    let mut sheet = sheet("Courier", CharacterSheet::default_race());

    sheet.special_mut().strength = 8;
    sheet.special_mut().endurance = 9;
    sheet.special_mut().agility = 7;
    sheet.special_mut().luck = 2;

    let derived = sheet.derived(&settings);

    assert_eq!(derived.health, 180.0);
    assert_eq!(derived.action_points, 86.0);
    assert_eq!(derived.carry_weight, 230.0);
    assert_eq!(derived.crit_chance, 2.0);
    assert_eq!(derived.melee_damage, 4.0);
}

#[test]
fn extreme_special_uses_script_comparison_order() {
    let mut sheet = sheet("Courier", CharacterSheet::default_race());

    sheet.special_mut().intelligence = 8;
    sheet.special_mut().luck = 6;

    assert_eq!(
        sheet.most_extreme_special(),
        crate::ExtremeSpecial {
            attribute: ActorValue::Intelligence,
            offset: crate::SpecialDeviation { deviation: 2.5 },
        }
    );

    sheet.special_mut().agility = 1;

    assert_eq!(
        sheet.most_extreme_special(),
        crate::ExtremeSpecial {
            attribute: ActorValue::Agility,
            offset: crate::SpecialDeviation { deviation: -4.5 },
        }
    );
}

#[test]
fn appearance_defaults_use_opaque_retail_hair_color() {
    let sheet = sheet("Courier", CharacterSheet::default_race());
    let appearance = sheet.appearance();

    assert_eq!(
        appearance.hair_color,
        ByteRgba {
            red: 84,
            green: 70,
            blue: 46,
            alpha: 255,
        }
    );
}
