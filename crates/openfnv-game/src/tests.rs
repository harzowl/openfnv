//! Session tests with a synthetic cell and the retail cell.

mod debug;
mod fly;
mod physics;
mod sprint;

use std::f32::consts::{PI, TAU};

use openfnv_core::FormId;
use openfnv_data::{
    Cell as CellData, CellGrid, Landscape, Named, RecordKind, Reference as ReferenceData, Rotation,
    Static, Teleport, Transform, Vector3, Worldspace,
};
use openfnv_formats_esm::Signature;
use openfnv_world::{CellHandle, FormHandle, World};

use crate::{DEFAULT_GAME_HOUR, Input, LOOK_LIMIT, Session, SessionError};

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
                lighting: None,
            },
            None,
        )
        .expect("cell");

    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");

    (world, id)
}

fn streaming_world() -> (World, FormId, FormId) {
    let mut world = World::new();
    let space_form = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("worldspace form");
    world
        .set_worldspace(
            space_form,
            Worldspace {
                named: Named::default(),
                climate: None,
            },
        )
        .expect("worldspace");

    for (raw, x) in [(0x900, -18), (0x901, -17)] {
        let id = FormId::from_raw(raw);
        let form = world.add_form(id, RecordKind::Cell, 0).expect("cell form");
        let cell = world
            .add_cell(
                form,
                CellData {
                    named: Named::default(),
                    grid: Some(CellGrid { x, y: 0 }),
                    lighting: None,
                },
                Some(space_form),
            )
            .expect("cell");
        world
            .set_landscape(cell, flat_landscape())
            .expect("landscape");
    }

    (world, FormId::from_raw(0x900), FormId::from_raw(0x901))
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

fn wrap_angle(angle: f32) -> f32 {
    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}

fn look(session: &mut Session, pitch: f32, yaw: f32) {
    session.step(
        Input {
            look: Rotation::new(pitch, 0.0, yaw),
            ..Input::default()
        },
        0.0,
    );
}

fn wrapped_yaw(session: &Session) -> f32 {
    let yaw = session.pose().expect("pose").transform.rotation.yaw;

    assert!((-PI..PI).contains(&yaw), "{yaw}");

    yaw
}

#[test]
fn starts_at_ten_and_advances_time() {
    let (world, id) = world();
    let mut session = Session::new(world, id).expect("session");

    assert!((session.game_hour() - DEFAULT_GAME_HOUR).abs() < 1e-6);

    session.step(Input::default(), 1.0);

    assert!((session.game_hour() - (DEFAULT_GAME_HOUR + 30.0 / 3600.0)).abs() < 1e-4);
}

#[test]
fn sets_the_game_hour_with_day_wrap() {
    let (world, id) = world();
    let mut session = Session::new(world, id).expect("session");

    session.set_game_hour(18.5);

    assert!((session.game_hour() - 18.5).abs() < 1e-6);

    session.set_game_hour(26.0);

    assert!((session.game_hour() - 2.0).abs() < 1e-6);
}

#[test]
fn session_lands_and_walks() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    assert!((start.transform.position.z - 66.1).abs() < 2.0, "{start:?}");

    walk(&mut session, 60);

    let walked = session.pose().expect("pose");

    let distance = walked.transform.position.y - start.transform.position.y;

    assert!(
        (300.0..316.0).contains(&distance),
        "{walked:?} from {start:?}"
    );
}

#[test]
fn buffers_a_jump_until_a_fixed_step() {
    let mut session = settled_session();
    let ground = session.pose().expect("pose").transform.position.z;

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
        peak = peak.max(session.pose().expect("pose").transform.position.z);
    }

    assert!(peak > ground + 2.0, "{peak} from {ground}");
}

#[test]
fn look_applies_on_a_frame_without_a_fixed_step() {
    let mut session = settled_session();
    let start = session.pose().expect("pose").transform.rotation;

    look(&mut session, 0.25, -0.5);

    let looked = session.pose().expect("pose").transform.rotation;

    assert!((looked.pitch - start.pitch - 0.25).abs() < 1e-6);
    assert!((looked.yaw - wrap_angle(start.yaw - 0.5)).abs() < 1e-6);
}

#[test]
fn look_clamps_pitch_to_the_retail_limit() {
    let mut session = settled_session();

    look(&mut session, 10.0, 0.0);
    assert_eq!(
        session.pose().expect("pose").transform.rotation.pitch,
        LOOK_LIMIT
    );

    look(&mut session, -20.0, 0.0);
    assert_eq!(
        session.pose().expect("pose").transform.rotation.pitch,
        -LOOK_LIMIT
    );
}

#[test]
fn look_wraps_yaw() {
    let mut session = settled_session();
    let start = session.pose().expect("pose").transform.rotation.yaw;

    look(&mut session, 0.0, TAU * 2.0);

    let yaw = wrapped_yaw(&session);

    assert!((yaw - start).abs() < 1e-4, "{yaw} from {start}");

    look(&mut session, 0.0, 4.0);

    wrapped_yaw(&session);
}

