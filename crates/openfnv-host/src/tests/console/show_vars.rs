//! Console `ShowVars` reference and item script-local tests.

use openfnv_core::FormId;
use openfnv_world::World;

use openfnv_data::{
    ContainerEntry, Item, ItemKind, Position, RecordKind, Reference as ReferenceData, Rotation,
    Script, ScriptReference, ScriptVariable, Static, Transform,
};
use openfnv_game::Session;

use super::super::{app_with_session, flat_cell};
use super::settings::assert_lines;
use crate::SessionHost;

fn new_form(world: &mut World, raw: u32, kind: RecordKind) -> openfnv_world::FormHandle {
    let id = FormId::from_raw(raw);

    world.add_form(id, kind, 0).expect("form")
}

fn register_script(world: &mut World, raw: u32, record: Script) {
    let handle = new_form(world, raw, RecordKind::Script);

    world.set_script(handle, record).expect("script");
}

fn script_variable(id: u32, value: f64, is_string: bool, name: &str) -> ScriptVariable {
    ScriptVariable {
        id,
        initial_value: value,
        is_string,
        name: Some(name.to_string()),
    }
}

fn register_static(world: &mut World, raw: u32, script: Option<u32>) {
    let handle = new_form(world, raw, RecordKind::Static);

    world
        .set_static(
            handle,
            Static {
                editor_id: Some("ScriptedBase".to_string()),
                model: Some("base.nif".to_string()),
                script: script.map(FormId::from_raw),
                bounds: None,
            },
        )
        .expect("static");
}

fn register_item(
    world: &mut World,
    raw: u32,
    kind: ItemKind,
    script: Option<u32>,
    entries: Vec<ContainerEntry>,
) {
    let handle = new_form(world, raw, RecordKind::Item);

    world
        .set_item(
            handle,
            Item {
                kind,
                script: script.map(FormId::from_raw),
                contained_items: entries,
                ..Item::default()
            },
        )
        .expect("item");
}

fn place_ref(world: &mut World, cell_id: FormId, raw: u32, base: u32) {
    let reference = new_form(world, raw, RecordKind::Reference);
    let base_handle = world.form(FormId::from_raw(base)).expect("base form");
    let cell = world.cell_by_id(cell_id).expect("cell");
    let data = ReferenceData {
        editor_id: Some("ScriptedRef".to_string()),
        base: FormId::from_raw(base),
        transform: Transform::new(Position::ZERO, Rotation::ZERO),
        scale: 1.0,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
        ..Default::default()
    };

    world
        .place_reference(reference, base_handle, cell, data)
        .expect("reference");
}

fn seed_scripts(world: &mut World) {
    register_script(
        world,
        0xa00,
        Script {
            editor_id: Some("RefScript".to_string()),
            variables: vec![
                script_variable(1, 1.5, false, "fValue"),
                script_variable(2, 2.9, true, "sCount"),
                script_variable(
                    3,
                    f64::from_bits(u64::from(0x0100_0800u32)),
                    false,
                    "refVar",
                ),
            ],
            references: vec![ScriptReference::Variable { variable_id: 3 }],
            ..Script::default()
        },
    );
    register_script(
        world,
        0xa01,
        Script {
            editor_id: Some("EmptyScript".to_string()),
            ..Script::default()
        },
    );
    register_script(
        world,
        0xa02,
        Script {
            editor_id: Some("ItemScript".to_string()),
            variables: vec![script_variable(1, 3.25, false, "fWeight")],
            ..Script::default()
        },
    );
    register_script(
        world,
        0xa03,
        Script {
            editor_id: Some("ContainerScript".to_string()),
            variables: vec![script_variable(1, 7.9, true, "iCount")],
            ..Script::default()
        },
    );
}

fn seed_objects(world: &mut World, cell_id: FormId) {
    register_static(world, 0xa10, Some(0xa00));
    place_ref(world, cell_id, 0xa11, 0xa10);
    register_static(world, 0xa12, Some(0xa01));
    place_ref(world, cell_id, 0xa13, 0xa12);
    register_static(world, 0xa14, None);
    place_ref(world, cell_id, 0xa15, 0xa14);

    register_item(world, 0xa20, ItemKind::Miscellaneous, Some(0xa02), vec![]);

    let entry = ContainerEntry {
        item: FormId::from_raw(0xa20),
        count: 2,
        owner: None,
        extra: 0,
        condition: None,
    };
    register_item(
        world,
        0xa21,
        ItemKind::Container,
        Some(0xa03),
        vec![entry.clone()],
    );
    place_ref(world, cell_id, 0xa22, 0xa21);
    register_item(world, 0xa23, ItemKind::Container, None, vec![entry]);
    place_ref(world, cell_id, 0xa24, 0xa23);
}

#[test]
fn console_show_vars_prints_reference_and_item_script_locals() {
    let (mut world, cell_id) = flat_cell();
    seed_scripts(&mut world);
    seed_objects(&mut world, cell_id);

    let mut app = app_with_session(Session::new(world, cell_id, 2).expect("session"));
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines(
        "0xA11->sv",
        &mut host,
        None,
        true,
        &[
            "RefScript->fValue = 1.5000",
            "RefScript->sCount = 2",
            "RefScript->refVar = (01000800)",
        ],
    );
    assert_lines(
        "0xA13->sv",
        &mut host,
        None,
        true,
        &["No variables in script EmptyScript"],
    );
    assert_lines(
        "0xA22->sv",
        &mut host,
        None,
        true,
        &[
            "ContainerScript->iCount = 7",
            "ItemScript->fWeight = 3.2500",
        ],
    );
    assert_lines(
        "0xA24->sv",
        &mut host,
        None,
        true,
        &["ItemScript->fWeight = 3.2500"],
    );
    assert_lines(
        "0xA15->sv",
        &mut host,
        None,
        true,
        &[
            "--- Global Variables -----------------------------",
            "GameHour = 10.0000",
            "GameDaysPassed = 0.0000",
        ],
    );
}
