//! Leveled-list, armor-addon, actor-base and item-link decoder tests.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use super::fields;
use crate::{ActorBase, ArmorAddon, DataError, Item, ItemKind, LeveledItem, RecordKind, Static};

fn leveled_entry(level: i16, item: u32, count: i16) -> Vec<u8> {
    let mut data = level.to_le_bytes().to_vec();
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&item.to_le_bytes());
    data.extend_from_slice(&count.to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());

    data
}

#[test]
fn decodes_leveled_item_lists_and_extra_data() {
    let first = leveled_entry(2, 0x0100_0500, 3);
    let second = leveled_entry(4, 0x0100_0501, 1);
    let mut coed = 0x0100_0600u32.to_le_bytes().to_vec();
    coed.extend_from_slice(&4u32.to_le_bytes());
    coed.extend_from_slice(&0.5f32.to_le_bytes());

    let list = LeveledItem::decode(fields([
        (b"EDID", b"TestLeveledList\0"),
        (b"LVLD", &[25]),
        (b"LVLF", &[0x07]),
        (b"LVLG", &0x0100_0700u32.to_le_bytes()),
        (b"LVLO", &first),
        (b"COED", &coed),
        (b"LVLO", &second),
    ]))
    .expect("leveled list");

    assert_eq!(list.editor_id.as_deref(), Some("TestLeveledList"));
    assert_eq!(list.chance_none, 25);
    assert_eq!(list.flags, 0x07);
    assert_eq!(list.chance_global, Some(FormId::from_raw(0x0100_0700)));
    assert!(list.calculates_all_below());
    assert!(list.calculates_each_item());
    assert!(list.uses_all_entries());
    assert_eq!(list.entries.len(), 2);
    assert_eq!(list.entries[0].level, 2);
    assert_eq!(list.entries[0].item, FormId::from_raw(0x0100_0500));
    assert_eq!(list.entries[0].count, 3);
    assert_eq!(list.entries[0].owner, Some(FormId::from_raw(0x0100_0600)));
    assert_eq!(list.entries[0].extra, 4);
    assert_eq!(list.entries[0].condition, Some(0.5));
    assert_eq!(list.entries[1].condition, None);
}

#[test]
fn rejects_short_leveled_item_payloads() {
    for (signature, data) in [
        (b"LVLD", vec![]),
        (b"LVLF", vec![]),
        (b"LVLG", vec![0u8; 3]),
        (b"LVLO", vec![0u8; 11]),
    ] {
        let error = LeveledItem::decode(fields([(signature, &data)])).expect_err("short payload");
        assert!(matches!(error, DataError::WrongSize { .. }));
    }

    let mut short_coed = 0x100u32.to_le_bytes().to_vec();
    short_coed.extend_from_slice(&[0u8; 4]);

    let error = LeveledItem::decode(fields([
        (b"LVLO", &leveled_entry(1, 0x100, 1)),
        (b"COED", &short_coed),
    ]))
    .expect_err("short coed");
    assert!(matches!(error, DataError::WrongSize { .. }));
}

#[test]
fn decodes_armor_addons_and_actor_bases() {
    let addon = ArmorAddon::decode(fields([
        (b"EDID", b"TestAddon\0"),
        (b"FULL", b"Test Addon\0"),
        (b"BMDT", &[0x10, 0, 0, 0, 0x10, 0, 0, 0]),
        (b"MODL", b"armor\\male.nif\0"),
        (b"MOD3", b"armor\\female.nif\0"),
    ]))
    .expect("armor addon");
    assert_eq!(addon.editor_id.as_deref(), Some("TestAddon"));
    assert_eq!(addon.name.as_deref(), Some("Test Addon"));
    assert_eq!(addon.biped_slots, 0x10);
    assert_eq!(addon.biped_model.as_deref(), Some("armor\\male.nif"));
    assert_eq!(
        addon.female_biped_model.as_deref(),
        Some("armor\\female.nif")
    );

    let mut acbs = vec![0u8; 24];
    acbs[0..4].copy_from_slice(&0x0000_0080u32.to_le_bytes());
    acbs[6..8].copy_from_slice(&420u16.to_le_bytes());
    acbs[8..10].copy_from_slice(&1500i16.to_le_bytes());
    acbs[10..12].copy_from_slice(&1u16.to_le_bytes());
    acbs[12..14].copy_from_slice(&5u16.to_le_bytes());

    let actor = ActorBase::decode(fields([
        (b"EDID", b"TestNPC\0"),
        (b"FULL", b"Test NPC\0"),
        (b"SCRI", &0x0100_0700u32.to_le_bytes()),
        (b"ACBS", &acbs),
    ]))
    .expect("actor base");
    assert_eq!(actor.editor_id.as_deref(), Some("TestNPC"));
    assert_eq!(actor.name.as_deref(), Some("Test NPC"));
    assert_eq!(actor.barter_gold, 420);
    assert_eq!(actor.level, 1500);
    assert!(actor.pc_level_mult);
    assert_eq!(actor.calc_level_min, 1);
    assert_eq!(actor.calc_level_max, 5);
    assert_eq!(actor.effective_level(2), 3);
    assert_eq!(actor.effective_level(10), 5);
    assert_eq!(actor.script, Some(FormId::from_raw(0x0100_0700)));

    let error = ActorBase::decode(fields([(b"ACBS", &[0u8; 15])])).expect_err("short acbs");
    assert!(matches!(error, DataError::WrongSize { expected: 24, .. }));
}

