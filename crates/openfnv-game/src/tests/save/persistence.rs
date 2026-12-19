//! Session save and load tests.

use openfnv_core::{FormId, Position};
use openfnv_data::{CellGrid, Rotation, Transform};

use super::super::{settle, streaming_world, walk, world};
use crate::Session;

fn session_with_directory() -> (Session, tempfile::TempDir) {
    let (world, id) = world();
    let session = Session::new(world, id, 2).expect("session");
    let directory = tempfile::tempdir().expect("temp dir");

    (session, directory)
}

fn streaming_session() -> (Session, tempfile::TempDir) {
    let (world, start, _) = streaming_world();
    let session = Session::new(world, start, 2).expect("session");
    let directory = tempfile::tempdir().expect("temp dir");

    (session, directory)
}

pub(super) fn save_document(
    place: openfnv_save::Place,
    transform: Transform,
) -> openfnv_save::SaveDocument {
    openfnv_save::SaveDocument {
        header: openfnv_save::Header::new(1, "Tester", "Test", 0),
        plugins: vec!["FalloutNV.esm".to_string()],
        state: openfnv_save::SaveState {
            place,
            transform,
            globals: Vec::new(),
            inventory: Default::default(),
        },
    }
}

fn load_saved_place(
    session: &mut Session,
    directory: &tempfile::TempDir,
    name: &str,
    place: openfnv_save::Place,
) {
    let path = directory.path().join(name);
    let transform = Transform::new(Position::new(-69_000.0, 0.0, 64.0), Rotation::ZERO);
    let document = save_document(place, transform);

    openfnv_save::write_document(&path, &document).expect("write");
    session.load(&path).expect("load");
}

#[test]
fn session_saves_and_restores_the_pose() {
    let (mut session, directory) = session_with_directory();
    let path = directory.path().join("save.ofsave");

    settle(&mut session);

    let saved = session.pose().expect("pose");

    session.save(&path).expect("save");
    walk(&mut session, 60);

    assert_ne!(session.pose().expect("pose"), saved);

    session.load(&path).expect("load");

    let restored = session.pose().expect("pose");

    assert!((restored.transform.position.x - saved.transform.position.x).abs() < 1e-4);
    assert!((restored.transform.position.y - saved.transform.position.y).abs() < 1e-4);
    assert!((restored.transform.position.z - saved.transform.position.z).abs() < 1e-4);
    assert_eq!(restored.cell, saved.cell);
}

#[test]
fn a_save_for_a_missing_cell_is_rejected() {
    let (mut session, directory) = session_with_directory();
    let path = directory.path().join("other.ofsave");
    let document = save_document(
        openfnv_save::Place::Interior {
            cell: FormId::from_raw(0x901),
        },
        Transform::default(),
    );

    openfnv_save::write_document(&path, &document).expect("write");

    assert!(matches!(
        session.load(&path),
        Err(crate::SessionError::MissingCell { .. })
    ));
}

#[test]
fn a_save_switches_to_its_exterior_cell() {
    let (mut session, directory) = streaming_session();

    load_saved_place(
        &mut session,
        &directory,
        "exterior.ofsave",
        openfnv_save::Place::Exterior {
            worldspace: FormId::from_raw(0x800),
            grid: CellGrid { x: -17, y: 0 },
        },
    );

    assert_eq!(session.pose().expect("pose").cell, FormId::from_raw(0x901));
}

#[test]
fn follows_the_cell_under_the_player() {
    let (world, start, next) = streaming_world();
    let mut session = Session::new(world, start, 2).expect("session");
    let directory = tempfile::tempdir().expect("temp dir");

    load_saved_place(
        &mut session,
        &directory,
        "state.ofsave",
        openfnv_save::Place::Interior { cell: start },
    );
    session.step(crate::Input::default(), openfnv_core::Seconds::new(0.0));

    assert_eq!(session.pose().expect("pose").cell, next);
}
