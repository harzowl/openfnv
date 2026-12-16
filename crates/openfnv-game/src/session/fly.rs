//! Temporary free flight.
// TODO(#239): remove with the retail console.

use openfnv_data::Rotation;
use openfnv_physics::{Character, PhysicsWorld};

use crate::Input;

/// Fly speed in world units per second.
const FLY_SPEED: f32 = 2400.0;

/// Fly boost while sprinting.
const FLY_SPRINT_MULTIPLIER: f32 = 4.0;

/// Moves the capsule freely along the view direction, ignoring collision and gravity.
pub(crate) fn fly(
    physics: &mut PhysicsWorld,
    character: &mut Character,
    rotation: Rotation,
    input: Input,
    delta: f32,
) {
    let Some(position) = physics.character_position(character) else {
        return;
    };
    let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
    let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();
    let forward = [
        -yaw_sine * pitch_cosine,
        yaw_cosine * pitch_cosine,
        pitch_sine,
    ];
    let right = [yaw_cosine, yaw_sine, 0.0];
    let mut wish = [
        forward[0] * input.forward + right[0] * input.right,
        forward[1] * input.forward + right[1] * input.right,
        forward[2] * input.forward + input.vertical,
    ];
    let length = (wish[0] * wish[0] + wish[1] * wish[1] + wish[2] * wish[2]).sqrt();
    let speed = if input.sprint {
        FLY_SPEED * FLY_SPRINT_MULTIPLIER
    } else {
        FLY_SPEED
    };

    if length > f32::EPSILON {
        wish = wish.map(|value| value / length * speed * delta);
    } else {
        wish = [0.0; 3];
    }

    let target = [
        position[0] + wish[0],
        position[1] + wish[1],
        position[2] + wish[2],
    ];
    physics.teleport_character(character, target);
}
