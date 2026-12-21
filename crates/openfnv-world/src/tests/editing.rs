//! Runtime world editing, lookup and form-type tests.

use openfnv_data::{
    Cell as CellData, EnableParent, FormList, Item, ItemKind, LeveledItem, Named, Position,
    RecordKind, Reference as ReferenceData, Rotation, Static, StaticCollection, Transform,
    Worldspace,
};

use crate::World;

use super::{add, id, world_with_worldspace_cell};

fn cell_named(editor_id: &str) -> CellData {
    CellData {
        named: Named {
            editor_id: Some(editor_id.to_string()),
            name: None,
            flags: 0,
        },
        ..CellData::default()
    }
}

fn reference(base: openfnv_core::FormId, editor_id: &str) -> ReferenceData {
    ReferenceData {
        editor_id: Some(editor_id.to_string()),
        base,
        transform: Transform::new(Position::new(1.0, 2.0, 3.0), Rotation::ZERO),
        ..ReferenceData::default()
    }
}

#[test]
fn spawns_and_deletes_runtime_references() {
    let (mut world, _space, cell) = world_with_worldspace_cell(0, 0);
    let base = add(&mut world, 0x810, RecordKind::Static);
    let first = world
        .spawn_reference(
            id(0x810),
            cell,
            Transform::new(Position::new(5.0, 6.0, 7.0), Rotation::ZERO),
            1.0,
        )
        .expect("first spawn");
    let first_form = world
        .reference(first)
        .and_then(|reference| world.form_data(reference.form()))
        .map(|form| form.id())
        .expect("first form");

    assert_eq!(first_form.raw(), 0xFF00_0800);
    assert_eq!(world.reference_base(first_form), Some(id(0x810)));
    assert_eq!(world.reference_cell_id(first_form), Some(id(0x900)));
    assert_eq!(
        world
            .reference_transform(first_form)
            .expect("transform")
            .position
            .z,
        7.0
    );
    assert!(world.delete_reference(first_form));
    assert!(!world.has_reference(first_form));
    assert!(world.form(first_form).is_none());
    assert!(!world.delete_reference(first_form));

    let second = world
        .spawn_reference(id(0x810), cell, Transform::default(), 1.0)
        .expect("second spawn");
    let second_handle = world.reference(second).expect("reference").form();
    let second_form = world.form_data(second_handle).expect("form").id();

    assert_eq!(second_form.raw(), 0xFF00_0801);
    assert_eq!(world.reference_base(second_form), Some(id(0x810)));

    let _ = base;
}

fn add_editable_forms(world: &mut World) {
    let list = add(world, 0x830, RecordKind::FormList);
    world
        .set_form_list(
            list,
            FormList {
                editor_id: Some("TestList".to_string()),
                forms: vec![id(0x810)],
            },
        )
        .expect("form list");

    let leveled = add(world, 0x831, RecordKind::LeveledItem);
    world
        .set_leveled_item(leveled, LeveledItem::default())
        .expect("leveled");

    let item = add(world, 0x820, RecordKind::Item);
    world
        .set_item(
            item,
            Item {
                kind: ItemKind::Weapon,
                ..Item::default()
            },
        )
        .expect("item");
}

#[test]
fn edits_form_lists_leveled_lists_and_water_remaps() {
    let mut world = World::new();
    add_editable_forms(&mut world);

    assert!(world.add_form_to_form_list(id(0x830), id(0x820)));
    assert!(!world.add_form_to_form_list(id(0x899), id(0x820)));

    let forms = &world.form_list_by_form(id(0x830)).expect("list").forms;
    assert_eq!(forms, &[id(0x810), id(0x820)]);
    assert!(world.add_leveled_item_entry(id(0x831), 3, id(0x820), 2, 50.0));
    assert!(!world.add_leveled_item_entry(id(0x899), 3, id(0x820), 2, 50.0));

    let entry = &world
        .leveled_item_by_form(id(0x831))
        .expect("leveled")
        .entries[0];
    assert_eq!((entry.level, entry.item, entry.count), (3, id(0x820), 2));
    assert_eq!(entry.condition, Some(0.5));

    let source = add(&mut world, 0x840, RecordKind::Water);
    let target = add(&mut world, 0x841, RecordKind::Water);
    let _ = (source, target);
    assert!(world.set_water_remap(id(0x840), id(0x841)));
    assert_eq!(world.water_remap(id(0x840)), Some(id(0x841)));
    assert!(!world.set_water_remap(id(0x820), id(0x841)));
    assert_eq!(world.water_remap(id(0x841)), None);
}

