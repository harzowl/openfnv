//! Packaged actor collision, navigation, facing and locomotion tests.

use openfnv_core::{Acceleration, Extents, FormId, Position, Seconds};
use openfnv_physics::PhysicsWorld;
use openfnv_world::World;

use super::support::{add_actor, add_furniture_target, add_reference_package, add_static_target};
use super::world;
use crate::Session;

mod collision;
mod facing;
mod navigation;

/// One synthetic actor/package scenario before physics is installed.
pub(super) struct Scenario {
    /// World containing the actor, target and package.
    pub(super) world: World,

    /// Cell containing the placed references.
    pub(super) cell: FormId,

    /// Moving actor reference.
    pub(super) actor: FormId,

    /// Package destination reference.
    pub(super) target: FormId,

    /// Package assigned to the actor.
    pub(super) package: FormId,
}

/// Builds one synthetic actor, destination and package.
pub(super) fn scenario(
    actor_raw: u32,
    target_raw: u32,
    package_raw: u32,
    actor_position: Position,
    target_position: Position,
    target_yaw: f32,
) -> Scenario {
    scenario_with_radius(
        actor_raw,
        target_raw,
        package_raw,
        actor_position,
        target_position,
        target_yaw,
        0,
    )
}

/// Builds one actor heading straight to a target along the positive Y axis.
pub(super) fn route_scenario(
    actor_raw: u32,
    target_raw: u32,
    package_raw: u32,
    target_y: f32,
) -> Scenario {
    scenario(
        actor_raw,
        target_raw,
        package_raw,
        Position::new(0.0, 0.0, 0.0),
        Position::new(0.0, target_y, 0.0),
        0.0,
    )
}

/// Builds one synthetic actor, destination and package with a radius.
pub(super) fn scenario_with_radius(
    actor_raw: u32,
    target_raw: u32,
    package_raw: u32,
    actor_position: Position,
    target_position: Position,
    target_yaw: f32,
    radius: i32,
) -> Scenario {
    let (mut world, cell) = world();
    let actor = FormId::from_raw(actor_raw);
    let target = FormId::from_raw(target_raw);

    add_actor(&mut world, cell, actor, actor_position, 0.0);
    add_static_target(
        &mut world,
        cell,
        target_raw + 0x1000,
        target_raw,
        target_position,
        target_yaw,
    );

    let package = add_reference_package(&mut world, package_raw, target, radius);

    Scenario {
        world,
        cell,
        actor,
        target,
        package,
    }
}

/// Adds one furniture destination scenario.
pub(super) fn furniture_scenario(
    actor_raw: u32,
    base_raw: u32,
    furniture_raw: u32,
    package_raw: u32,
    actor_pose: (Position, f32),
    destination: (Position, f32),
) -> Scenario {
    let (mut world, cell) = world();
    let actor = FormId::from_raw(actor_raw);

    add_actor(&mut world, cell, actor, actor_pose.0, actor_pose.1);

    let target = add_furniture_target(
        &mut world,
        cell,
        base_raw,
        furniture_raw,
        destination.0,
        destination.1,
    );
    let package = add_reference_package(&mut world, package_raw, target, 0);

    Scenario {
        world,
        cell,
        actor,
        target,
        package,
    }
}

/// Builds an empty static physics world without colliders.
pub(super) fn empty_physics() -> PhysicsWorld {
    PhysicsWorld::new(Acceleration::new(0.0, 0.0, -686.61))
}

/// Builds a static physics world with a floor and optional box obstacles.
pub(super) fn physics_world(
    floor_center: Position,
    floor_half: Extents,
    obstacles: &[(Position, Extents)],
) -> PhysicsWorld {
    let mut physics = empty_physics();

    add_hull(&mut physics, floor_center, floor_half);

    for &(center, half) in obstacles {
        add_hull(&mut physics, center, half);
    }

    physics
}

/// Adds one unowned box convex hull.
pub(super) fn add_hull(physics: &mut PhysicsWorld, center: Position, half: Extents) {
    let hull = openfnv_test_support::box_hull(center, half);

    assert!(physics.add_static_convex_hull(&hull).is_some());
}

/// Replaces session physics, moves the player aside and assigns the package.
pub(super) fn install_physics(
    session: &mut Session,
    cell: FormId,
    physics: PhysicsWorld,
    package: (FormId, FormId),
) {
    assert!(session.replace_physics(physics, cell));
    session.teleport_player_to(Position::new(5000.0, 5000.0, 0.0));
    session.handle_ai_action(&openfnv_obscript::ScriptAction::AddScriptPackage {
        actor: package.0,
        package: package.1,
    });
}

/// Builds a session with a floor and obstacles and starts actor travel.
pub(super) fn walking_session(
    scenario: Scenario,
    floor_center: Position,
    floor_half: Extents,
    obstacles: &[(Position, Extents)],
) -> (Session, FormId, FormId, FormId) {
    let Scenario {
        world,
        cell,
        actor,
        target,
        package,
    } = scenario;
    let mut session = Session::new(world, cell, 0).expect("session");
    let physics = physics_world(floor_center, floor_half, obstacles);

    install_physics(&mut session, cell, physics, (actor, package));

    (session, actor, target, package)
}

/// Builds a wall-detour route session around one obstacle.
pub(super) fn wall_detour_session(
    actor_raw: u32,
    target_raw: u32,
    package_raw: u32,
) -> (Session, FormId, FormId, FormId) {
    let scenario = route_scenario(actor_raw, target_raw, package_raw, 250.0);
    let walls = [(
        Position::new(20.0, 120.0, 80.0),
        Extents::new(80.0, 10.0, 80.0),
    )];

    walking_session(
        scenario,
        Position::new(0.0, 150.0, -10.0),
        Extents::new(600.0, 600.0, 10.0),
        &walls,
    )
}

/// Builds a route session with a standard floor and supplied obstacles.
pub(super) fn obstacle_route_session(
    actor_raw: u32,
    target_raw: u32,
    package_raw: u32,
    target_y: f32,
    obstacles: &[(Position, Extents)],
) -> (Session, FormId, FormId, FormId) {
    let scenario = route_scenario(actor_raw, target_raw, package_raw, target_y);

    walking_session(
        scenario,
        Position::new(0.0, 150.0, -10.0),
        Extents::new(600.0, 600.0, 10.0),
        obstacles,
    )
}

/// Advances package travel for a fixed number of 60 Hz frames.
pub(super) fn run_frames(session: &mut Session, frames: usize) {
    for _ in 0..frames {
        session.update_ai_packages(Seconds::new(1.0 / 60.0));
    }
}

/// Returns an actor's current world-space position.
pub(super) fn actor_position(session: &Session, actor: FormId) -> Position {
    session
        .actor_world_transform(actor)
        .expect("actor transform")
        .position
}
