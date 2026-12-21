//! Session inventory observable state tests.

use openfnv_core::{FormId, Seconds};
use openfnv_data::{
    ContainerEntry, Item, ItemKind, LeveledItem, LeveledItemEntry, Position, Quest, RecordKind,
    Reference as ReferenceData, Rotation, Script, ScriptReference, Static, Transform,
};
use openfnv_test_support::script::{arguments, integer_arg, line, ref_arg};
use openfnv_world::{CellHandle, World};

use super::super::script::session::compiled_quest_script;
use super::super::world;
use crate::{Input, Session};

const PLAYER: FormId = FormId::from_raw(0x0000_0014);
const ITEM: FormId = FormId::from_raw(0x0100_0800);
const ARMOR: FormId = FormId::from_raw(0x0100_0810);
const CONTAINER_BASE: FormId = FormId::from_raw(0x0100_0820);
const CONTAINER: FormId = FormId::from_raw(0x0100_0830);
const DOOR_BASE: FormId = FormId::from_raw(0x0100_0840);
const DOOR: FormId = FormId::from_raw(0x0100_0850);
const LEVELED_ITEM: FormId = FormId::from_raw(0x0100_0860);

fn item(kind: ItemKind, name: &str) -> Item {
    Item {
        editor_id: Some(name.replace(' ', "")),
        name: Some(name.to_string()),
        kind,
        stats: openfnv_data::ItemStats {
            value: 10,
            weight: 1.0,
            ..openfnv_data::ItemStats::default()
        },
        ..Item::default()
    }
}

fn add_item(world: &mut World, form: FormId, value: Item) {
    let handle = world
        .add_form(form, RecordKind::Item, 0)
        .expect("item form");
    world.set_item(handle, value).expect("item");
}

fn add_reference(world: &mut World, cell: CellHandle, form: FormId, base: FormId) {
    let reference = world
        .add_form(form, RecordKind::Reference, 0)
        .expect("reference form");
    let base_handle = world.form(base).expect("base form");
    world
        .place_reference(
            reference,
            base_handle,
            cell,
            ReferenceData {
                base,
                transform: Transform::new(Position::ZERO, Rotation::ZERO),
                editor_id: Some("TestReference".to_string()),

                enable_parent: None,
                teleport: None,
                ..Default::default()
            },
        )
        .expect("reference");
}

fn inventory_script() -> Script {
    let body = [
        line(Some(1), 0x1002, &arguments(&[ref_arg(2), integer_arg(2)])),
        line(Some(1), 0x1002, &arguments(&[ref_arg(3), integer_arg(1)])),
        line(Some(1), 0x10ee, &arguments(&[ref_arg(3)])),
        line(Some(3), 0x1155, &arguments(&[integer_arg(999)])),
        line(None, 0x1229, &arguments(&[integer_arg(1)])),
        line(None, 0x10bf, &arguments(&[integer_arg(50)])),
        line(Some(1), 0x1107, &arguments(&[integer_arg(75)])),
        line(Some(1), 0x11b7, &arguments(&[ref_arg(4)])),
        line(Some(5), 0x1228, &arguments(&[integer_arg(1)])),
    ]
    .concat();
    let references = vec![
        ScriptReference::Form { form: PLAYER },
        ScriptReference::Form { form: ITEM },
        ScriptReference::Form { form: ARMOR },
        ScriptReference::Form { form: CONTAINER },
        ScriptReference::Form { form: DOOR },
    ];

    compiled_quest_script("InventoryScript", body, references)
}

fn add_leveled_item(world: &mut World) {
    let leveled_form = world
        .add_form(LEVELED_ITEM, RecordKind::LeveledItem, 0)
        .expect("leveled form");
    world
        .set_leveled_item(
            leveled_form,
            LeveledItem {
                editor_id: Some("TestLeveled".to_string()),
                entries: vec![LeveledItemEntry {
                    item: ITEM,
                    values: openfnv_data::LeveledItemEntryValues {
                        level: 1,
                        count: 2,
                        extra: 0,
                    },
                    owner: None,
                    condition: None,
                }],
                ..LeveledItem::default()
            },
        )
        .expect("leveled item");
}

