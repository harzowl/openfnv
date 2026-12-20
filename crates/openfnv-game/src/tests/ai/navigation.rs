//! Package route selection and approach radius tests.

use openfnv_core::{Extents, FormId, Position};
use openfnv_data::{Furniture, RecordKind, Rotation};

use super::{
    actor_position, run_frames, scenario_with_radius, walking_session, wall_detour_session,
};

/// Builds one actor and package target on a flat floor for marker radius tests.
fn single_target_session(
    base_raw: u32,
    target_yaw: f32,
    furniture: bool,
) -> (crate::Session, FormId) {
    let (mut world, cell) = crate::tests::world();
    let actor = FormId::from_raw(0x960);
    let target = FormId::from_raw(0x961);
    let target_position = Position::new(0.0, 200.0, 0.0);

    crate::tests::support::add_actor(&mut world, cell, actor, Position::ZERO, 0.0);

    if furniture {
        let base = FormId::from_raw(base_raw);
        let handle = world
            .add_form(base, RecordKind::Furniture, 0)
            .expect("furniture base");

        world
            .set_furniture(handle, Furniture::default())
            .expect("furniture data");
        crate::tests::support::place_reference(
            &mut world,
            cell,
            target,
            base,
            target_position,
            target_yaw,
        );
    } else {
        crate::tests::support::add_static_target(
            &mut world,
            cell,
            base_raw,
            target.raw(),
            target_position,
            target_yaw,
        );
    }

    let package = crate::tests::support::add_reference_package(&mut world, 0x962, target, 0);
    let mut session = crate::Session::new(world, cell, 0).expect("session");
    let physics = super::physics_world(
        Position::new(0.0, 100.0, -10.0),
        Extents::new(400.0, 400.0, 10.0),
        &[],
    );

    super::install_physics(&mut session, cell, physics, (actor, package));

    (session, actor)
}

/// Advances package travel and asserts the actor stops within one distance range.
fn assert_stops_in_range(
    session: &mut crate::Session,
    actor: FormId,
    label: &str,
    range: std::ops::RangeInclusive<f32>,
) {
    run_frames(session, 600);

    let distance = (200.0 - actor_position(session, actor).y).abs();

    assert!(!session.actor_is_moving(actor), "{label}");
    assert!(range.contains(&distance), "{label} stopped at {distance}");
}

#[test]
fn actors_navigate_around_obstacles_and_reach_the_target() {
    let (mut session, actor, target, _) = wall_detour_session(0x918, 0x919, 0x924);

    run_frames(&mut session, 900);

    let position = actor_position(&session, actor);
    let arrival = Position::new(0.0, 250.0, 0.0);

    assert!(
        (position.x - arrival.x).hypot(position.y - arrival.y) <= 20.0,
        "actor did not reach target around wall: {position:?}"
    );
    assert!(session.actor_path(actor).len() > 1);
    assert_eq!(target, FormId::from_raw(0x919));
}

#[test]
fn walking_actors_stop_at_the_package_approach_radius() {
    let scenario = scenario_with_radius(
        0x944,
        0x945,
        0x946,
        Position::new(0.0, 0.0, 0.0),
        Position::new(0.0, 200.0, 0.0),
        0.0,
        60,
    );
    let (mut session, actor, _, _) = walking_session(
        scenario,
        Position::new(0.0, 100.0, -10.0),
        Extents::new(400.0, 400.0, 10.0),
        &[],
    );

    assert_stops_in_range(&mut session, actor, "explicit radius", 50.0..=61.0);
}

#[test]
fn marker_and_furniture_packages_use_retail_approach_radii() {
    for (kind, base_raw, radius, min_distance) in [
        ("marker", 0x3b_u32, 20.0_f32, 17.0_f32),
        ("furniture", 0x951_u32, 10.0_f32, 7.0_f32),
    ] {
        let (mut session, actor) = single_target_session(base_raw, 0.0, kind == "furniture");

        assert_stops_in_range(&mut session, actor, kind, min_distance..=radius + 0.5);
    }
}

#[test]
fn furniture_packages_target_the_closest_enabled_model_marker() {
    use std::collections::BTreeMap;

    use openfnv_core::Radians;

    use crate::FurnitureMarker;

    let base = FormId::from_raw(0x951);
    let (mut session, actor) = single_target_session(0x951, 0.5, true);

    session.set_furniture_markers(BTreeMap::from([(
        base,
        vec![FurnitureMarker {
            position: Position::new(10.0, 20.0, 0.0),
            heading: 0.7,
            kind: 14,
        }],
    )]));

    let local = Rotation::yaw(Radians::new(0.5))
        .matrix()
        .apply_position(Position::new(10.0, 20.0, 0.0));
    let expected = Position::new(local.x, 200.0 + local.y, local.z);
    let target = session.actor_package_target(actor).expect("marker target");

    assert!((target.x - expected.x).abs() < 0.01, "{target:?}");
    assert!((target.y - expected.y).abs() < 0.01, "{target:?}");

    run_frames(&mut session, 600);

    let position = actor_position(&session, actor);

    assert!(!session.actor_is_moving(actor));
    assert!(
        (position.x - expected.x).hypot(position.y - expected.y) <= 10.5,
        "{position:?} vs {expected:?}"
    );

    run_frames(&mut session, 120);

    let yaw = session
        .actor_world_transform(actor)
        .expect("actor")
        .rotation
        .yaw;

    assert!(
        (yaw - 1.2).abs() < 0.05,
        "arrival heading {yaw}, expected 1.2"
    );
}
