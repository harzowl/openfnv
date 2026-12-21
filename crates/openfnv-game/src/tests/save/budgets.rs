//! Startup, cell-switch and frame budget checks on synthetic worlds.

use std::time::{Duration, Instant};

use openfnv_core::{FormId, Position, Seconds};
use openfnv_data::{CellGrid, RecordKind, Rotation, Transform, Worldspace};
use openfnv_physics::PhysicsWorld;

use super::super::{add_landscape_cell, settle};
use super::persistence::save_document;
use crate::{Input, TerrainAddStats, TerrainWindowSnapshot};

/// Builds a 5 by 5 exterior grid with landscapes and a centre start cell.
fn budget_world() -> (openfnv_world::World, FormId, FormId) {
    let mut world = openfnv_world::World::new();
    let space = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("worldspace form");

    world
        .set_worldspace(space, Worldspace::default())
        .expect("worldspace");

    let mut start = None;
    let mut raw = 0x1000u32;

    for x in -2..=2 {
        for y in -2..=2 {
            let id = FormId::from_raw(raw);
            raw += 1;
            add_landscape_cell(&mut world, id.raw(), CellGrid { x, y }, Some(space));

            if x == 0 && y == 0 {
                start = Some(id);
            }
        }
    }

    (world, FormId::from_raw(0x800), start.expect("centre cell"))
}

#[test]
fn startup_and_cell_switch_stay_within_budget() {
    let (world, space, start) = budget_world();
    let begin = Instant::now();
    let mut session = crate::tests::test_session(world, start, 2);
    let startup = begin.elapsed();

    assert!(startup < Duration::from_secs(1), "startup took {startup:?}");
    assert_eq!(session.pose().expect("pose").cell, start);
    assert_eq!(session.loaded_cell_count(), 0);
    assert_eq!(session.pending_cell_records(), 0);

    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("switch.ofsave");
    let destination = FormId::from_raw(0x1001);

    let place = openfnv_save::Place::Exterior {
        worldspace: space,
        grid: CellGrid { x: -2, y: -1 },
    };
    let transform = Transform::new(Position::new(-8192.0, -4096.0, 100.0), Rotation::ZERO);

    openfnv_save::write_document(&path, &save_document(place, transform)).expect("write save");

    let begin = Instant::now();
    session.load(&path).expect("load switch");

    let switch = begin.elapsed();

    assert!(
        switch < Duration::from_secs(1),
        "cell switch took {switch:?}"
    );
    assert_eq!(session.pose().expect("pose").cell, destination);
    assert_eq!(session.loaded_cell_count(), 0);
    assert_eq!(session.pending_cell_records(), 0);
}

#[test]
fn frame_steps_stay_within_budget() {
    let (world, _, start) = budget_world();
    let mut session = crate::tests::test_session(world, start, 2);
    settle(&mut session);

    let start_cell = session.pose().expect("pose").cell;
    let frames = 240usize;
    let begin = Instant::now();
    let mut cell_changes = 0usize;

    for _ in 0..frames {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));

        if session.pose().expect("pose").cell != start_cell {
            cell_changes += 1;
        }
    }

    let elapsed = begin.elapsed();
    let per_frame = elapsed / u32::try_from(frames).expect("frame count");

    assert!(
        per_frame < Duration::from_millis(20),
        "average frame step took {per_frame:?} over {frames} frames"
    );
    assert_eq!(cell_changes, 0, "stationary frames must not switch cells");
    assert_eq!(session.loaded_cell_count(), 0);
    assert_eq!(session.pending_cell_records(), 0);
}

#[test]
fn terrain_window_snapshot_reports_deterministic_collider_counts() {
    let (world, _space, start) = budget_world();
    let cell = world.cell_by_id(start).expect("start cell");
    let snapshot = TerrainWindowSnapshot::builder()
        .world(&world)
        .cell(cell)
        .radius(2)
        .build();

    assert_eq!(snapshot.cells.len(), 25);

    let mut physics = PhysicsWorld::new(openfnv_core::Acceleration::new(0.0, 0.0, -800.0));
    let stats = TerrainAddStats::add_to(&mut physics, &snapshot);

    assert_eq!(
        stats,
        TerrainAddStats {
            added: 25,
            rejected: 0,
        }
    );
}
