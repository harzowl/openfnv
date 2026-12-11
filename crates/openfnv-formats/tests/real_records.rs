//! Retail plugin structure checks. They run only when `OPENFNV_GAME_DATA_DIR`
//! is set.

use std::path::PathBuf;

use openfnv_formats::FormId;
use openfnv_formats::esm::{Plugin, Record};

/// `SCOLElectricityPylonWires2b` in the base master.
const PYLON_COLLECTION: u32 = 0x0016_3CF5;

#[test]
fn retail_static_collection_keeps_every_placement() {
    let Ok(root) = std::env::var("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let path = PathBuf::from(root).join("FalloutNV.esm");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let plugin = Plugin::open("FalloutNV.esm", bytes).expect("retail plugin parses");
    let record = plugin
        .record(FormId::from_raw(PYLON_COLLECTION))
        .expect("record lookup succeeds")
        .expect("collection exists");
    let Record::StaticCollection { static_collection } = record else {
        panic!("expected an SCOL record");
    };
    let counts: Vec<usize> = static_collection
        .parts
        .iter()
        .map(|part| part.placements.len())
        .collect();

    assert_eq!(counts, vec![2, 1, 2]);
}

/// Loads the retail hollow-point 10mm ammo record.
fn hollow_point_ammo(plugin: &Plugin) -> Record {
    plugin
        .record(FormId::from_raw(0x0013_E43B))
        .expect("record lookup succeeds")
        .expect("hollow-point ammo exists")
}

/// Opens the retail base master when the data directory is configured.
fn retail_plugin() -> Option<Plugin> {
    let root = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let file = PathBuf::from(root).join("FalloutNV.esm");
    let bytes = std::fs::read(&file).ok()?;

    Plugin::open("FalloutNV.esm", bytes).ok()
}

#[test]
fn retail_10mm_pistol_has_its_recorded_damage_and_range() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0000_434F))
        .expect("record lookup succeeds")
        .expect("10mm pistol exists");
    let Record::Weapon { weapon } = record else {
        panic!("expected a WEAP record");
    };

    assert_eq!(weapon.editor_id.as_deref(), Some("Weap10mmPistol"));
    assert_eq!(weapon.full_name.as_deref(), Some("10mm Pistol"));
    assert_eq!(weapon.weight, Some(3.0));
    assert_eq!(weapon.health, 80);
    assert_eq!(weapon.base_damage, 22);
    assert_eq!(weapon.clip_size, 12);
    assert_eq!(weapon.ammo, Some(FormId::from_raw(0x0015_37E6)));
    assert_eq!(weapon.skill, Some(41));
    assert_eq!(weapon.min_range, Some(256.0));
    assert_eq!(weapon.max_range, Some(768.0));
}

#[test]
fn retail_aid_item_keeps_its_fractional_weight() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0017_5AA8))
        .expect("record lookup succeeds")
        .expect("bighorner steak exists");
    let Record::Model { model_record } = record else {
        panic!("expected an ALCH model record");
    };

    assert_eq!(model_record.full_name.as_deref(), Some("Bighorner Steak"));
    assert_eq!(model_record.weight, Some(0.8));

    let ingestible = model_record.ingestible.expect("steak effects");
    assert_eq!(ingestible.effects.len(), 4);
    assert_eq!(ingestible.effects[0].actor_value, 16);
    assert_eq!(ingestible.effects[0].magnitude, 2);
    assert_eq!(ingestible.effects[0].duration, 10);
    assert!(ingestible.effects[0].conditions.is_empty());
    assert_eq!(ingestible.effects[3].conditions[0].function, 586);
}

#[test]
fn retail_restore_health_effect_uses_the_health_actor_value() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0000_014E))
        .expect("record lookup succeeds")
        .expect("restore-health effect exists");
    let Record::MagicEffect { magic_effect } = record else {
        panic!("expected an MGEF record");
    };

    assert_eq!(magic_effect.editor_id.as_deref(), Some("RestoreHealth"));
    assert_eq!(magic_effect.archetype, 0);
    assert_eq!(magic_effect.actor_value, 16);
    assert_eq!(magic_effect.flags, 0x70);
}