#[test]
fn edits_cell_flags_and_looks_up_named_cells_and_worldspaces() {
    let (mut world, space, cell) = world_with_worldspace_cell(0, 0);
    world
        .set_worldspace(
            space,
            Worldspace {
                named: Named {
                    editor_id: Some("Wasteland".to_string()),
                    name: None,
                    flags: 0,
                },
                ..Worldspace::default()
            },
        )
        .expect("worldspace");

    let interior = add(&mut world, 0x901, RecordKind::Cell);
    let interior = world
        .add_cell(interior, cell_named("Saloon"), None)
        .expect("interior");

    assert_eq!(world.cell_by_editor_id("cell"), Some(cell));
    assert_eq!(world.cell_by_editor_id("saloon"), Some(interior));
    assert_eq!(world.interior_cell_by_editor_id("saloon"), Some(interior));
    assert_eq!(world.interior_cell_by_editor_id("cell"), None);
    assert_eq!(world.worldspace_by_editor_id("wasteland"), Some(space));
    assert_eq!(world.worldspace_form_by_name("WASTELAND"), Some(id(0x800)));
    assert_eq!(world.first_worldspace(), Some(space));
    assert_eq!(world.first_worldspace_cell(space), Some(cell));
    assert!(!world.cell(cell).expect("cell").data().is_public());
    assert!(world.set_cell_public(cell, true));
    assert!(world.cell(cell).expect("cell").data().is_public());
    assert!(world.set_cell_public(cell, false));
    assert!(!world.cell(cell).expect("cell").data().is_public());

    let duplicate = add(&mut world, 0x902, RecordKind::Cell);
    let duplicate = world
        .add_cell(duplicate, cell_named("Cell"), None)
        .expect("duplicate");
    assert!(world.cells_share_name(cell, duplicate));
    assert!(!world.cells_share_name(cell, interior));
}

#[test]
fn reports_form_type_codes_and_signatures() {
    let mut world = World::new();
    let stat = add(&mut world, 0x810, RecordKind::Static);
    world
        .set_static(
            stat,
            Static {
                editor_id: Some("TestStatic".to_string()),
                model: None,
                script: None,
            },
        )
        .expect("static");

    let item_form = add(&mut world, 0x820, RecordKind::Item);
    world
        .set_item(
            item_form,
            Item {
                kind: ItemKind::Weapon,
                ..Item::default()
            },
        )
        .expect("item");
    add(&mut world, 0x840, RecordKind::Water);

    assert_eq!(world.form_type_id(id(0x810)), Some(32));
    assert_eq!(world.form_type_signature(id(0x810)), Some("STAT"));
    assert_eq!(world.form_type_id(id(0x820)), Some(40));
    assert_eq!(world.form_type_signature(id(0x820)), Some("WEAP"));
    assert_eq!(world.form_type_id(id(0x840)), Some(78));
    assert_eq!(world.form_type_signature(id(0x840)), Some("WATR"));
    assert_eq!(world.form_type_id(id(0x999)), None);
}

#[test]
fn reports_reference_links_lookup_and_persistent_count() {
    let (mut world, _space, cell) = world_with_worldspace_cell(0, 0);
    let stat = add(&mut world, 0x810, RecordKind::Static);
    let first_form = world
        .add_form(id(0xa00), RecordKind::Reference, 0x400)
        .expect("first form");
    let second_form = add(&mut world, 0xa01, RecordKind::Reference);
    let mut first = reference(id(0x810), "FirstRef");
    first.linked_ref = Some(id(0xa01));

    let mut second = reference(id(0x810), "SecondRef");
    second.enable_parent = Some(EnableParent {
        parent: id(0xa00),
        state: openfnv_data::EnableParentState { opposite: false },
    });
    world
        .place_reference(first_form, stat, cell, first)
        .expect("first");
    world
        .place_reference(second_form, stat, cell, second)
        .expect("second");

    assert_eq!(world.reference_linked_ref(id(0xa00)), Some(id(0xa01)));
    assert_eq!(world.reference_parent_ref(id(0xa01)), Some(id(0xa00)));
    assert_eq!(world.reference_parent_ref(id(0xa00)), None);
    assert_eq!(world.reference_by_editor_id("firstref"), Some(id(0xa00)));
    assert_eq!(world.reference_by_editor_id("missing"), None);
    assert_eq!(world.reference_open_by_default(id(0xa00)), Some(false));
    assert_eq!(world.reference_lock_data(id(0xa00)), None);
    assert_eq!(world.persistent_reference_count(), 1);
}

#[test]
fn stores_static_collections() {
    let mut world = World::new();
    let form = add(&mut world, 0xa40, RecordKind::StaticCollection);
    let collection = StaticCollection {
        editor_id: Some("Fence".to_string()),
        parts: Vec::new(),
    };

    world
        .set_static_collection(form, collection.clone())
        .expect("collection");

    assert_eq!(world.static_collection_data(form), Some(&collection));
}
