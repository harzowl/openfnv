//! Physics replacement tests.

use openfnv_core::{Acceleration, FormId, Seconds};
use openfnv_data::CellGrid;
use openfnv_physics::PhysicsWorld;
use openfnv_world::World;

use crate::Input;

use super::super::{add_landscape_cell, settled_session};

#[test]
fn keeps_a_jump_rising_across_a_physics_replacement() {
    let mut session = settled_session();

    session.step(
        Input {
            jump: true,
            ..Input::default()
        },
        Seconds::new(1.0 / 60.0),
    );

    let before = session.pose().expect("pose").transform.position.z;
    let mut physics = openfnv_physics::PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    session.with_world(|world| {
        crate::TerrainAddStats::add_window(&mut physics, world, session.cell(), 2);
    });

    let cell = session.pose().expect("pose").cell;

    assert!(session.replace_physics(physics, cell));

    let mut peak = before;

    for _ in 0..8 {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));

        let height = session.pose().expect("pose").transform.position.z;
        peak = peak.max(height);
    }

    assert!(peak > before + 20.0, "{peak} from {before}");
}

#[test]
fn terrain_window_follows_the_cell_radius() {
    let mut world = World::new();

    for (raw, x) in [(0x900, 0), (0x901, 1), (0x902, 2)] {
        add_landscape_cell(&mut world, raw, CellGrid { x, y: 0 }, None);
    }

    let center = world
        .cell_by_id(FormId::from_raw(0x900))
        .expect("center cell");
    let mut narrow = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    crate::TerrainAddStats::add_window(&mut narrow, &world, center, 1);
    assert_eq!(narrow.body_count(), 2);

    let mut wide = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    crate::TerrainAddStats::add_window(&mut wide, &world, center, 2);
    assert_eq!(wide.body_count(), 3);
}