fn add_container_and_door(world: &mut World, cell: CellHandle) {
    let mut container = item(ItemKind::Container, "Crate");
    container.contained_items = vec![ContainerEntry {
        item: LEVELED_ITEM,
        values: openfnv_data::ContainerEntryValues { count: 1, extra: 0 },
        owner: None,
        condition: Some(0.5),
    }];
    add_item(world, CONTAINER_BASE, container);

    let door_form = world
        .add_form(DOOR_BASE, RecordKind::Door, 0)
        .expect("door form");
    world
        .set_static(
            door_form,
            Static {
                editor_id: Some("TestDoor".to_string()),
                model: Some("door.nif".to_string()),
                script: None,
            },
        )
        .expect("door");
    add_reference(world, cell, CONTAINER, CONTAINER_BASE);
    add_reference(world, cell, DOOR, DOOR_BASE);
}

fn inventory_world() -> (World, FormId) {
    let (mut world, cell_id) = world();
    let cell = world.cell_by_id(cell_id).expect("cell");
    add_item(&mut world, ITEM, item(ItemKind::Miscellaneous, "Test Item"));
    add_item(&mut world, ARMOR, item(ItemKind::Armor, "Test Armor"));
    add_leveled_item(&mut world);
    add_container_and_door(&mut world, cell);

    (world, cell_id)
}

fn inventory_session() -> Session {
    let (mut world, cell_id) = inventory_world();
    let script_form = world
        .add_form(FormId::from_raw(0x0100_0900), RecordKind::Script, 0)
        .expect("script form");
    world
        .set_script(script_form, inventory_script())
        .expect("script");

    let quest_form = world
        .add_form(FormId::from_raw(0x0100_0901), RecordKind::Quest, 0)
        .expect("quest form");
    world
        .set_quest(
            quest_form,
            Quest {
                editor_id: Some("InventoryQuest".to_string()),
                script: Some(FormId::from_raw(0x0100_0900)),
                flags: 1,
                script_delay: 0.1,
                ..Quest::default()
            },
        )
        .expect("quest");

    let mut session = crate::tests::test_session(world, cell_id, 2);
    session.step(Input::default(), Seconds::new(0.016));

    session
}

fn assert_inventory_state(session: &mut Session) {
    let stacks = session.inventory(PLAYER);
    assert_eq!(stacks.len(), 2);

    let item_stack = stacks
        .iter()
        .find(|stack| stack.item == ITEM)
        .expect("item stack");
    assert_eq!(item_stack.count, 2);

    let armor = stacks
        .iter()
        .find(|stack| stack.item == ARMOR)
        .expect("armor stack");
    assert!(armor.equipped);
    assert_eq!(session.item_value(ARMOR), Some(999));
    assert!(session.pc_can_use_power_armor());
    assert_eq!(session.amount_sold_stolen(), 50);
    assert_eq!(session.barter_gold(PLAYER), Some(75));
    assert_eq!(session.merchant_container(PLAYER), Some(CONTAINER));
    assert_eq!(session.minimal_use(DOOR), Some(true));
}

#[test]
fn session_exposes_script_inventory_and_item_state() {
    let mut session = inventory_session();
    assert_inventory_state(&mut session);
}

#[test]
fn session_saves_and_restores_inventory_equipment_and_barter_state() {
    let session = inventory_session();
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("inventory.ofsave");
    session.save(&path).expect("save");

    let (world, cell_id) = inventory_world();
    let mut loaded = crate::tests::test_session(world, cell_id, 2);
    loaded.load(&path).expect("load");
    assert_inventory_state(&mut loaded);
}

#[test]
fn loading_a_default_inventory_save_clears_runtime_overrides() {
    let mut session = inventory_session();
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("empty-inventory.ofsave");
    let mut document = session.save_document(2).expect("document");
    document.state.inventory = Default::default();
    openfnv_save::write_document(&path, &document).expect("write");

    session.load(&path).expect("load");
    assert!(session.inventory(PLAYER).is_empty());
    assert_eq!(session.item_value(ARMOR), Some(10));
    assert!(!session.pc_can_use_power_armor());
    assert_eq!(session.amount_sold_stolen(), 0);
    assert_eq!(session.barter_gold(PLAYER), None);
    assert_eq!(session.merchant_container(PLAYER), None);
    assert_eq!(session.minimal_use(DOOR), None);
}

#[test]
fn session_inventory_resolves_base_container_leveled_items() {
    let (world, cell_id) = inventory_world();
    let mut session = crate::tests::test_session(world, cell_id, 2);
    let stacks = session.inventory(CONTAINER);

    assert_eq!(stacks.len(), 1);
    assert_eq!(stacks[0].item, ITEM);
    assert_eq!(stacks[0].count, 2);
    assert_eq!(stacks[0].leveled_item, Some(LEVELED_ITEM));
    assert!((stacks[0].condition - 0.5).abs() < 1e-6);
}
