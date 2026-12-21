//! Cell water surface and underwater checks.

use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Named, RecordKind, Worldspace};
use openfnv_world::World;

use super::super::{flat_landscape, settle};

pub(super) fn water_world(flags: u8, height: Option<f32>, default: Option<f32>) -> (World, FormId) {
    let id = FormId::from_raw(0x900);
    let mut world = World::default();
    let worldspace_form = FormId::from_raw(0x800);
    let space = world
        .add_form(worldspace_form, RecordKind::Worldspace, 0)
        .expect("worldspace form");
    let worldspace = Worldspace {
        inheritance: openfnv_data::WorldspaceInheritance {
            default_water_height: default.unwrap_or(0.0),
            ..openfnv_data::WorldspaceInheritance::default()
        },
        ..Worldspace::default()
    };
    world.set_worldspace(space, worldspace).expect("worldspace");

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

#[test]
fn underwater_follows_cell_water_height_and_flag() {
    let (world, id) = water_world(0x2, Some(500.0), None);
    let mut session = crate::tests::test_session(world, id, 2);

    assert_eq!(session.water_height(), Some(500.0));

    // The entry spawn starts on the water surface and falls into the water.
    settle(&mut session);

    assert!(session.is_underwater());

    let (world, id) = water_world(0x2, None, Some(-100_000.0));
    let session = crate::tests::test_session(world, id, 2);

    assert_eq!(session.water_height(), Some(-100_000.0));
    assert!(!session.is_underwater());

    let (world, id) = water_world(0, Some(100_000.0), Some(100_000.0));
    let session = crate::tests::test_session(world, id, 2);

    assert_eq!(session.water_height(), None);
    assert!(!session.is_underwater());
}
