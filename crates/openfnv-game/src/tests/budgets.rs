//! Startup, cell-switch and frame budget checks on synthetic worlds.

use std::time::{Duration, Instant};

use openfnv_core::{FormId, Position, Seconds};
use openfnv_data::{CellGrid, RecordKind, Rotation, Transform, Worldspace};

use super::save::save_document;
use super::{add_landscape_cell, settle};
use crate::{Input, Session};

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
    let mut session = Session::new(world, start, 2).expect("session");
    let startup = begin.elapsed();

    assert!(startup < Duration::from_secs(1), "startup took {startup:?}");
    assert_eq!(session.pose().expect("pose").cell, start);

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
}

#[test]
fn frame_steps_stay_within_budget() {
    let (world, _, start) = budget_world();
    let mut session = Session::new(world, start, 2).expect("session");
    settle(&mut session);

    let frames = 240usize;
    let begin = Instant::now();

    for _ in 0..frames {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));
    }

    let elapsed = begin.elapsed();
    let per_frame = elapsed / u32::try_from(frames).expect("frame count");

    assert!(
        per_frame < Duration::from_millis(20),
        "average frame step took {per_frame:?} over {frames} frames"
    );
}
