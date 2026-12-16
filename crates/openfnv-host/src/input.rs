//! Keyboard and mouse to session input.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::math::Vec2;
use openfnv_core::Radians;
use openfnv_data::Rotation;
use openfnv_game::{Input, MOUSE_SENSITIVITY};

/// Maps the current keyboard state to session axes.
///
/// Space serves as both the jump request and the fly-mode up axis.
#[must_use]
pub fn map_input(keys: &ButtonInput<KeyCode>) -> Input {
    Input {
        forward: axis(keys.pressed(KeyCode::KeyW), keys.pressed(KeyCode::KeyS)),
        right: axis(keys.pressed(KeyCode::KeyD), keys.pressed(KeyCode::KeyA)),
        jump: keys.just_pressed(KeyCode::Space),
        activate: keys.just_pressed(KeyCode::KeyE),
        vertical: axis(
            keys.pressed(KeyCode::Space),
            keys.pressed(KeyCode::ControlLeft),
        ),
        sprint: keys.pressed(KeyCode::ShiftLeft),
        ..Input::default()
    }
}

/// Converts accumulated mouse motion into a look delta in radians.
///
/// The host reports X to the right and Y down. The original adds the axis
/// times `fMouseSensitivity` to yaw and pitch, so both axes are negated here
/// to turn right and look up.
#[must_use]
pub fn look_rotation(delta: Vec2) -> Rotation {
    Rotation::new(
        Radians::new(-delta.y * MOUSE_SENSITIVITY),
        Radians::new(0.0),
        Radians::new(-delta.x * MOUSE_SENSITIVITY),
    )
}

/// Returns one axis from a positive and a negative key.
fn axis(positive: bool, negative: bool) -> f32 {
    f32::from(u8::from(positive)) - f32::from(u8::from(negative))
}
