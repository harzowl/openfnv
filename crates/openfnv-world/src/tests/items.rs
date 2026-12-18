//! Inventory item, container and form-list component tests.

use openfnv_core::FormId;
use openfnv_data::{ContainerEntry, FormList, Item, ItemKind, RecordKind};

use super::{add, id};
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