#[test]
fn static_hulls_block_the_character() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");
    let [x, y, z] = start.transform.position.to_array();
    let hull = [
        [x - 200.0, y + 80.0, z - 50.0],
        [x + 200.0, y + 80.0, z - 50.0],
        [x + 200.0, y + 80.0, z + 100.0],
        [x - 200.0, y + 80.0, z + 100.0],
        [x - 200.0, y + 120.0, z - 50.0],
        [x + 200.0, y + 120.0, z - 50.0],
        [x + 200.0, y + 120.0, z + 100.0],
        [x - 200.0, y + 120.0, z + 100.0],
    ];

    assert!(session.add_static_hull(&hull));

    walk(&mut session, 60);

    let end = session.pose().expect("pose");
    let moved = end.transform.position.y - start.transform.position.y;

    assert!((20.0..120.0).contains(&moved), "{moved}");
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

    assert!((restored.transform.position.x - saved.transform.position.x).abs() < 1e-4);
    assert!((restored.transform.position.y - saved.transform.position.y).abs() < 1e-4);
    assert!((restored.transform.position.z - saved.transform.position.z).abs() < 1e-4);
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
            transform: Transform::default(),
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

    assert!(start.transform.position.z > 8000.0, "{start:?}");
    assert!(
        (walked.transform.position.y - start.transform.position.y).abs() > 50.0,
        "{walked:?} from {start:?}"
    );
}

#[test]
fn follows_the_cell_under_the_player() {
    let (world, start, next) = streaming_world();
    let mut session = Session::new(world, start).expect("session");
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("state.sav");

    openfnv_save::write_state(
        &path,
        openfnv_save::State {
            cell: start,
            transform: Transform::new(Vector3::new(-69_000.0, 0.0, 64.0), Rotation::ZERO),
        },
    )
    .expect("write state");
    session.load(&path).expect("load");
    session.step(Input::default(), 0.0);

    assert_eq!(session.pose().expect("pose").cell, next);
}

fn teleport_reference(
    base: FormId,
    position: Vector3,
    teleport: Option<Teleport>,
) -> ReferenceData {
    ReferenceData {
        editor_id: None,
        base,
        transform: Transform::new(position, Rotation::ZERO),
        scale: 1.0,
        initially_disabled: false,
        enable_parent: None,
        teleport,
    }
}

fn place_door(world: &mut World, base: FormHandle, cell: CellHandle, destination: FormId) {
    let door_form = world
        .add_form(FormId::from_raw(0x804), RecordKind::Reference, 0)
        .expect("door form");

    world
        .place_reference(
            door_form,
            base,
            cell,
            teleport_reference(
                FormId::from_raw(0x802),
                Vector3 {
                    x: -71_680.0,
                    y: 2048.0,
                    z: 0.0,
                },
                Some(Teleport {
                    door: destination,
                    transform: Transform::new(Vector3::new(10.0, 20.0, 30.0), Rotation::yaw(0.5)),
                }),
            ),
        )
        .expect("door");
}

fn door_world() -> (World, FormId, FormId) {
    let (mut world, start_id, _) = streaming_world();
    let start = world.cell_by_id(start_id).expect("start cell");
    let inside_form = world
        .add_form(FormId::from_raw(0x902), RecordKind::Cell, 0)
        .expect("inside form");
    let inside = world
        .add_cell(
            inside_form,
            CellData {
                named: Named::default(),
                grid: None,
                lighting: None,
            },
            None,
        )
        .expect("inside cell");
    let base = world
        .add_form(FormId::from_raw(0x802), RecordKind::Static, 0)
        .expect("base form");
    world.set_static(base, Static::default()).expect("base");

    let destination_form = world
        .add_form(FormId::from_raw(0x803), RecordKind::Reference, 0)
        .expect("destination form");
    world
        .place_reference(
            destination_form,
            base,
            inside,
            teleport_reference(
                FormId::from_raw(0x802),
                Vector3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                None,
            ),
        )
        .expect("destination");

    place_door(&mut world, base, start, FormId::from_raw(0x803));

    (world, start_id, FormId::from_raw(0x902))
}

#[test]
fn enters_an_interior_through_a_door() {
    let (world, start, inside) = door_world();
    let mut session = Session::new(world, start).expect("session");

    assert!(session.activate());

    let pose = session.pose().expect("pose");

    assert_eq!(pose.cell, inside);

    assert!((pose.transform.position.x - 10.0).abs() < 1e-3);
    assert!((pose.transform.position.y - 20.0).abs() < 1e-3);
    assert!((pose.transform.position.z - 96.1).abs() < 1e-3);
    assert!((pose.transform.rotation.yaw + 0.5).abs() < 1e-6);
}