#[test]
fn decodes_item_biped_model_list_and_maps_new_record_kinds() {
    let item = Item::decode(
        ItemKind::Armor,
        fields([
            (b"BIPL", &0x0100_0800u32.to_le_bytes()),
            (b"SCRI", &0x0100_0801u32.to_le_bytes()),
        ]),
    )
    .expect("armor biped list");
    assert_eq!(item.biped_model_list, Some(FormId::from_raw(0x0100_0800)));
    assert_eq!(item.script, Some(FormId::from_raw(0x0100_0801)));

    let model = Static::decode(fields([
        (b"EDID", b"ScriptedDoor\0"),
        (b"MODL", b"door.nif\0"),
        (b"SCRI", &0x0100_0802u32.to_le_bytes()),
    ]))
    .expect("scripted static");
    assert_eq!(model.script, Some(FormId::from_raw(0x0100_0802)));

    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"LVLI")),
        Some(RecordKind::LeveledItem)
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"ARMA")),
        Some(RecordKind::ArmorAddon)
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"NPC_")),
        Some(RecordKind::ActorBase)
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"CREA")),
        Some(RecordKind::ActorBase)
    );
}

fn full_actor_base() -> ActorBase {
    let mut acbs = vec![0u8; 24];
    acbs[0..4].copy_from_slice(&0x0000_009b_u32.to_le_bytes());
    acbs[4..6].copy_from_slice(&90u16.to_le_bytes());
    acbs[6..8].copy_from_slice(&125u16.to_le_bytes());
    acbs[8..10].copy_from_slice(&12i16.to_le_bytes());
    acbs[10..12].copy_from_slice(&2u16.to_le_bytes());
    acbs[12..14].copy_from_slice(&20u16.to_le_bytes());
    acbs[14..16].copy_from_slice(&110u16.to_le_bytes());
    acbs[16..20].copy_from_slice(&(-25.0f32).to_le_bytes());
    acbs[20..22].copy_from_slice(&15i16.to_le_bytes());
    acbs[22..24].copy_from_slice(&0x0003u16.to_le_bytes());

    let mut data = 321i32.to_le_bytes().to_vec();
    data.extend_from_slice(&[6, 5, 4, 3, 2, 1, 7]);

    let mut dnam = (0u8..14).collect::<Vec<u8>>();
    dnam.extend((0u8..14).map(|value| value + 1));

    let mut snam = 0x0100_0900u32.to_le_bytes().to_vec();
    snam.extend_from_slice(&[2, 0, 0, 0]);

    let mut fggs = 1.0f32.to_le_bytes().to_vec();
    fggs.extend_from_slice(&2.0f32.to_le_bytes());

    let fgga = 3.0f32.to_le_bytes().to_vec();
    let mut fgts = 4.0f32.to_le_bytes().to_vec();
    fgts.extend_from_slice(&5.0f32.to_le_bytes());
    fgts.extend_from_slice(&6.0f32.to_le_bytes());

    ActorBase::decode(fields([
        (b"ACBS", &acbs),
        (b"DATA", &data),
        (b"DNAM", &dnam),
        (b"SNAM", &snam),
        (b"VTCK", &0x0100_0901u32.to_le_bytes()),
        (b"INAM", &0x0100_0902u32.to_le_bytes()),
        (b"TPLT", &0x0100_0903u32.to_le_bytes()),
        (b"RNAM", &0x0100_0904u32.to_le_bytes()),
        (b"CNAM", &0x0100_0905u32.to_le_bytes()),
        (b"HNAM", &0x0100_0906u32.to_le_bytes()),
        (b"ENAM", &0x0100_0907u32.to_le_bytes()),
        (b"HCLR", &[191, 183, 183, 0]),
        (b"FGGS", &fggs),
        (b"FGGA", &fgga),
        (b"FGTS", &fgts),
    ]))
    .expect("actor")
}

