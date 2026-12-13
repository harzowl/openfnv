//! Headless host tests.

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;

use crate::map_input;

#[test]
fn maps_forward_right_and_jump() {
    let mut keys = ButtonInput::<KeyCode>::default();

    keys.press(KeyCode::KeyW);
    keys.press(KeyCode::KeyD);
    keys.press(KeyCode::Space);

    let input = map_input(&keys);

    assert_eq!(input.forward, 1.0);
    assert_eq!(input.right, 1.0);
    assert!(input.jump);

    keys.release(KeyCode::KeyW);
    keys.release(KeyCode::KeyD);
    keys.press(KeyCode::KeyS);
    keys.press(KeyCode::KeyA);

    let input = map_input(&keys);

    assert_eq!(input.forward, -1.0);
    assert_eq!(input.right, -1.0);

    keys.release(KeyCode::KeyS);
    keys.release(KeyCode::KeyA);
    keys.release(KeyCode::Space);
    keys.clear();

    assert_eq!(map_input(&keys), openfnv_game::Input::default());
}
