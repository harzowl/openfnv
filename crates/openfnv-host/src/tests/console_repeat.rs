//! Console text-input OS key-repeat tests.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};

use super::*;
use crate::console::ConsoleState;

/// Writes one keyboard event and advances one frame.
fn send_key(app: &mut App, key: KeyCode, text: Option<&str>, repeat: bool, state: ButtonState) {
    let window = app.world_mut().spawn(()).id();
    let event = KeyboardInput {
        key_code: key,
        logical_key: text.map_or(
            Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            |value| Key::Character(value.to_string().into()),
        ),
        state,
        text: text.map(|value| value.to_string().into()),
        repeat,
        window,
    };

    app.world_mut().write_message(event);
    advance(app, 1.0 / 60.0);
}

/// Returns the console's current input line.
fn input(app: &App) -> String {
    app.world().resource::<ConsoleState>().input().to_string()
}

#[test]
fn system_repeat_events_insert_character_text() {
    let mut app = super::console::open_console();

    send_key(
        &mut app,
        KeyCode::KeyD,
        Some("d"),
        false,
        ButtonState::Pressed,
    );
    assert_eq!(input(&app), "d");

    send_key(
        &mut app,
        KeyCode::KeyD,
        Some("d"),
        true,
        ButtonState::Pressed,
    );
    send_key(
        &mut app,
        KeyCode::KeyD,
        Some("d"),
        true,
        ButtonState::Pressed,
    );
    assert_eq!(input(&app), "ddd");

    send_key(
        &mut app,
        KeyCode::KeyD,
        Some("D"),
        true,
        ButtonState::Pressed,
    );
    assert_eq!(input(&app), "dddD");

    send_key(&mut app, KeyCode::KeyD, None, false, ButtonState::Released);
    assert_eq!(input(&app), "dddD");
}

#[test]
fn repeated_editing_and_navigation_keys_apply_actions() {
    let mut app = super::console::open_console();
    super::console::send_text(&mut app, "abcdef");

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Backspace);
    advance(&mut app, 1.0 / 60.0);
    assert_eq!(input(&app), "abcde");

    send_key(
        &mut app,
        KeyCode::Backspace,
        None,
        true,
        ButtonState::Pressed,
    );
    assert_eq!(input(&app), "abcd");

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Backspace);
    press_key(&mut app, KeyCode::Home);
    assert_eq!(app.world().resource::<ConsoleState>().input_cursor(), 0);

    send_key(
        &mut app,
        KeyCode::ArrowRight,
        None,
        true,
        ButtonState::Pressed,
    );
    send_key(
        &mut app,
        KeyCode::ArrowRight,
        None,
        true,
        ButtonState::Pressed,
    );
    assert_eq!(app.world().resource::<ConsoleState>().input_cursor(), 2);
}

#[test]
fn non_repeatable_keys_ignore_repeat_events() {
    let mut app = super::console::open_console();
    super::console::send_text(&mut app, "seta");
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(input(&app), "SetAngle");

    send_key(&mut app, KeyCode::Tab, None, true, ButtonState::Pressed);
    assert_eq!(input(&app), "SetAngle");

    super::console::send_text(&mut app, "x");

    let lines = app.world().resource::<ConsoleState>().lines().len();

    send_key(
        &mut app,
        KeyCode::Enter,
        Some("\r"),
        true,
        ButtonState::Pressed,
    );
    assert_eq!(input(&app), "SetAnglex");
    assert_eq!(app.world().resource::<ConsoleState>().lines().len(), lines);
}