#[test]
fn retail_hollow_point_ammo_has_its_label_and_effects() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let Record::Model { model_record } = hollow_point_ammo(&plugin) else {
        panic!("expected an AMMO model record");
    };

    assert_eq!(
        model_record.full_name.as_deref(),
        Some("10mm, Hollow Point")
    );
    assert_eq!(model_record.abbreviation.as_deref(), Some("HP"));
    assert_eq!(
        model_record.ammo_effects,
        vec![FormId::from_raw(0x0015_7B54), FormId::from_raw(0x0015_7B56)]
    );

    let Record::AmmoEffect { ammo_effect } = plugin
        .record(FormId::from_raw(0x0015_7B54))
        .expect("record lookup succeeds")
        .expect("damage effect exists")
    else {
        panic!("expected an AMEF record");
    };
    assert_eq!(ammo_effect.effect_type, 0);
    assert_eq!(ammo_effect.operation, 1);
    assert!((ammo_effect.value - 1.75).abs() < 0.001);

    let Record::AmmoEffect { ammo_effect } = plugin
        .record(FormId::from_raw(0x0015_7B56))
        .expect("record lookup succeeds")
        .expect("DT effect exists")
    else {
        panic!("expected an AMEF record");
    };
    assert_eq!(ammo_effect.effect_type, 2);
    assert_eq!(ammo_effect.operation, 1);
    assert!((ammo_effect.value - 3.0).abs() < 0.001);
}

#[test]
fn retail_stimpak_effects_include_the_instant_restore() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0001_5169))
        .expect("record lookup succeeds")
        .expect("stimpak exists");
    let Record::Model { model_record } = record else {
        panic!("expected an ALCH model record");
    };

    let ingestible = model_record.ingestible.expect("stimpak effects");
    assert_eq!(ingestible.flags, 0x05);
    assert_eq!(ingestible.effects.len(), 4);
    assert!(
        ingestible
            .effects
            .iter()
            .any(|effect| effect.magnitude == 30
                && effect.duration == 0
                && effect.actor_value == 16)
    );
    assert!(
        ingestible
            .effects
            .iter()
            .any(|effect| effect.magnitude == 5 && effect.duration == 6)
    );
    assert!(
        ingestible
            .effects
            .iter()
            .any(|effect| effect.magnitude == 6 && effect.duration == 6)
    );

    let instant = ingestible
        .effects
        .iter()
        .find(|effect| effect.magnitude == 30)
        .expect("instant restore exists");
    assert!(
        instant
            .conditions
            .iter()
            .any(|condition| condition.function == 586)
    );
    assert!(
        instant
            .conditions
            .iter()
            .any(|condition| condition.function == 449)
    );
}

#[test]
fn retail_leveled_cap_list_has_its_entries() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0003_1DA3))
        .expect("record lookup succeeds")
        .expect("cap list exists");
    let Record::LeveledItem { leveled_item } = record else {
        panic!("expected an LVLI record");
    };

    assert_eq!(leveled_item.editor_id.as_deref(), Some("CapsChange100"));
    assert_eq!(leveled_item.chance_none, 0);
    assert_eq!(leveled_item.flags, 0x02);
    assert_eq!(leveled_item.entries.len(), 9);
    assert!(
        leveled_item
            .entries
            .iter()
            .all(|entry| entry.item.raw() == 0xF)
    );
}

#[test]
fn retail_misc_item_has_its_full_name_and_weight() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0017_0F87))
        .expect("record lookup succeeds")
        .expect("empty bottle exists");
    let Record::Model { model_record } = record else {
        panic!("expected a MISC model record");
    };

    assert_eq!(
        model_record.editor_id.as_deref(),
        Some("SSBottleEmptyNoFloat")
    );
    assert_eq!(
        model_record.full_name.as_deref(),
        Some("Empty Sunset Sarsaparilla Bottle")
    );
    assert_eq!(model_record.weight, Some(1.0));
}

