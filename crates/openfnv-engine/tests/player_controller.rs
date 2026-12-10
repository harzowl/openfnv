//! Headless checks for the kinematic capsule and character controller.

#[path = "support/ramp.rs"]
mod ramp;

use bevy::prelude::*;
use openfnv_engine::{
    CharacterControllerSettings, CharacterHandles, CharacterMovement, GamePhysics, move_character,
};
use ramp::ramp_terrain;

/// The fixed timestep used by the physics plugin, in seconds.
const FIXED_DT: f32 = 1.0 / 60.0;

/// Capsule radius in game units.
const CAPSULE_RADIUS: f32 = 32.0;

/// Capsule cylindrical half height in game units.
const CAPSULE_HALF_HEIGHT: f32 = 64.0;

/// Capsule centre above a flat surface at rest, in game units.
const CAPSULE_CENTRE: f32 = CAPSULE_RADIUS + CAPSULE_HALF_HEIGHT;

/// The flat ground's top surface, in game units.
const GROUND_TOP: f32 = 0.0;

/// The flat ground's centre, in game units.
const GROUND_CENTER: Vec3 = Vec3::new(0.0, -100.0, 0.0);

/// The flat ground's half extents, in game units.
const GROUND_HALF_EXTENTS: Vec3 = Vec3::new(2000.0, 100.0, 2000.0);

/// Distance the capsule starts above its resting height, in game units.
const SPAWN_GAP: f32 = 2.0;

/// Ticks used to settle onto the ground before measuring.
const SETTLE_TICKS: usize = 30;

/// Downward translation used while settling, in game units per tick.
const SETTLE_TRANSLATION: Vec3 = Vec3::new(0.0, -1.0, 0.0);

/// Horizontal walk speed in the engine checks, in game units per second.
const WALK_SPEED: f32 = 100.0;

/// One tick of forward walking while pressed to the ground, in game units.
const WALK_STEP: Vec3 = Vec3::new(WALK_SPEED * FIXED_DT, -1.0, 0.0);

/// One tick of walking north up the ramp, in game units.
const RAMP_STEP: Vec3 = Vec3::new(0.0, -1.0, -WALK_SPEED * FIXED_DT);

/// Ticks spent walking in the flat-ground check.
const WALK_TICKS: usize = 60;

/// Vertical tolerance for a resting capsule, in game units.
const HEIGHT_TOLERANCE: f32 = 4.0;

/// Ticks spent resting on the flat ground without falling through.
const REST_TICKS: usize = 240;

/// The synthetic ramp's surface height at the start point, in game units.
const RAMP_START_HEIGHT: f32 = 32.0;

/// The ramp start's X position, in game units.
const RAMP_START_X: f32 = 2048.0;

/// The ramp start's Z position, in game units.
const RAMP_START_Z: f32 = -512.0;

/// Ticks spent walking north up the ramp.
const RAMP_TICKS: usize = 120;

/// The smallest rise the ramp check accepts, in game units.
const MIN_RAMP_RISE: f32 = 5.0;

/// Wall centre, in game units.
const WALL_CENTER: Vec3 = Vec3::new(200.0, 100.0, 0.0);

/// Wall half extents, in game units.
const WALL_HALF_EXTENTS: Vec3 = Vec3::new(20.0, 100.0, 200.0);

/// Ticks spent walking into the wall.
const WALL_TICKS: usize = 120;

/// A capsule centre beyond this X has passed through the wall.
const WALL_PASS_LIMIT: f32 = 160.0;

/// A capsule centre before this X has not reached the wall.
const WALL_APPROACH_LIMIT: f32 = 80.0;

/// Step centre, in game units. The top sits 12 units above the ground.
const STEP_CENTER: Vec3 = Vec3::new(200.0, 6.0, 0.0);

/// Step half extents, in game units.
const STEP_HALF_EXTENTS: Vec3 = Vec3::new(100.0, 6.0, 100.0);

/// Ticks spent walking onto the step.
const STEP_TICKS: usize = 120;

/// The smallest height gain the step check accepts, in game units.
const MIN_STEP_RISE: f32 = 5.0;

/// A capsule centre past this X has climbed the step.
const STEP_PASS_LIMIT: f32 = 120.0;

#[test]
fn character_rests_on_flat_ground_without_falling_through() {
    let (mut physics, handles) = flat_character();
    let resting = centre(&physics, handles);

    for _ in 0..REST_TICKS {
        advance(&mut physics, handles, SETTLE_TRANSLATION);
    }

    let final_centre = centre(&physics, handles);
    assert!((resting.y - CAPSULE_CENTRE).abs() < HEIGHT_TOLERANCE);
    assert!((final_centre.y - resting.y).abs() < HEIGHT_TOLERANCE);
    assert!(final_centre.y > GROUND_TOP + CAPSULE_CENTRE - HEIGHT_TOLERANCE);
}

