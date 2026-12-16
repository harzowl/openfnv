//! Temporary free flight.
// TODO(#239): remove with the retail console.

use openfnv_core::{Direction, Offset};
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
    let forward = Direction::new(
        -yaw_sine * pitch_cosine,
        yaw_cosine * pitch_cosine,
        pitch_sine,
    );
    let right = Direction::new(yaw_cosine, yaw_sine, 0.0);
    let mut wish = Offset::new(
        forward.x * input.forward + right.x * input.right,
        forward.y * input.forward + right.y * input.right,
        forward.z * input.forward + input.vertical,
    );
    let length = (wish.x * wish.x + wish.y * wish.y + wish.z * wish.z).sqrt();
    let speed = if input.sprint {
        FLY_SPEED * FLY_SPRINT_MULTIPLIER
    } else {
        FLY_SPEED
    };

    if length > f32::EPSILON {
        wish = wish.scaled(speed * delta / length);
    } else {
        wish = Offset::ZERO;
    }

    physics.teleport_character(character, position.offset_by(wish));
}
