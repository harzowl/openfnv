//! The player entity and its spawn.

use bevy::prelude::*;
use openfnv_engine::{CharacterBody, CharacterCollider, GamePhysics, PhysicsSet};

use crate::camera::{LookIntent, PlayerSet, adopt_camera, apply_look, sync_camera};
use crate::movement::{MoveIntent, MovementConfig, move_player};

/// Placeholder capsule centre above the ground until the cell loader places it.
const PLACEHOLDER_SPAWN: Vec3 = Vec3::new(0.0, 256.0, 0.0);

/// Where the player capsule starts, as a capsule centre in game units.
///
/// The cell loader replaces this resource with the spawn point from the cell.
#[derive(Debug, Clone, Copy, Resource)]
pub struct PlayerSpawn {
    /// Capsule centre in game units.
    pub position: Vec3,
}

impl Default for PlayerSpawn {
    fn default() -> Self {
        Self {
            position: PLACEHOLDER_SPAWN,
        }
    }
}

/// TEMPORARY: player level until progression lands in #400.
#[derive(Debug, Clone, Copy, Resource)]
pub struct PlayerLevel {
    /// Current player level.
    pub level: u32,
}

impl Default for PlayerLevel {
    fn default() -> Self {
        Self { level: 1 }
    }
}

/// The local player's kinematic state.
#[derive(Debug, Clone, Copy, Component)]
pub struct Player {
    /// Kinematic body handle.
    pub body: CharacterBody,

    /// Capsule collider handle.
    pub collider: CharacterCollider,

    /// Vertical velocity in game units per second.
    pub vertical_velocity: f32,

    /// Whether the capsule touched the ground on the last fixed tick.
    pub grounded: bool,

    /// Yaw around world Y, in radians.
    pub yaw: f32,

    /// Pitch around the local X axis, in radians.
    pub pitch: f32,

    /// Current horizontal speed in game units per second.
    pub speed: f32,

    /// Capsule centre in game units.
    pub position: Vec3,

    /// TEMPORARY debug power: fly freely without collision or gravity.
    ///
    /// Toggled by the app's debug input. Remove or replace it with a
    /// developer console command; see issue #118.
    pub flying: bool,
}

/// Registers the player spawn, movement, look, and camera systems.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementConfig>()
            .init_resource::<PlayerLevel>()
            .init_resource::<MoveIntent>()
            .init_resource::<LookIntent>()
            .init_resource::<PlayerSpawn>()
            .configure_sets(Update, (PlayerSet::Look, PlayerSet::Camera).chain())
            .add_systems(Startup, spawn_player)
            .add_systems(PostStartup, adopt_camera)
            .add_systems(Update, apply_look.in_set(PlayerSet::Look))
            .add_systems(Update, sync_camera.in_set(PlayerSet::Camera))
            .add_systems(FixedUpdate, move_player.in_set(PhysicsSet::Movement));
    }
}

/// Spawns the placeholder capsule and its eye transform.
fn spawn_player(
    mut commands: Commands,
    mut physics: ResMut<GamePhysics>,
    config: Res<MovementConfig>,
    spawn: Res<PlayerSpawn>,
) {
    let handles = physics.spawn_character(
        spawn.position,
        config.capsule_radius,
        config.capsule_half_height,
    );
    let eye = spawn.position + Vec3::Y * config.eye_offset();

    commands.spawn((
        Player {
            body: handles.body,
            collider: handles.collider,
            vertical_velocity: 0.0,
            grounded: false,
            yaw: 0.0,
            pitch: 0.0,
            speed: config.walk_speed,
            position: spawn.position,
            flying: false,
        },
        Transform::from_translation(eye),
    ));
}
