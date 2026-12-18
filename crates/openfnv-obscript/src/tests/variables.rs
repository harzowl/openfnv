//! Reference and item script-local tests for ShowVars.

use openfnv_core::FormId;
use openfnv_data::{
    Cell, ContainerEntry, Item, ItemKind, RecordKind, Reference as ReferenceData, Rotation, Script,
    ScriptReference, ScriptVariable, Static, Transform,
};
use openfnv_world::World;

use crate::ScriptRuntime;
use crate::vm::reference::encode_form;

fn form(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn add_form(world: &mut World, raw: u32, kind: RecordKind) {
    world.add_form(form(raw), kind, 0).expect("form");
}

fn add_script(world: &mut World, raw: u32, script: Script) {
    add_form(world, raw, RecordKind::Script);

    let handle = world.form(form(raw)).expect("script form");
    world.set_script(handle, script).expect("script");
}

fn add_static_base(world: &mut World, raw: u32, script: Option<u32>) {
    add_form(world, raw, RecordKind::Static);

    let handle = world.form(form(raw)).expect("static form");
    world
        .set_static(
            handle,
            Static {
                editor_id: Some("ScriptedBase".to_string()),
                model: Some("base.nif".to_string()),
                script: script.map(form),
            },
        )
        .expect("static");
}

fn add_item(
    world: &mut World,
    raw: u32,
    kind: ItemKind,
    script: Option<u32>,
    entries: Vec<ContainerEntry>,
) {
    add_form(world, raw, RecordKind::Item);

    let handle = world.form(form(raw)).expect("item form");
    world
        .set_item(
            handle,
            Item {
                kind,
                script: script.map(form),
                contained_items: entries,
                ..Item::default()
            },
        )
        .expect("item");
}

fn place_reference(world: &mut World, raw: u32, base: u32) -> FormId {
    let cell_id = form(0x0900);

    if world.cell_by_id(cell_id).is_none() {
        add_form(world, 0x0900, RecordKind::Cell);

        let cell = world.form(cell_id).expect("cell form");
        world.add_cell(cell, Cell::default(), None).expect("cell");
    }

    add_form(world, raw, RecordKind::Reference);

    let reference = world.form(form(raw)).expect("reference form");
    let base_handle = world.form(form(base)).expect("base form");
    let cell = world.cell_by_id(cell_id).expect("cell");
    world
        .place_reference(
            reference,
            base_handle,
            cell,
            ReferenceData {
                editor_id: None,
                base: form(base),
                transform: Transform::new(openfnv_core::Position::ZERO, Rotation::ZERO),
                scale: 1.0,
                initially_disabled: false,
                enable_parent: None,
                teleport: None,
                special_render_flags: 0,
            },
        )
        .expect("place");

    form(raw)
}

fn reference_script() -> Script {
    let reference_value = encode_form(form(0x0100_0800));

    Script {
        editor_id: Some("RefScript".to_string()),
        variables: vec![
            ScriptVariable {
                id: 1,
                initial_value: 1.5,
                is_string: false,
                name: Some("fValue".to_string()),
            },
            ScriptVariable {
                id: 2,
                initial_value: 2.9,
                is_string: true,
                name: Some("sCount".to_string()),
            },
            ScriptVariable {
                id: 3,
                initial_value: reference_value,
                is_string: false,
                name: Some("refVar".to_string()),
            },
        ],
        references: vec![ScriptReference::Variable { variable_id: 3 }],
        ..Script::default()
    }
}

fn scripted_world() -> (World, FormId, FormId) {
    let mut world = World::default();
    add_script(&mut world, 0x0200, reference_script());
    add_static_base(&mut world, 0x0210, Some(0x0200));

    let first = place_reference(&mut world, 0x0211, 0x0210);
    let second = place_reference(&mut world, 0x0212, 0x0210);

    (world, first, second)
}

#[test]
fn initializes_and_keeps_separate_reference_script_locals() {
    let (world, first, second) = scripted_world();
    let mut runtime = ScriptRuntime::new(&world);
    let first_view = runtime.show_vars(&world, first);
    assert!(first_view.has_scripts());
    assert_eq!(
        first_view.lines(),
        vec![
            "RefScript->fValue = 1.5000",
            "RefScript->sCount = 2",
            "RefScript->refVar = (01000800)",
        ]
    );

    runtime.set_reference_local(first, 1, 4.25);
    assert_eq!(
        runtime.show_vars(&world, first).lines()[0],
        "RefScript->fValue = 4.2500"
    );
    assert_eq!(
        runtime.show_vars(&world, second).lines()[0],
        "RefScript->fValue = 1.5000"
    );
}

fn item_script_scene() -> (World, FormId, FormId) {
    let mut world = World::default();
    add_script(
        &mut world,
        0x0300,
        Script {
            editor_id: Some("ItemScript".to_string()),
            variables: vec![ScriptVariable {
                id: 1,
                initial_value: 3.25,
                is_string: false,
                name: Some("fWeight".to_string()),
            }],
            ..Script::default()
        },
    );
    add_item(
        &mut world,
        0x0310,
        ItemKind::Miscellaneous,
        Some(0x0300),
        vec![],
    );
    add_item(
        &mut world,
        0x0311,
        ItemKind::Container,
        None,
        vec![ContainerEntry {
            item: form(0x0310),
            count: 2,
            owner: None,
            extra: 0,
            condition: None,
        }],
    );

    let container = place_reference(&mut world, 0x0312, 0x0311);
    add_script(
        &mut world,
        0x0301,
        Script {
            editor_id: Some("EmptyScript".to_string()),
            ..Script::default()
        },
    );
    add_static_base(&mut world, 0x0320, Some(0x0301));

    let empty = place_reference(&mut world, 0x0321, 0x0320);

    (world, container, empty)
}

#[test]
fn exposes_container_item_script_locals_and_empty_scripts() {
    let (world, container, empty) = item_script_scene();
    let mut runtime = ScriptRuntime::new(&world);

    let item_view = runtime.show_vars(&world, container);
    assert!(item_view.reference.is_none());
    assert_eq!(item_view.lines(), vec!["ItemScript->fWeight = 3.2500"]);

    let empty_view = runtime.show_vars(&world, empty);
    assert!(empty_view.has_scripts());
    assert_eq!(
        empty_view.lines(),
        vec!["No variables in script EmptyScript"]
    );
}
