//! Headless checks for the player movement and jump systems.

use std::time::Duration;

use bevy::app::FixedUpdate;
use bevy::prelude::*;
use bevy::time::Fixed;
use openfnv_engine::{GamePhysics, PhysicsPlugin};
use openfnv_game::{GamePlugin, MoveIntent, MovementConfig, Player, PlayerSpawn};

/// The fixed timestep used by the physics plugin, in seconds.
const FIXED_DT: f32 = 1.0 / 60.0;

/// Ticks used to settle the capsule onto the ground.
const SETTLE_TICKS: usize = 120;

/// Ticks spent measuring one horizontal speed.
const SPEED_TICKS: usize = 60;

/// Walk speed used by the config check, in game units per second.
const WALK_SPEED: f32 = 120.0;

/// Run speed used by the config check, in game units per second.
const RUN_SPEED: f32 = 360.0;

/// Absolute tolerance for the measured walk distance, in game units.
const WALK_TOLERANCE: f32 = 6.0;

/// Relative tolerance for the measured run distance.
const RUN_TOLERANCE: f32 = 0.05;

/// Ticks allowed for a jump to reach the ground again.
const JUMP_TICKS: usize = 180;

/// The smallest accepted jump peak above the resting height, in game units.
const MIN_JUMP_RISE: f32 = 20.0;

/// Landing tolerance against the resting height, in game units.
const LANDING_TOLERANCE: f32 = 4.0;

/// The flat ground's centre, in game units.
const GROUND_CENTER: Vec3 = Vec3::new(0.0, -250.0, 0.0);

/// The flat ground's half extents, in game units.
const GROUND_HALF_EXTENTS: Vec3 = Vec3::new(4000.0, 250.0, 4000.0);

/// Capsule centre at spawn, above the ground, in game units.
const SPAWN_CENTRE: Vec3 = Vec3::new(0.0, 200.0, 0.0);

#[test]
fn movement_config_drives_walk_and_run_speed() {
    let config = MovementConfig {
        walk_speed: WALK_SPEED,
        run_speed: RUN_SPEED,
        ..MovementConfig::default()
    };
    let mut app = app_with(config, SPAWN_CENTRE);

    let start = player(&mut app).position.x;
    set_intent(&mut app, Vec2::X, false);

    for _ in 0..SPEED_TICKS {
        tick(&mut app);
    }

    let walked = player(&mut app).position.x - start;
    assert!((walked - WALK_SPEED).abs() < WALK_TOLERANCE);
    assert_eq!(player(&mut app).speed, WALK_SPEED);

    let run_start = player(&mut app).position.x;
    set_intent(&mut app, Vec2::X, true);

    for _ in 0..SPEED_TICKS {
        tick(&mut app);
    }

    let ran = player(&mut app).position.x - run_start;
    assert!((ran - RUN_SPEED).abs() < RUN_SPEED * RUN_TOLERANCE);
    assert_eq!(player(&mut app).speed, RUN_SPEED);
}

#[test]
fn player_jumps_and_lands_on_flat_ground() {
    let mut app = app_with(MovementConfig::default(), SPAWN_CENTRE);
    let ground = player(&mut app).position.y;

    app.world_mut().resource_mut::<MoveIntent>().jump = true;
    tick(&mut app);

    let lifted = player(&mut app);
    assert!(!lifted.grounded);
    assert!(lifted.vertical_velocity > 0.0);
    assert!(lifted.position.y > ground);

    let mut peak = lifted.position.y;
    let mut landed = lifted;

    for _ in 0..JUMP_TICKS {
        tick(&mut app);
        landed = player(&mut app);
        peak = peak.max(landed.position.y);

        if landed.grounded {
            break;
        }
    }

    assert!(peak > ground + MIN_JUMP_RISE);
    assert!(landed.grounded);
    assert!((landed.position.y - ground).abs() < LANDING_TOLERANCE);
}

#[test]
fn debug_flight_ignores_gravity_and_moves_up() {
    let mut app = app_with(MovementConfig::default(), SPAWN_CENTRE);
    let ground = player(&mut app).position.y;

    {
        let world = app.world_mut();
        let mut query = world.query::<&mut Player>();
        query
            .single_mut(world)
            .expect("one player is spawned")
            .flying = true;
    }

    {
        let mut intent = app.world_mut().resource_mut::<MoveIntent>();
        intent.forward = 1.0;
        intent.up = 1.0;
    }

    for _ in 0..SPEED_TICKS {
        tick(&mut app);
    }

    let flown = player(&mut app);
    assert!(flown.flying);
    assert!(!flown.grounded);
    assert_eq!(flown.vertical_velocity, 0.0);
    assert!(flown.position.y > ground);
    assert!(flown.position.y - ground > WALK_SPEED);
}

/// Builds a headless app with flat ground and a settled player.
fn app_with(config: MovementConfig, spawn: Vec3) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(PhysicsPlugin)
        .add_plugins(GamePlugin);
    app.insert_resource(config);
    app.insert_resource(PlayerSpawn { position: spawn });

    {
        let mut physics = app.world_mut().resource_mut::<GamePhysics>();
        physics.add_static_cuboid(GROUND_CENTER, GROUND_HALF_EXTENTS);
    }

    app.update();

    for _ in 0..SETTLE_TICKS {
        tick(&mut app);
    }

    app
}

/// Runs one fixed tick with the configured timestep.
fn tick(app: &mut App) {
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_secs_f32(FIXED_DT));
    app.world_mut().run_schedule(FixedUpdate);
}

/// Writes the horizontal movement intent.
fn set_intent(app: &mut App, direction: Vec2, run: bool) {
    let mut intent = app.world_mut().resource_mut::<MoveIntent>();
    intent.direction = direction;
    intent.run = run;
}

/// Returns a copy of the player component.
fn player(app: &mut App) -> Player {
    let world = app.world_mut();
    let mut query = world.query::<&Player>();

    *query.single(world).expect("one player is spawned")
}
