//! Console commands and overlay tests.

use super::*;
use crate::console::ConsoleState;
use crate::console::commands::execute_line;

#[test]
fn console_commands_replace_the_debug_controls() {
    let (mut app, _directory, data) = save_app();
    let saves = data.saves_directory();
    let data_clone = data.clone();
    let mut host = app.world_mut().resource_mut::<SessionHost>();

    assert!(execute_line("set gamehour to 18.5", &mut host, None).is_empty());

    let session = host.session.as_ref().expect("session");
    assert!((session.game_hour().hours() - 18.5).abs() < 1e-4);

    assert!(execute_line("setav speedmult 200", &mut host, None).is_empty());
    assert!((host.session.as_ref().expect("session").move_speed() - 616.0).abs() < 0.01);

    assert!(execute_line("tcl", &mut host, None).is_empty());
    assert!(host.session.as_ref().expect("session").is_flying());
    assert!(execute_line("tcl", &mut host, None).is_empty());
    assert!(!host.session.as_ref().expect("session").is_flying());

    let position = execute_line("player.getpos x", &mut host, None);
    assert_eq!(position.len(), 1);
    assert!(position[0].starts_with("x = "), "{position:?}");

    let angle = execute_line("player.getangle z", &mut host, None);
    assert!(angle[0].starts_with("z = "), "{angle:?}");

    let unknown = execute_line("nonesuch", &mut host, None);
    assert_eq!(unknown, ["Script command \"nonesuch\" not found."]);

    assert!(execute_line("save quicktest", &mut host, Some(&data_clone)).is_empty());
    assert!(saves.join("quicktest.ofsave").is_file());

    assert!(execute_line("set gamehour to 3", &mut host, None).is_empty());
    assert!(execute_line("load quicktest", &mut host, Some(&data_clone)).is_empty());
    assert!((host.session.as_ref().expect("session").game_hour().hours() - 18.5).abs() < 1e-4);
}

#[test]
fn typing_in_the_console_opens_with_tilde_and_runs_commands() {
    let (mut app, window, start) = windowed_app();

    press_key(&mut app, KeyCode::Backquote);
    assert!(app.world().resource::<ConsoleState>().is_open());
    assert_eq!(cursor_state(&app, window), (true, CursorGrabMode::None));

    send_text(&mut app, "help");
    assert_eq!(app.world().resource::<ConsoleState>().input(), "help");
    press_key(&mut app, KeyCode::Enter);

    let console = app.world().resource::<ConsoleState>();
    assert!(console.lines().iter().any(|line| line == "help"));
    assert!(
        console
            .lines()
            .iter()
            .any(|line| line == "set gamehour to <hour>")
    );

    advance(&mut app, 1.0);
    assert_eq!(pose(&app), start);

    press_key(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<ConsoleState>().is_open());
    assert_eq!(cursor_state(&app, window), (false, CursorGrabMode::Locked));

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    advance(&mut app, 1.0 / 60.0);
    assert!(pose(&app) != start);
}

fn send_text(app: &mut App, text: &str) {
    let window = app.world_mut().spawn(()).id();

    for character in text.chars() {
        let event = bevy::input::keyboard::KeyboardInput {
            key_code: KeyCode::KeyA,
            logical_key: bevy::input::keyboard::Key::Character(character.to_string().into()),
            state: bevy::input::ButtonState::Pressed,
            text: Some(character.to_string().into()),
            repeat: false,
            window,
        };

        app.world_mut().write_message(event);
    }

    advance(app, 1.0 / 60.0);
}

#[test]
fn console_revisions_follow_output_and_input_changes() {
    let mut console = ConsoleState::default();

    assert_eq!(console.lines_revision(), 0);
    assert_eq!(console.input_revision(), 0);

    console.push_line("first");
    assert_eq!(console.lines_revision(), 1);

    console.push_input("ab");
    assert_eq!(console.input_revision(), 1);
    assert_eq!(console.input(), "ab");

    console.push_input("");
    assert_eq!(console.input_revision(), 1);

    console.pop_input();
    assert_eq!(console.input(), "a");
    assert_eq!(console.input_revision(), 2);

    console.clear_input();
    assert_eq!(console.input_revision(), 3);
    console.clear_input();
    assert_eq!(console.input_revision(), 3);
}
