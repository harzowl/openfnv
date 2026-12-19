//! Console cell-travel and reference-selection tests.

use bevy::prelude::App;
use openfnv_core::FormId;
use openfnv_data::{
    Cell as CellData, CellGrid, Named, RecordKind, Reference as ReferenceData, Rotation, Static,
    Transform, Worldspace,
};
use openfnv_world::World;

use super::super::{app_with_session, flat_cell, flat_landscape};
use super::settings::assert_lines;
use crate::SessionHost;
use openfnv_game::Session;

const REFERENCE: u32 = 0x0100_0904;
const INTERIOR: u32 = 0x0000_0abe;
const SECOND_EXTERIOR: u32 = 0x0000_0abd;

fn named(editor_id: &str) -> Named {
    Named {
        editor_id: Some(editor_id.to_string()),
        name: None,
        flags: 0,
    }
}

fn seed_worldspace_and_cells(world: &mut World, space_handle: openfnv_world::FormHandle) {
    world
        .set_worldspace(
            space_handle,
            Worldspace {
                named: named("Wasteland"),
                ..Worldspace::default()
            },
        )
        .expect("worldspace");

    let interior_form = world
        .add_form(FormId::from_raw(INTERIOR), RecordKind::Cell, 0)
        .expect("interior form");
    world
        .add_cell(
            interior_form,
            CellData {
                named: named("Saloon"),
                ..CellData::default()
            },
            None,
        )
        .expect("interior cell");

    let exterior_form = world
        .add_form(FormId::from_raw(SECOND_EXTERIOR), RecordKind::Cell, 0)
        .expect("exterior form");
    let exterior_cell = world
        .add_cell(
            exterior_form,
            CellData {
                named: named("Goodsprings"),
                grid: Some(CellGrid { x: 5, y: 6 }),
                ..CellData::default()
            },
            Some(space_handle),
        )
        .expect("exterior cell");
    let landscape = flat_landscape();

    world
        .set_landscape(exterior_cell, landscape)
        .expect("landscape");
}

fn seed_reference(world: &mut World, cell_id: FormId) {
    let base = world
        .add_form(FormId::from_raw(0x0100_0900), RecordKind::Static, 0)
        .expect("static form");
    world
        .set_static(
            base,
            Static {
                editor_id: Some("ConsoleStatic".to_string()),
                model: None,
                script: None,
                bounds: None,
            },
        )
        .expect("static");

    let reference_form = world
        .add_form(FormId::from_raw(REFERENCE), RecordKind::Reference, 0)
        .expect("reference form");
    let cell = world.cell_by_id(cell_id).expect("start cell");
    let transform = Transform::new(
        openfnv_data::Position::new(12.0, 34.0, 56.0),
        Rotation::new(
            openfnv_data::Radians::new(0.0),
            openfnv_data::Radians::new(0.0),
            openfnv_data::Radians::new(0.0),
        ),
    );
    world
        .place_reference(
            reference_form,
            base,
            cell,
            ReferenceData {
                editor_id: Some("ConsoleRef".to_string()),
                base: FormId::from_raw(0x0100_0900),
                transform,
                ..ReferenceData::default()
            },
        )
        .expect("reference");
}

fn world_with_travel_and_reference() -> (World, FormId) {
    let (mut world, cell_id) = flat_cell();
    let space_handle = world.form(FormId::from_raw(0x800)).expect("worldspace");

    seed_worldspace_and_cells(&mut world, space_handle);
    seed_reference(&mut world, cell_id);

    (world, cell_id)
}

fn world_app() -> App {
    let (world, cell_id) = world_with_travel_and_reference();
    let session = Session::new(world, cell_id, 2).expect("session");

    app_with_session(session)
}

#[test]
fn console_pick_ref_selects_and_delete_reference_removes_target() {
    let mut app = world_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_lines("prid 01000904", &mut host, None, true, &[]);
    assert_eq!(host.selected_reference(), Some(FormId::from_raw(REFERENCE)));
    assert_lines("player.getpos x", &mut host, None, true, &["x = 14336.00"]);
    assert_lines("getpos x", &mut host, None, true, &["x = 12.00"]);
    assert_lines("getangle z", &mut host, None, true, &["z = 0.00"]);
    assert_lines("zap", &mut host, None, true, &[]);
    assert_eq!(host.selected_reference(), None);
    assert!(
        !host
            .session
            .as_ref()
            .expect("session")
            .with_world(|world| world.has_reference(FormId::from_raw(REFERENCE)))
    );
}

fn assert_travel(host: &mut SessionHost, command: &str, cell: u32) {
    let result = crate::console::commands::execute_line_result(command, host, None, None);

    assert!(result.success);
    assert!(result.close_console);
    assert_eq!(host.pose().expect("pose").cell, FormId::from_raw(cell));
}

#[test]
fn console_cell_travel_commands_switch_cells_and_close_console() {
    let mut app = world_app();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert_travel(&mut host, "coe 5 6", SECOND_EXTERIOR);
    assert_travel(&mut host, "coc Saloon", INTERIOR);
    assert_travel(&mut host, "coc Goodsprings", SECOND_EXTERIOR);
    assert_travel(&mut host, "cow Wasteland 3 4", 0x0000_0abc);
    assert_travel(&mut host, "cow 00000800 5 6", SECOND_EXTERIOR);
    assert_travel(&mut host, "coc Wasteland", 0x0000_0abc);

    let missing =
        crate::console::commands::execute_line_result("coc Missing", &mut host, None, None);

    assert!(!missing.close_console);
}
