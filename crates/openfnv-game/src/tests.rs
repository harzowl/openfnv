//! Session tests with a synthetic cell and the retail cell.

use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Landscape, Named, RecordKind};
use openfnv_formats_esm::Signature;
use openfnv_world::World;

use crate::{Input, Session, SessionError};

fn flat_landscape() -> Landscape {
    let mut heights = Vec::with_capacity(1096);

    heights.extend_from_slice(&0.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    Landscape::decode([(Signature::new(*b"VHGT"), heights.as_slice())]).expect("landscape")
}

fn world() -> (World, FormId) {
    let id = FormId::from_raw(0x900);
    let mut world = World::new();
    let form = world.add_form(id, RecordKind::Cell, 0).expect("form");
    let cell = world
        .add_cell(
            form,
            CellData {
                named: Named::default(),
                grid: Some(CellGrid { x: 0, y: 0 }),
            },
            None,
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

fn session_with_directory() -> (Session, tempfile::TempDir) {
    let (world, id) = world();
    let session = Session::new(world, id).expect("session");

    (session, tempfile::tempdir().expect("temp dir"))
}

fn settled_session() -> Session {
    let (world, id) = world();
    let mut session = Session::new(world, id).expect("session");

    settle(&mut session);

    session
}

fn walk(session: &mut Session, frames: usize) {
    for _ in 0..frames {
        session.step(
            Input {
                forward: 1.0,
                ..Input::default()
            },
            1.0 / 60.0,
        );
    }
}

#[test]
fn session_lands_and_walks() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    assert!((start.position[2] - 49.0).abs() < 2.0, "{start:?}");

    walk(&mut session, 60);

    let walked = session.pose().expect("pose");

    let distance = walked.position[1] - start.position[1];

    assert!(
        (170.0..190.0).contains(&distance),
        "{walked:?} from {start:?}"
    );
}

#[test]
fn buffers_a_jump_until_a_fixed_step() {
    let mut session = settled_session();
    let ground = session.pose().expect("pose").position[2];

    // A frame without a fixed step latches the press for the next step.
    session.step(
        Input {
            jump: true,
            ..Input::default()
        },
        0.0,
    );
    session.step(Input::default(), 1.0 / 60.0);

    let mut peak = ground;

    for _ in 0..10 {
        session.step(Input::default(), 1.0 / 60.0);
        peak = peak.max(session.pose().expect("pose").position[2]);
    }

    assert!(peak > ground + 2.0, "{peak} from {ground}");
}

#[test]
fn session_saves_and_restores_the_pose() {
    let (mut session, directory) = session_with_directory();
    let path = directory.path().join("debug.sav");

    settle(&mut session);

    let saved = session.pose().expect("pose");

    session.save(&path).expect("save");

    walk(&mut session, 60);

    assert_ne!(session.pose().expect("pose"), saved);

    session.load(&path).expect("load");

    let restored = session.pose().expect("pose");

    assert!((restored.position[0] - saved.position[0]).abs() < 1e-4);
    assert!((restored.position[1] - saved.position[1]).abs() < 1e-4);
    assert!((restored.position[2] - saved.position[2]).abs() < 1e-4);
    assert_eq!(restored.cell, saved.cell);
}

#[test]
fn a_session_needs_a_cell() {
    let (world, _) = world();

    assert!(matches!(
        Session::new(world, FormId::from_raw(0x901)),
        Err(SessionError::MissingCell { .. })
    ));
}

#[test]
fn a_save_from_another_cell_is_rejected() {
    let (mut session, directory) = session_with_directory();
    let path = directory.path().join("other.sav");

    openfnv_save::write_state(
        &path,
        openfnv_save::State {
            cell: FormId::from_raw(0x901),
            position: [0.0; 3],
            rotation: openfnv_data::Rotation::default(),
        },
    )
    .expect("write");

    assert!(matches!(
        session.load(&path),
        Err(SessionError::WrongCell { .. })
    ));
}

#[test]
fn runs_on_goodsprings_when_available() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let plugins = openfnv_formats_esm::PluginSet::open([path]).expect("open plugin");
    let mut world = World::default();

    openfnv_loader::Loader::load_set(&plugins, &mut world).expect("build world");

    let cell = FormId::from_raw(0x000d_aebb);
    let mut session = Session::new(world, cell).expect("Goodsprings session");

    settle(&mut session);

    let start = session.pose().expect("pose");

    walk(&mut session, 60);

    let walked = session.pose().expect("pose");

    assert!(start.position[2] > 8000.0, "{start:?}");
    assert!(
        (walked.position[1] - start.position[1]).abs() > 50.0,
        "{walked:?} from {start:?}"
    );
}