#[test]
fn retail_leather_armor_has_its_threshold() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0002_0423))
        .expect("record lookup succeeds")
        .expect("leather armor exists");
    let Record::Model { model_record } = record else {
        panic!("expected an ARMO model record");
    };

    assert_eq!(model_record.full_name.as_deref(), Some("Leather Armor"));
    assert_eq!(model_record.damage_threshold, Some(6.0));
    assert_eq!(model_record.damage_resistance, Some(0.0));
}

#[test]
fn retail_player_npc_has_its_skills() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0000_0007))
        .expect("record lookup succeeds")
        .expect("player NPC_ exists");
    let Record::Npc { npc } = record else {
        panic!("expected an NPC_ record");
    };

    assert_eq!(npc.editor_id.as_deref(), Some("Player"));
    assert_eq!(npc.health, 100);
    assert_eq!(npc.special[2], 5);
    assert_eq!(npc.skills[2], 12);
    assert_eq!(npc.skills[5], 14);
    assert_eq!(npc.skills[9], 25);
}

#[test]
fn retail_gecko_has_its_recorded_combat_stats() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let gecko = plugin
        .records()
        .iter()
        .find_map(|info| {
            let Ok(Some(Record::Creature { creature })) = plugin.record(info.form_id) else {
                return None;
            };

            (creature.editor_id.as_deref() == Some("VCrTier2GeckoMedNR")).then_some(creature)
        })
        .expect("standard gecko exists");

    assert_eq!(gecko.full_name.as_deref(), Some("Gecko"));
    assert_eq!(gecko.health, 65);
    assert_eq!(gecko.damage, 30);
    assert_eq!(gecko.attack_reach, Some(35));
    assert_eq!(gecko.speed_multiplier, Some(100));
    assert_eq!(gecko.base_scale, Some(0.8));
    assert_eq!(
        gecko.model.as_deref(),
        Some("creatures\\NVGecko\\skeleton.nif")
    );
    assert!(gecko.object_bounds.is_some());
}

#[test]
fn retail_saloon_door_has_object_bounds() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0010_901D))
        .expect("record lookup succeeds")
        .expect("saloon door exists");
    let Record::Reference { reference } = record else {
        panic!("expected a REFR record");
    };
    let base = reference.base.expect("door has a base");
    let record = plugin
        .record(base)
        .expect("base lookup succeeds")
        .expect("door base exists");
    let Record::Model { model_record } = record else {
        panic!("expected a DOOR model record");
    };
    let bounds = model_record.object_bounds.expect("door has OBND");
    let size = bounds.size();

    assert!(size.x > 0.0);
    assert!(size.y > 0.0);
    assert!(size.z > 0.0);
}

#[test]
fn retail_goodsprings_gecko_acre_resolves_its_creature_base() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let record = plugin
        .record(FormId::from_raw(0x0010_A210))
        .expect("record lookup succeeds")
        .expect("Goodsprings gecko reference exists");
    let Record::Reference { reference } = record else {
        panic!("expected an ACRE record");
    };
    let base = reference.base.expect("actor has a base");
    let record = plugin
        .record(base)
        .expect("base lookup succeeds")
        .expect("creature base exists");
    let Record::Creature { creature } = record else {
        panic!("expected a CREA record");
    };

    assert_eq!(
        creature.editor_id.as_ref().map(|id| id.as_str()),
        Some("VFreeformGoodspringsGecko")
    );
    assert_eq!(creature.health, 20);
    assert!(creature.model.is_some());
    assert!(creature.object_bounds.is_some());
    assert!(reference.placement.is_some());
    assert!(reference.flags.is_persistent());
}
