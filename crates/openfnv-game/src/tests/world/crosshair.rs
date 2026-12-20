//! Crosshair target and visibility transition tests.

use openfnv_core::{Extents, FormId, Position, Seconds};
use openfnv_data::{
    Quest, RecordKind, Rotation, Script, ScriptHeader, ScriptReference, Static, Transform,
};
use openfnv_test_support::script::{arguments, begin_end_bytecode, integer_arg, line};

use super::super::{Input, world};
use super::activation::{replace_with_hull, teleport_reference};
use crate::Session;

fn place_test_reference(
    world: &mut openfnv_world::World,
    cell_id: FormId,
    base_raw: u32,
    reference_raw: u32,
    kind: RecordKind,
    disabled: bool,
) -> FormId {
    let cell = world.cell_by_id(cell_id).expect("cell");
    let base = world
        .add_form(FormId::from_raw(base_raw), kind, 0)
        .expect("base");

    world
        .set_static(base, Static::default())
        .expect("static data");

    let reference = FormId::from_raw(reference_raw);
    let form = world
        .add_form(reference, RecordKind::Reference, 0)
        .expect("reference form");
    let mut data = teleport_reference(
        FormId::from_raw(base_raw),
        Position::new(2048.0, 2080.0, 0.0),
        None,
    );
    data.initially_disabled = disabled;
    data.transform = Transform::new(Position::new(2048.0, 2080.0, 0.0), Rotation::ZERO);

    world
        .place_reference(form, base, cell, data)
        .expect("reference");

    reference
}

fn crosshair_session(kind: RecordKind, disabled: bool) -> Session {
    let (mut world, cell_id) = world();
    let reference = place_test_reference(&mut world, cell_id, 0x820, 0x821, kind, disabled);
    let mut session = Session::new(world, cell_id, 2).expect("session");

    replace_with_hull(
        &mut session,
        Some(reference),
        Position::new(2068.0, 2128.0, 120.0),
        Extents::new(10.0, 10.0, 10.0),
    );

    session
}

#[test]
fn crosshair_fills_for_non_door_interactables() {
    let session = crosshair_session(RecordKind::Activator, false);

    assert!(session.crosshair_filled());
    assert!(session.crosshair_target().is_some());
    assert!(session.activation_target().is_none());
}

#[test]
fn crosshair_skips_disabled_interactables_and_world_geometry() {
    let disabled = crosshair_session(RecordKind::Activator, true);
    let world_geometry = crosshair_session(RecordKind::Static, false);

    assert!(!disabled.crosshair_filled());
    assert!(!world_geometry.crosshair_filled());
}

#[test]
fn crosshair_visibility_follows_disabled_movement() {
    let (mut world, cell_id) = world();
    let bytecode = begin_end_bytecode(&[line(
        None,
        0x1061,
        &arguments(&[
            integer_arg(1),
            integer_arg(0),
            integer_arg(0),
            integer_arg(0),
            integer_arg(0),
            integer_arg(0),
            integer_arg(0),
        ]),
    )]);
    let script_form = add_movement_script(&mut world, bytecode);
    let quest_form = world
        .add_form(FormId::from_raw(0x831), RecordKind::Quest, 0)
        .expect("quest form");

    world
        .set_quest(
            quest_form,
            Quest {
                editor_id: Some("CrosshairControls".to_string()),
                script: Some(script_form),
                flags: 0x01,
                priority: 50,
                script_delay: 0.1,
                ..Quest::default()
            },
        )
        .expect("quest");

    let mut session = Session::new(world, cell_id, 0).expect("session");

    assert!(session.crosshair_visible());
    session.step(Input::default(), Seconds::new(0.1));
    assert!(session.disabled_controls().movement);
    assert!(!session.crosshair_visible());
}

fn add_movement_script(world: &mut openfnv_world::World, bytecode: Vec<u8>) -> FormId {
    let script_form = FormId::from_raw(0x830);
    let handle = world
        .add_form(script_form, RecordKind::Script, 0)
        .expect("script form");
    let script = Script {
        editor_id: Some("DisableMovement".to_string()),
        header: ScriptHeader {
            is_compiled: true,
            data_size: bytecode.len() as u32,
            is_quest: true,
            ..ScriptHeader::default()
        },
        bytecode,
        variables: Vec::new(),
        references: Vec::<ScriptReference>::new(),
        ..Script::default()
    };

    world.set_script(handle, script).expect("script");

    script_form
}