#[test]
fn decodes_actor_base_fields_and_creature_data() {
    let actor = full_actor_base();

    assert!(actor.is_female());
    assert!(actor.is_essential());
    assert!(actor.respawns());
    assert!(actor.auto_calculates_stats());
    assert_eq!(actor.fatigue, 90);
    assert_eq!(actor.speed_multiplier, 110);
    assert!((actor.karma + 25.0).abs() < 1e-6);
    assert_eq!(actor.disposition, 15);
    assert_eq!(actor.template_flags, 3);
    assert_eq!(actor.base_health, 321);
    assert_eq!(actor.max_health(), 321);
    assert_eq!(actor.attributes.strength, 6);
    assert_eq!(actor.attributes.luck, 7);
    assert_eq!(actor.skills.len(), 14);
    assert_eq!(actor.skills[0].base(), 1);
    assert_eq!(actor.skills[13].base(), 27);
    assert_eq!(actor.faction_rank(FormId::from_raw(0x0100_0900)), Some(2));
    assert_eq!(actor.voice_type, Some(FormId::from_raw(0x0100_0901)));
    assert_eq!(actor.race, Some(FormId::from_raw(0x0100_0904)));
    assert_eq!(actor.class, Some(FormId::from_raw(0x0100_0905)));
    assert_eq!(actor.hair, Some(FormId::from_raw(0x0100_0906)));
    assert_eq!(actor.eyes, Some(FormId::from_raw(0x0100_0907)));
    assert_eq!(
        actor.hair_color,
        Some(openfnv_core::ByteRgba::new(191, 183, 183, 255))
    );
    assert_eq!(actor.facegen.symmetric_shape, [1.0, 2.0]);
    assert_eq!(actor.facegen.asymmetric_shape, [3.0]);
    assert_eq!(actor.facegen.symmetric_texture, [4.0, 5.0, 6.0]);
    assert_eq!(actor.base_actor_value(crate::ActorValue::Luck), 7.0);
    assert_eq!(actor.base_actor_value(crate::ActorValue::Barter), 1.0);
    assert_eq!(actor.base_actor_value(crate::ActorValue::Health), 321.0);

    let mut creature_data = vec![6, 0, 0, 0];
    creature_data.extend_from_slice(&77i16.to_le_bytes());
    creature_data.extend_from_slice(&[0, 0, 0, 0]);
    creature_data.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7]);

    let creature = ActorBase::decode_for_signature(
        Signature::new(*b"CREA"),
        fields([(b"DATA", &creature_data), (b"RNAM", &[3])]),
    )
    .expect("creature");

    assert_eq!(creature.creature_type, Some(6));
    assert_eq!(creature.base_health, 77);
    assert_eq!(creature.attributes.charisma, 4);
    assert_eq!(creature.attack_reach, Some(3));
}

#[test]
fn decodes_faction_and_race_records() {
    let mut xnam = 0x0100_0a00u32.to_le_bytes().to_vec();
    xnam.extend_from_slice(&(-4i32).to_le_bytes());
    xnam.extend_from_slice(&2u32.to_le_bytes());

    let faction = crate::Faction::decode(fields([
        (b"EDID", b"TestFaction\0"),
        (b"FULL", b"Test Faction\0"),
        (b"DATA", &[0x03, 0, 0, 0]),
        (b"XNAM", &xnam),
        (b"RNAM", &0i32.to_le_bytes()),
        (b"MNAM", b"Member\0"),
        (b"FNAM", b"Member Female\0"),
        (b"INAM", b"insignia.dds\0"),
    ]))
    .expect("faction");

    assert!(faction.is_hidden());
    assert!(faction.is_evil());
    assert_eq!(faction.relations.len(), 1);
    assert_eq!(faction.relations[0].modifier, -4);
    assert_eq!(
        faction.relations[0].fight_reaction,
        crate::FactionReaction::Ally
    );
    assert_eq!(faction.rank_title(0, false), Some("Member"));
    assert_eq!(faction.rank_title(0, true), Some("Member Female"));

    let mut race_data = vec![0u8; 36];
    race_data[32..36].copy_from_slice(&0x05u32.to_le_bytes());

    let mut voices = 0x0100_0b00u32.to_le_bytes().to_vec();
    voices.extend_from_slice(&0x0100_0b01u32.to_le_bytes());

    let race = crate::Race::decode(fields([
        (b"EDID", b"TestRace\0"),
        (b"FULL", b"Test Race\0"),
        (b"DATA", &race_data),
        (b"VTCK", &voices),
    ]))
    .expect("race");

    assert!(race.is_playable());
    assert!(race.is_child());
    assert_eq!(race.male_voice, Some(FormId::from_raw(0x0100_0b00)));
    assert_eq!(race.female_voice, Some(FormId::from_raw(0x0100_0b01)));
}

