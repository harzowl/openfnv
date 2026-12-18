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
    ]))
    .expect("armor addon");
    assert_eq!(addon.editor_id.as_deref(), Some("TestAddon"));
    assert_eq!(addon.name.as_deref(), Some("Test Addon"));

    let mut acbs = vec![0u8; 16];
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
    assert!(matches!(error, DataError::WrongSize { expected: 16, .. }));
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
