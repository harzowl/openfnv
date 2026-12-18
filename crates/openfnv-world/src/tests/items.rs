//! Inventory item, container and form-list component tests.

use openfnv_core::FormId;
use openfnv_data::{
    ActorBase, ArmorAddon, ContainerEntry, FormList, Item, ItemKind, LeveledItem, LeveledItemEntry,
    RecordKind, Script, Static,
};

use super::{add, id, reference_value, world_with_cell};
use crate::{World, WorldError};

fn item(kind: ItemKind, value: i32) -> Item {
    Item {
        editor_id: Some("TestItem".to_string()),
        name: Some("Test Item".to_string()),
        kind,
        value,
        weight: 1.5,
        health: 100,
        ..Item::default()
    }
}

#[test]
fn stores_items_and_base_container_entries() {
    let mut world = World::new();
    let item_form = add(&mut world, 0x800, RecordKind::Item);
    let container_form = add(&mut world, 0x801, RecordKind::Item);
    let mut container = item(ItemKind::Container, 25);
    container.contained_items.push(ContainerEntry {
        item: id(0x800),
        count: 2,
        owner: None,
        extra: 0,
        condition: Some(0.5),
    });

    world
        .set_item(item_form, item(ItemKind::Miscellaneous, 15))
        .expect("item");
    world
        .set_item(container_form, container)
        .expect("container");

    assert_eq!(
        world.item_by_form(id(0x800)).map(|item| item.value),
        Some(15)
    );

    let stored = world.item_by_form(id(0x801)).expect("container");
    assert_eq!(stored.kind, ItemKind::Container);
    assert_eq!(stored.contained_items[0].count, 2);
    assert_eq!(stored.contained_items[0].condition, Some(0.5));
}

#[test]
fn rejects_item_components_on_other_record_kinds() {
    let mut world = World::new();
    let static_form = add(&mut world, 0x800, RecordKind::Static);

    assert!(matches!(
        world.set_item(static_form, item(ItemKind::Miscellaneous, 1)),
        Err(WorldError::WrongKind {
            expected: RecordKind::Item,
            ..
        })
    ));
}

#[test]
fn stores_resolved_form_lists() {
    let mut world = World::new();
    let list_form = add(&mut world, 0x810, RecordKind::FormList);
    let list = FormList {
        editor_id: Some("TestList".to_string()),
        forms: vec![FormId::from_raw(0x800), FormId::from_raw(0x801)],
    };

    world.set_form_list(list_form, list.clone()).expect("list");

    assert_eq!(world.form_list_data(list_form), Some(&list));
    assert_eq!(world.form_list_by_form(id(0x810)), Some(&list));
}

#[test]
fn stores_leveled_lists_armor_addons_and_actor_bases() {
    let mut world = World::new();
    let list_form = add(&mut world, 0x820, RecordKind::LeveledItem);
    let list = LeveledItem {
        editor_id: Some("TestLeveled".to_string()),
        chance_none: 10,
        flags: 0x05,
        chance_global: None,
        entries: vec![LeveledItemEntry {
            level: 2,
            item: id(0x800),
            count: 3,
            owner: None,
            extra: 0,
            condition: Some(0.75),
        }],
    };
    world
        .set_leveled_item(list_form, list.clone())
        .expect("leveled item");
    assert_eq!(world.leveled_item_by_form(id(0x820)), Some(&list));

    let addon_form = add(&mut world, 0x821, RecordKind::ArmorAddon);
    let addon = ArmorAddon {
        editor_id: Some("TestAddon".to_string()),
        name: Some("Test Addon".to_string()),
    };
    world
        .set_armor_addon(addon_form, addon.clone())
        .expect("armor addon");
    assert_eq!(world.armor_addon_by_form(id(0x821)), Some(&addon));

    let actor_form = add(&mut world, 0x822, RecordKind::ActorBase);
    let actor = ActorBase {
        editor_id: Some("TestActor".to_string()),
        name: Some("Test Actor".to_string()),
        barter_gold: 250,
        level: 4,
        calc_level_min: 1,
        calc_level_max: 10,
        pc_level_mult: false,
        ..ActorBase::default()
    };
    world
        .set_actor_base(actor_form, actor.clone())
        .expect("actor base");
    assert_eq!(world.actor_base_by_form(id(0x822)), Some(&actor));
}

#[test]
fn resolves_script_attachments_on_items_statics_actors_and_references() {
    let (mut world, stat, _, cell) = world_with_cell();
    let script_form = add(&mut world, 0x810, RecordKind::Script);
    let script = Script {
        editor_id: Some("AttachedScript".to_string()),
        ..Script::default()
    };
    world.set_script(script_form, script).expect("script");
    world
        .set_static(
            stat,
            Static {
                editor_id: Some("ScriptedBase".to_string()),
                model: None,
                script: Some(id(0x810)),
            },
        )
        .expect("static");
    assert_eq!(world.script_attachment(id(0x800)), Some(id(0x810)));
    assert_eq!(
        world
            .script_by_form(id(0x810))
            .and_then(|script| script.editor_id.as_deref()),
        Some("AttachedScript")
    );

    let item_form = add(&mut world, 0x811, RecordKind::Item);
    world
        .set_item(
            item_form,
            Item {
                kind: ItemKind::Miscellaneous,
                script: Some(id(0x810)),
                ..Item::default()
            },
        )
        .expect("item");
    assert_eq!(world.script_attachment(id(0x811)), Some(id(0x810)));

    let actor_form = add(&mut world, 0x812, RecordKind::ActorBase);
    world
        .set_actor_base(
            actor_form,
            ActorBase {
                script: Some(id(0x810)),
                ..ActorBase::default()
            },
        )
        .expect("actor base");
    assert_eq!(world.script_attachment(id(0x812)), Some(id(0x810)));

    let reference_form = add(&mut world, 0x801, RecordKind::Reference);
    world
        .place_reference(reference_form, stat, cell, reference_value(id(0x800)))
        .expect("reference");
    assert_eq!(world.reference_script(id(0x801)), Some(id(0x810)));
}