#[test]
fn decodes_class_perk_and_voice_records() {
    let mut class_data = 32u32.to_le_bytes().to_vec();
    class_data.extend_from_slice(&41u32.to_le_bytes());
    class_data.extend_from_slice(&0u32.to_le_bytes());
    class_data.extend_from_slice(&44u32.to_le_bytes());
    class_data.extend_from_slice(&2u32.to_le_bytes());
    class_data.extend_from_slice(&4u32.to_le_bytes());
    class_data.extend_from_slice(&40u8.to_le_bytes());
    class_data.extend_from_slice(&[100u8, 0]);

    let class = crate::Class::decode(fields([
        (b"EDID", b"TestClass\0"),
        (b"DATA", &class_data),
        (b"ATTR", &[7, 6, 5, 4, 3, 2, 1]),
    ]))
    .expect("class");

    assert_eq!(
        class.tag_skills,
        vec![
            crate::ActorValue::Barter,
            crate::ActorValue::Guns,
            crate::ActorValue::Survival
        ]
    );
    assert!(class.is_guard());
    assert_eq!(class.services, 4);
    assert_eq!(class.teaches, 40);
    assert_eq!(class.max_training, 100);
    assert_eq!(class.attributes.agility, 2);

    let perk = crate::Perk::decode(fields([
        (b"EDID", b"TestPerk\0"),
        (b"FULL", b"Test Perk\0"),
        (b"DATA", &[1, 4, 3, 1, 0]),
        (b"PRKE", &[0, 0, 0]),
        (b"DATA", &[0, 0, 0]),
    ]))
    .expect("perk");

    assert!(perk.is_trait);
    assert_eq!(perk.min_level, 4);
    assert_eq!(perk.max_rank(), 3);
    assert!(perk.is_playable);
    assert!(!perk.is_hidden);
}

#[test]
fn decodes_compact_perk_and_voice_records() {
    let compact_perk = crate::Perk::decode(fields([(b"DATA", &[1, 2, 4, 1])])).expect("compact");
    assert!(compact_perk.is_trait);
    assert_eq!(compact_perk.min_level, 2);
    assert_eq!(compact_perk.ranks, 4);
    assert!(compact_perk.is_playable);
    assert!(!compact_perk.is_hidden);

    let voice = crate::VoiceType::decode(fields([(b"EDID", b"TestVoice\0"), (b"DNAM", &[0x03])]))
        .expect("voice");

    assert!(voice.allows_default_dialog);
    assert!(voice.is_female);
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"FACT")),
        Some(RecordKind::Faction)
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"VTYP")),
        Some(RecordKind::VoiceType)
    );
}

#[test]
fn decodes_actor_skeleton_and_race_head_and_body_parts() {
    let actor = ActorBase::decode(fields([
        (b"EDID", b"TestNPC\0"),
        (b"MODL", b"Characters\\_Male\\Skeleton.NIF\0"),
    ]))
    .expect("actor");
    assert_eq!(
        actor.model.as_deref(),
        Some("Characters\\_Male\\Skeleton.NIF")
    );

    let race = crate::Race::decode(fields([
        (b"EDID", b"Caucasian\0"),
        (b"NAM0", b""),
        (b"MNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\HeadHuman.NIF\0"),
        (b"INDX", &1u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\MouthHuman.NIF\0"),
        (b"FNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\HeadFemale.NIF\0"),
        (b"NAM1", b""),
        (b"MNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"characters\\_Male\\UpperBody.nif\0"),
        (b"INDX", &3u32.to_le_bytes()),
        (b"MODL", b"Characters\\_Male\\UpperBodyHumanMale.egt\0"),
        (b"FNAM", b""),
        (b"INDX", &1u32.to_le_bytes()),
        (b"MODL", b"Characters\\_Male\\FemaleLeftHand.NIF\0"),
        (b"HNAM", &0u32.to_le_bytes()),
        (b"MNAM", b""),
        (b"INDX", &7u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\EyeLeftHuman.NIF\0"),
    ]))
    .expect("race");

    assert_eq!(race.male_head_parts.len(), 2);
    assert_eq!(
        race.male_head_parts[0].model.as_deref(),
        Some("Characters\\Head\\HeadHuman.NIF")
    );
    assert_eq!(
        race.female_head_parts[0].model.as_deref(),
        Some("Characters\\Head\\HeadFemale.NIF")
    );
    assert_eq!(race.male_body_parts.len(), 2);
    assert_eq!(
        race.male_body_parts[1].model.as_deref(),
        Some("Characters\\_Male\\UpperBodyHumanMale.egt")
    );
    assert_eq!(race.female_body_parts.len(), 1);
    assert_eq!(race.female_body_parts[0].index, 1);
}