#[test]
fn character_walks_on_flat_ground() {
    let (mut physics, handles) = flat_character();
    let start = centre(&physics, handles);
    let grounded = walk_forward(&mut physics, handles, WALK_TICKS);
    let end = centre(&physics, handles);
    let expected = WALK_SPEED * FIXED_DT * WALK_TICKS as f32;
    assert!(end.x - start.x > expected * 0.9);
    assert!((end.y - start.y).abs() < HEIGHT_TOLERANCE);
    assert!(grounded);
}

#[test]
fn character_walks_up_a_ramp() {
    let mut physics = GamePhysics::default();
    let terrain = ramp_terrain();
    physics
        .add_terrain(&terrain, Vec2::ZERO)
        .expect("the ramp exposes a heightfield");

    let handles = spawn(
        &mut physics,
        Vec3::new(
            RAMP_START_X,
            RAMP_START_HEIGHT + CAPSULE_CENTRE + SPAWN_GAP,
            RAMP_START_Z,
        ),
    );
    settle(&mut physics, handles);

    let start = centre(&physics, handles);

    for _ in 0..RAMP_TICKS {
        advance(&mut physics, handles, RAMP_STEP);
    }

    let end = centre(&physics, handles);
    assert!(end.y > start.y + MIN_RAMP_RISE);
}

#[test]
fn character_is_blocked_by_a_wall() {
    let wall = Obstacle {
        center: WALL_CENTER,
        half_extents: WALL_HALF_EXTENTS,
    };
    let (mut physics, handles) = character_with(Some(wall));
    walk_forward(&mut physics, handles, WALL_TICKS);

    let end = centre(&physics, handles);
    assert!(end.x > WALL_APPROACH_LIMIT);
    assert!(end.x < WALL_PASS_LIMIT);
}

#[test]
fn character_steps_onto_a_low_ledge() {
    let step = Obstacle {
        center: STEP_CENTER,
        half_extents: STEP_HALF_EXTENTS,
    };
    let (mut physics, handles) = character_with(Some(step));
    let start = centre(&physics, handles);
    walk_forward(&mut physics, handles, STEP_TICKS);

    let end = centre(&physics, handles);
    assert!(end.x > STEP_PASS_LIMIT);
    assert!(end.y > start.y + MIN_STEP_RISE);
}

/// A static box placed on the flat ground before the character settles.
struct Obstacle {
    /// Box centre in game units.
    center: Vec3,

    /// Box half extents in game units.
    half_extents: Vec3,
}

/// Builds a character resting on the flat ground.
fn flat_character() -> (GamePhysics, CharacterHandles) {
    character_with(None)
}

/// Builds a character resting on the flat ground with an optional obstacle.
fn character_with(obstacle: Option<Obstacle>) -> (GamePhysics, CharacterHandles) {
    let mut physics = GamePhysics::default();
    add_ground(&mut physics);

    if let Some(obstacle) = obstacle {
        physics.add_static_cuboid(obstacle.center, obstacle.half_extents);
    }

    let handles = spawn(&mut physics, flat_spawn());
    settle(&mut physics, handles);

    (physics, handles)
}

/// Adds the flat ground used by the controller checks.
fn add_ground(physics: &mut GamePhysics) {
    physics.add_static_cuboid(GROUND_CENTER, GROUND_HALF_EXTENTS);
}

/// Returns a capsule centre just above the flat ground.
fn flat_spawn() -> Vec3 {
    Vec3::new(0.0, CAPSULE_CENTRE + SPAWN_GAP, 0.0)
}

/// Spawns a character with the test capsule size.
fn spawn(physics: &mut GamePhysics, position: Vec3) -> CharacterHandles {
    physics.spawn_character(position, CAPSULE_RADIUS, CAPSULE_HALF_HEIGHT)
}

/// Runs one fixed controller tick and steps the world.
fn advance(
    physics: &mut GamePhysics,
    handles: CharacterHandles,
    translation: Vec3,
) -> CharacterMovement {
    let settings = CharacterControllerSettings::default();
    let movement = move_character(
        physics,
        handles.body,
        handles.collider,
        translation,
        &settings,
    )
    .expect("the character body and collider exist");
    physics.world.step();

    movement
}

/// Walks forward along +X while staying pressed to the ground.
fn walk_forward(physics: &mut GamePhysics, handles: CharacterHandles, ticks: usize) -> bool {
    let mut grounded = false;

    for _ in 0..ticks {
        grounded = advance(physics, handles, WALK_STEP).grounded;
    }

    grounded
}

/// Drops the capsule onto the ground before a test measures movement.
fn settle(physics: &mut GamePhysics, handles: CharacterHandles) {
    // The first step builds the broad phase for the fixture colliders. Without
    // it the first shape cast would run against an empty query pipeline.
    physics.world.step();

    for _ in 0..SETTLE_TICKS {
        advance(physics, handles, SETTLE_TRANSLATION);
    }
}

/// Returns the capsule centre after the last step.
fn centre(physics: &GamePhysics, handles: CharacterHandles) -> Vec3 {
    physics
        .character_translation(handles.body)
        .expect("the character body exists")
}
