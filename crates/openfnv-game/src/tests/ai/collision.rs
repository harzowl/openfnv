//! Walking actor collision tests.

use openfnv_core::{Extents, FormId, Position};

use super::{
    Scenario, actor_position, install_physics, obstacle_route_session, physics_world, run_frames,
    scenario, walking_session,
};
use crate::Session;
use crate::tests::support::{add_actor, add_reference_package, add_static_target};

#[test]
fn walking_actors_collide_with_walls_and_do_not_phase_through() {
    let walls = [(
        Position::new(0.0, 120.0, 80.0),
        Extents::new(600.0, 10.0, 80.0),
    )];
    let (mut session, actor, _, _) = obstacle_route_session(0x910, 0x911, 0x920, 300.0, &walls);

    run_frames(&mut session, 600);

    let position = actor_position(&session, actor);
    assert!(position.y < 110.0, "actor crossed the wall: {position:?}");
}

#[test]
fn walking_actors_collide_with_each_other() {
    let mut scenario = scenario(
        0x912,
        0x914,
        0x921,
        Position::new(-100.0, 0.0, 0.0),
        Position::new(100.0, 0.0, 0.0),
        0.0,
    );
    let second = FormId::from_raw(0x913);
    let second_target = FormId::from_raw(0x915);
    let second_package = FormId::from_raw(0x922);

    add_actor(
        &mut scenario.world,
        scenario.cell,
        second,
        Position::new(100.0, 0.0, 0.0),
        0.0,
    );
    add_static_target(
        &mut scenario.world,
        scenario.cell,
        0x1915,
        0x915,
        Position::new(-100.0, 0.0, 0.0),
        0.0,
    );
    add_reference_package(&mut scenario.world, 0x922, second_target, 0);

    let first = scenario.actor;
    let package = scenario.package;
    let cell = scenario.cell;
    let mut session = Session::new(scenario.world, cell, 0).expect("session");
    let physics = physics_world(
        Position::new(0.0, 0.0, -10.0),
        Extents::new(600.0, 600.0, 10.0),
        &[],
    );

    install_physics(&mut session, cell, physics, (first, package));
    session.handle_ai_action(&openfnv_obscript::ScriptAction::AddScriptPackage {
        actor: second,
        package: second_package,
    });
    run_frames(&mut session, 240);

    let first_position = actor_position(&session, first);
    let second_position = actor_position(&session, second);
    let separation =
        (first_position.x - second_position.x).hypot(first_position.y - second_position.y);

    assert!(separation > 30.0, "actors overlapped: {separation}");
}

#[test]
fn walking_actors_are_blocked_by_stationary_actors() {
    let mut scenario = scenario(
        0x912,
        0x914,
        0x921,
        Position::new(0.0, 0.0, 0.0),
        Position::new(0.0, 220.0, 0.0),
        0.0,
    );
    let blocker = FormId::from_raw(0x913);

    add_actor(
        &mut scenario.world,
        scenario.cell,
        blocker,
        Position::new(0.0, 100.0, 0.0),
        0.0,
    );

    // Narrow corridor: the blocked actor cannot route around the stationary one.
    let walls = [
        (
            Position::new(-70.0, 0.0, 80.0),
            Extents::new(40.0, 1000.0, 80.0),
        ),
        (
            Position::new(70.0, 0.0, 80.0),
            Extents::new(40.0, 1000.0, 80.0),
        ),
    ];
    let (mut session, actor, _, _) = walking_session(
        scenario,
        Position::new(0.0, 110.0, -10.0),
        Extents::new(400.0, 400.0, 10.0),
        &walls,
    );

    run_frames(&mut session, 300);

    let position = actor_position(&session, actor);
    assert!(
        position.y < 85.0,
        "walker passed through a stationary actor: {position:?}"
    );
}

#[test]
fn walking_actors_pass_through_a_doorway() {
    let walls = [
        (
            Position::new(-140.0, 120.0, 80.0),
            Extents::new(100.0, 10.0, 80.0),
        ),
        (
            Position::new(140.0, 120.0, 80.0),
            Extents::new(100.0, 10.0, 80.0),
        ),
    ];
    let (mut session, actor, _, _) = obstacle_route_session(0x915, 0x916, 0x922, 250.0, &walls);

    run_frames(&mut session, 600);

    let position = actor_position(&session, actor);
    assert!(
        position.y > 220.0,
        "actor did not pass through the doorway: {position:?}"
    );
    assert!(
        position.x.abs() < 20.0,
        "actor deflected from doorway: {position:?}"
    );
}

#[test]
fn walking_actors_climb_a_low_step() {
    let scenario = scenario(
        0x916,
        0x917,
        0x923,
        Position::new(0.0, 0.0, 0.0),
        Position::new(0.0, 120.0, 16.0),
        0.0,
    );
    let steps = [(
        Position::new(0.0, 100.0, 8.0),
        Extents::new(300.0, 60.0, 8.0),
    )];
    let (mut session, actor, _, _) = walking_session(
        scenario,
        Position::new(0.0, 100.0, -10.0),
        Extents::new(300.0, 300.0, 10.0),
        &steps,
    );

    run_frames(&mut session, 240);

    let position = actor_position(&session, actor);
    assert!(position.y > 60.0, "actor did not cross step: {position:?}");
    assert!(position.z > 12.0, "actor did not step up: {position:?}");
}

#[test]
fn walking_actors_climb_a_walkable_slope() {
    let angle = 15.0f32.to_radians();
    let start_y = -200.0;
    let surface = |y: f32| y * angle.tan() + 10.0 / angle.cos();
    let scenario = scenario(
        0x917,
        0x918,
        0x923,
        Position::new(0.0, start_y, surface(start_y) + 1.0),
        Position::new(0.0, 80.0, 0.0),
        0.0,
    );
    let Scenario {
        world,
        cell,
        actor,
        package,
        ..
    } = scenario;
    let mut session = Session::new(world, cell, 0).expect("session");
    let mut physics = super::empty_physics();
    let hull = openfnv_test_support::tilted_box_hull(
        Position::ZERO,
        Extents::new(200.0, 800.0, 10.0),
        angle,
    );

    assert!(physics.add_static_convex_hull(&hull).is_some());
    install_physics(&mut session, cell, physics, (actor, package));
    run_frames(&mut session, 300);

    let position = actor_position(&session, actor);
    assert!(
        position.y > 20.0,
        "actor did not advance up the slope: {position:?}"
    );
    assert!(
        position.z > surface(start_y) + 30.0,
        "actor did not climb the slope: {position:?}"
    );
}
