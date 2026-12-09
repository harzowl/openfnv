//! Look input and the first-person camera seam.

use bevy::prelude::*;
use openfnv_engine::FirstPersonCamera;

use crate::movement::MovementConfig;
use crate::player::Player;

/// Ordering labels for player update systems.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerSet {
    /// Applies accumulated look deltas.
    Look,

    /// Writes the eye transform that the camera inherits.
    Camera,
}

/// Yaw and pitch deltas for the next update, in radians.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct LookIntent {
    /// Delta added to yaw, in radians.
    pub yaw_delta: f32,

    /// Delta added to pitch, in radians.
    pub pitch_delta: f32,
}

/// Distance kept from straight up and straight down, in radians.
const PITCH_MARGIN: f32 = 0.01;

/// The largest absolute pitch the player can reach, in radians.
const PITCH_LIMIT: f32 = std::f32::consts::FRAC_PI_2 - PITCH_MARGIN;

/// A full turn in radians, used to keep yaw bounded.
const FULL_TURN: f32 = std::f32::consts::TAU;

/// Applies this update's look deltas and clears them.
pub(crate) fn apply_look(mut look: ResMut<LookIntent>, mut players: Query<&mut Player>) {
    for mut player in &mut players {
        player.yaw = (player.yaw + look.yaw_delta).rem_euclid(FULL_TURN);
        player.pitch = (player.pitch + look.pitch_delta).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    look.yaw_delta = 0.0;
    look.pitch_delta = 0.0;
}

/// Writes the player entity transform from the fixed-step state.
///
/// The render shell owns the camera projection, fog, and tonemapping. The
/// player only owns the eye transform, so this system moves the player entity
/// and the camera stays a child with an identity local transform.
pub(crate) fn sync_camera(
    config: Res<MovementConfig>,
    mut players: Query<(&Player, &mut Transform)>,
) {
    let eye_offset = config.eye_offset();

    for (player, mut transform) in &mut players {
        transform.translation = player.position + Vec3::Y * eye_offset;
        transform.rotation =
            Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);
    }
}

/// Reparents the render shell camera under the player.
///
/// The render shell creates the camera with its projection and fog before the
/// player exists. Adopting that entity keeps one camera configured in one
/// place, and stops the fixed placeholder view from rendering at the same time.
pub(crate) fn adopt_camera(
    mut commands: Commands,
    players: Query<Entity, With<Player>>,
    cameras: Query<Entity, With<FirstPersonCamera>>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let Ok(camera) = cameras.single() else {
        return;
    };

    commands.entity(player).add_child(camera);
    commands.entity(camera).insert(Transform::IDENTITY);
}
