//! Activation pick and load-door tests.

use openfnv_core::{Acceleration, Extents, FormId, Radians, Seconds};
use openfnv_data::{
    Cell as CellData, Position, RecordKind, Reference as ReferenceData, Rotation, Static, Teleport,
    Transform,
};
use openfnv_physics::PhysicsWorld;
use openfnv_world::{CellHandle, FormHandle, ReferenceHandle, World};

use super::super::add_setting;
use super::super::{Input, streaming_world, world};
use crate::Session;

pub(super) fn teleport_reference(
    base: FormId,
    position: Position,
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
        ..Default::default()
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
                Position {
                    x: -71_680.0,
                    y: 2048.0,
                    z: 0.0,
                },
                Some(Teleport {
                    door: destination,
                    transform: Transform::new(
                        Position::new(10.0, 20.0, 30.0),
                        Rotation::yaw(Radians::new(0.5)),
                    ),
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
        .add_cell(inside_form, CellData::default(), None)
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
                Position {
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

fn form_of(session: &Session, reference: ReferenceHandle) -> FormId {
    session.with_world(|world| {
        let reference = world.reference(reference).expect("reference");
        let form = reference.form();

        world.form_data(form).expect("form").id()
    })
}

type Hull = (Option<FormId>, Position, Extents);

fn replace_with_hulls(session: &mut Session, hulls: &[Hull]) {
    let mut physics = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));

    for &(owner, center, half) in hulls {
        let hull = openfnv_test_support::box_hull(center, half);
        let added = match owner {
            Some(form) => physics.add_owned_static_convex_hull(form, &hull),
            None => physics.add_static_convex_hull(&hull),
        };

        assert!(added.is_some());
    }

    let cell = session.pose().expect("pose").cell;

    assert!(session.replace_physics(physics, cell));
}

pub(super) fn replace_with_hull(
    session: &mut Session,
    owner: Option<FormId>,
    center: Position,
    half: Extents,
) {
    replace_with_hulls(session, &[(owner, center, half)]);
}

fn door_collision(session: &mut Session) {
    replace_with_hull(
        session,
        Some(FormId::from_raw(0x804)),
        Position::new(-71_680.0, 2098.0, 120.0),
        Extents::new(25.0, 5.0, 30.0),
    );
}

fn add_float_setting(world: &mut World, raw: u32, editor_id: &str, value: f32) {
    add_setting(world, raw, editor_id, value.to_le_bytes().to_vec());
}

fn empty_door_session() -> Session {
    let (world, start, _) = door_world();

    Session::new(world, start, 2).expect("session")
}

fn door_session_with_setting(editor_id: &str, data: Vec<u8>) -> Session {
    let (mut world, start, _) = door_world();

    add_setting(&mut world, 0x820, editor_id, data);

    Session::new(world, start, 2).expect("session")
}

fn door_session() -> Session {
    let mut session = empty_door_session();

    door_collision(&mut session);

    session
}

fn door_at(session: &mut Session, front: f32) {
    replace_with_hull(
        session,
        Some(FormId::from_raw(0x804)),
        Position::new(-71_680.0, 2048.0 + front + 5.0, 120.0),
        Extents::new(25.0, 5.0, 30.0),
    );
}

fn fuzzy_session(radius: Option<f32>) -> Session {
    let (mut world, cell_id) = world();

    if let Some(radius) = radius {
        add_float_setting(&mut world, 0x820, "fActivatePickSphereRadius", radius);
    }

    let cell = world.cell_by_id(cell_id).expect("cell");
    let base = world
        .add_form(FormId::from_raw(0x802), RecordKind::Other, 0)
        .expect("base form");
    let reference_form = world
        .add_form(FormId::from_raw(0x804), RecordKind::Reference, 0)
        .expect("reference form");
    world
        .place_reference(
            reference_form,
            base,
            cell,
            teleport_reference(
                FormId::from_raw(0x802),
                Position::new(2048.0, 2080.0, 0.0),
                Some(Teleport {
                    door: FormId::from_raw(0x803),
                    transform: Transform::default(),
                }),
            ),
        )
        .expect("reference");

    let mut session = Session::new(world, cell_id, 2).expect("session");
    replace_with_hull(
        &mut session,
        Some(FormId::from_raw(0x804)),
        Position::new(2068.0, 2128.0, 120.0),
        Extents::new(10.0, 10.0, 10.0),
    );

    session
}

#[test]
fn enters_an_interior_through_a_door() {
    let (world, start, inside) = door_world();
    let mut session = Session::new(world, start, 2).expect("session");

    door_collision(&mut session);
    assert!(session.activation_target().is_some());
    assert!(session.activate());

    let pose = session.pose().expect("pose");

    assert_eq!(pose.cell, inside);

    assert!((pose.transform.position.x - 10.0).abs() < 1e-3);
    assert!((pose.transform.position.y - 20.0).abs() < 1e-3);
    assert!(
        (pose.transform.position.z - (30.0 + pose.center_height)).abs() < 1e-3,
        "{pose:?}"
    );
    assert!((pose.transform.rotation.yaw + 0.5).abs() < 1e-6);
}

#[test]
fn the_crosshair_targets_a_door_ahead_in_reach() {
    let session = door_session();
    let target = session.activation_target().expect("door target");

    assert_eq!(form_of(&session, target), FormId::from_raw(0x804));
}

#[test]
fn a_wall_blocks_the_crosshair_target() {
    let mut session = empty_door_session();
    replace_with_hulls(
        &mut session,
        &[
            (
                None,
                Position::new(-71_680.0, 2070.0, 120.0),
                Extents::new(25.0, 5.0, 30.0),
            ),
            (
                Some(FormId::from_raw(0x804)),
                Position::new(-71_680.0, 2150.0, 120.0),
                Extents::new(25.0, 5.0, 30.0),
            ),
        ],
    );

    assert!(session.activation_target().is_none());
    assert!(!session.activate());
}

#[test]
fn a_door_out_of_reach_is_not_targeted() {
    let mut session = empty_door_session();
    replace_with_hull(
        &mut session,
        Some(FormId::from_raw(0x804)),
        Position::new(-71_680.0, 2248.0, 120.0),
        Extents::new(25.0, 5.0, 30.0),
    );

    assert!(session.activation_target().is_none());
}

#[test]
fn looking_away_clears_the_target() {
    let mut session = door_session();
    session.step(
        Input {
            look: Rotation::new(
                Radians::new(0.0),
                Radians::new(0.0),
                Radians::new(std::f32::consts::PI),
            ),
            ..Input::default()
        },
        Seconds::new(0.0),
    );

    assert!(session.activation_target().is_none());
}

#[test]
fn a_fuzzy_candidate_becomes_the_target_off_axis() {
    let session = fuzzy_session(None);
    let target = session.activation_target().expect("fuzzy target");

    assert_eq!(form_of(&session, target), FormId::from_raw(0x804));
}

#[test]
fn the_activation_pick_radius_comes_from_game_settings() {
    let session = fuzzy_session(Some(5.0));

    assert!(session.activation_target().is_none());
}

#[test]
fn the_activation_pick_length_comes_from_game_settings() {
    let mut defaults = empty_door_session();
    door_at(&mut defaults, 145.0);
    assert!(defaults.activation_target().is_some());

    let mut beyond_default = empty_door_session();
    door_at(&mut beyond_default, 155.0);
    assert!(beyond_default.activation_target().is_none());

    let mut limited =
        door_session_with_setting("iActivatePickLength", 100i32.to_le_bytes().to_vec());
    door_at(&mut limited, 130.0);
    assert!(limited.activation_target().is_none());

    let mut extended =
        door_session_with_setting("iActivatePickLength", 200i32.to_le_bytes().to_vec());
    door_at(&mut extended, 180.0);
    assert!(extended.activation_target().is_some());
}
