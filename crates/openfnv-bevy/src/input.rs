//! Keyboard to session-axis mapping.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use openfnv_game::Input;

/// Maps the current keyboard state to session axes.
#[must_use]
pub fn map_input(keys: &ButtonInput<KeyCode>) -> Input {
    Input {
        forward: axis(keys.pressed(KeyCode::KeyW), keys.pressed(KeyCode::KeyS)),
        right: axis(keys.pressed(KeyCode::KeyD), keys.pressed(KeyCode::KeyA)),
        jump: keys.just_pressed(KeyCode::Space),
    }
}

/// Returns one axis from a positive and a negative key.
fn axis(positive: bool, negative: bool) -> f32 {
    f32::from(u8::from(positive)) - f32::from(u8::from(negative))
}
