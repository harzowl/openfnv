//! Cell water surface and underwater checks.

use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Named, RecordKind, Worldspace};
use openfnv_world::World;

use super::flat_landscape;
use crate::{Input, Session};

pub(super) fn water_world(flags: u8, height: Option<f32>, default: Option<f32>) -> (World, FormId) {
    let id = FormId::from_raw(0x900);
    let mut world = World::new();
    let space = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("worldspace form");
    world
        .set_worldspace(
            space,
            Worldspace {
                default_water_height: default.unwrap_or(0.0),
                ..Worldspace::default()
            },
        )
        .expect("worldspace");

    let form = world.add_form(id, RecordKind::Cell, 0).expect("cell form");
    let cell = world
        .add_cell(
            form,
            CellData {
                named: Named {
                    flags,
                    ..Named::default()
                },
                grid: Some(CellGrid { x: 0, y: 0 }),
                water_height: height,
                ..CellData::default()
            },
            Some(space),
        )
        .expect("cell");
    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");

    (world, id)
}

fn settle(session: &mut Session) {
    for _ in 0..180 {
        session.step(Input::default(), 1.0 / 60.0);
    }
}

#[test]
fn underwater_follows_cell_water_height_and_flag() {
    let (world, id) = water_world(0x2, Some(500.0), None);
    let mut session = Session::new(world, id, 2).expect("session");

    assert_eq!(session.water_height(), Some(500.0));

    // The entry spawn starts on the water surface and falls into the water.
    settle(&mut session);

    assert!(session.is_underwater());

    let (world, id) = water_world(0x2, None, Some(-100_000.0));
    let session = Session::new(world, id, 2).expect("session");

    assert_eq!(session.water_height(), Some(-100_000.0));
    assert!(!session.is_underwater());

    let (world, id) = water_world(0, Some(100_000.0), Some(100_000.0));
    let session = Session::new(world, id, 2).expect("session");

    assert_eq!(session.water_height(), None);
    assert!(!session.is_underwater());
}
