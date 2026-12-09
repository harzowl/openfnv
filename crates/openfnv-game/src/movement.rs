//! Movement intent and the fixed-step player mover.

use bevy::prelude::*;
use openfnv_engine::{CharacterControllerSettings, GamePhysics, move_character};

use crate::player::Player;

/// Default walk speed in game units per second.
const DEFAULT_WALK_SPEED: f32 = 160.0;

/// Default run speed in game units per second.
const DEFAULT_RUN_SPEED: f32 = 400.0;

/// Default jump speed in game units per second.
const DEFAULT_JUMP_SPEED: f32 = 420.0;

/// Default downward acceleration in game units per second squared.
const DEFAULT_GRAVITY: f32 = 1600.0;

/// Default capsule radius in game units.
const DEFAULT_CAPSULE_RADIUS: f32 = 32.0;

/// Default capsule cylindrical half height in game units.
const DEFAULT_CAPSULE_HALF_HEIGHT: f32 = 64.0;

/// Default eye height above the capsule's feet in game units.
const DEFAULT_EYE_HEIGHT: f32 = 160.0;

/// One resource holds every provisional movement value.
///
/// Units are game units and seconds except [`Self::slope_limit_degrees`].
/// `GMST` parsing will replace these defaults later.
#[derive(Debug, Clone, Copy, PartialEq, Resource)]
pub struct MovementConfig {
    /// Horizontal speed at a walk, in game units per second.
    pub walk_speed: f32,
    /// Horizontal speed while running, in game units per second.
    pub run_speed: f32,
    /// Upward speed applied when jumping, in game units per second.
    pub jump_speed: f32,
    /// Downward acceleration, in game units per second squared.
    pub gravity: f32,
    /// Capsule radius in game units.
    pub capsule_radius: f32,
    /// Capsule cylindrical half height, excluding the end caps.
    pub capsule_half_height: f32,
    /// Eye height above the capsule's feet, in game units.
    pub eye_height: f32,
    /// Maximum obstacle height the capsule steps over, in game units.
    pub step_height: f32,
    /// Distance over which the capsule snaps to the ground, in game units.
    pub snap_distance: f32,
    /// Maximum climbable slope, in degrees.
    pub slope_limit_degrees: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        let controller = CharacterControllerSettings::default();

        Self {
            walk_speed: DEFAULT_WALK_SPEED,
            run_speed: DEFAULT_RUN_SPEED,
            jump_speed: DEFAULT_JUMP_SPEED,
            gravity: DEFAULT_GRAVITY,
            capsule_radius: DEFAULT_CAPSULE_RADIUS,
            capsule_half_height: DEFAULT_CAPSULE_HALF_HEIGHT,
            eye_height: DEFAULT_EYE_HEIGHT,
            step_height: controller.step_height,
            snap_distance: controller.snap_distance,
            slope_limit_degrees: controller.slope_limit.to_degrees(),
        }
    }
}

impl MovementConfig {
    /// Returns the eye position above the capsule centre, in game units.
    ///
    /// The capsule centre sits one radius plus one half height above the feet,
    /// so the eye offset subtracts that much from the eye height.
    #[must_use]
    pub fn eye_offset(self) -> f32 {
        self.eye_height - self.capsule_radius - self.capsule_half_height
    }

    /// Builds the engine-side controller settings.
    #[must_use]
    pub fn controller_settings(self) -> CharacterControllerSettings {
        CharacterControllerSettings {
            step_height: self.step_height,
            snap_distance: self.snap_distance,
            slope_limit: self.slope_limit_degrees.to_radians(),
        }
    }
}

/// The player's requested movement for the next fixed tick.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct MoveIntent {
    /// Horizontal direction in world XZ; the mover normalises it.
    pub direction: Vec2,
    /// Whether a jump was requested on the next fixed tick.
    pub jump: bool,
    /// Whether the player held the run key.
    pub run: bool,
}

/// Advances every player one fixed step.
///
/// A fixed step keeps the jump arc and collision response independent of the
/// frame rate. The intent is consumed at the end of the tick so a held key
/// cannot jump again while airborne.
pub(crate) fn move_player(
    fixed: Res<Time<Fixed>>,
    config: Res<MovementConfig>,
    mut intent: ResMut<MoveIntent>,
    mut physics: ResMut<GamePhysics>,
    mut players: Query<&mut Player>,
) {
    let dt = fixed.delta_secs();
    let settings = config.controller_settings();

    for mut player in &mut players {
        apply_intent(&mut player, &intent, &config, dt, &settings, &mut physics);
    }

    intent.jump = false;
}

/// Applies one player's intent through the character controller.
fn apply_intent(
    player: &mut Player,
    intent: &MoveIntent,
    config: &MovementConfig,
    dt: f32,
    settings: &CharacterControllerSettings,
    physics: &mut GamePhysics,
) {
    player.speed = if intent.run {
        config.run_speed
    } else {
        config.walk_speed
    };

    // A grounded capsule must not push into the floor: a large downward
    // component every tick makes the controller spend iterations resolving the
    // ground contact instead of moving horizontally. Gravity is applied only
    // while airborne; the controller's snap keeps the capsule attached on the
    // last grounded tick.
    if player.grounded {
        player.vertical_velocity = 0.0;
    }

    if intent.jump && player.grounded {
        player.vertical_velocity = config.jump_speed;
        player.grounded = false;
    }

    if !player.grounded {
        player.vertical_velocity -= config.gravity * dt;
    }

    let horizontal = Vec3::new(intent.direction.x, 0.0, intent.direction.y).normalize_or_zero()
        * player.speed
        * dt;
    let desired = horizontal + Vec3::Y * (player.vertical_velocity * dt);
    let Some(movement) = move_character(physics, player.body, player.collider, desired, settings)
    else {
        return;
    };

    player.position += movement.translation;
    player.grounded = movement.grounded;

    if player.grounded && player.vertical_velocity < 0.0 {
        player.vertical_velocity = 0.0;
    }
}
