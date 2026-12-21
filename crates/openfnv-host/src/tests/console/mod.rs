//! Console commands and overlay tests.

use super::*;
use crate::console::ConsoleState;
use crate::console::OutputScrollbar;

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
    assert_help_listed(console);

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

/// Asserts the console scrollback contains the help heading, commands and script functions.
fn assert_help_listed(console: &ConsoleState) {
    assert!(console.lines().iter().any(|line| line == "help"));
    assert!(
        console
            .lines()
            .iter()
            .any(|line| line == "----CONSOLE COMMANDS--------------------")
    );
    assert!(
        console
            .lines()
            .iter()
            .any(|line| line == "ToggleCollision (TCL) -> Toggle collision (no clipping)."),
        "{:?}",
        console.lines()
    );
    assert!(
        console
            .lines()
            .iter()
            .any(|line| line
                == "SetActorValue (SetAV) -> Set an actor value. [player.setav luck, 75]"),
        "{:?}",
        console.lines()
    );
    assert!(
        console
            .lines()
            .iter()
            .any(|line| line == "----SCRIPT FUNCTIONS--------------------")
    );
}

pub(super) fn open_console() -> App {
    let (mut app, _window, _start) = windowed_app();
    app.update();
    press_key(&mut app, KeyCode::Backquote);

    app
}

pub(super) fn send_text(app: &mut App, text: &str) {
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

#[test]
fn console_panel_defaults_to_half_height_and_clamps_resize() {
    let mut console = ConsoleState::default();
    assert!((console.height_fraction() - 0.5).abs() < f32::EPSILON);

    console.set_height_fraction(0.01);
    assert_eq!(
        console.height_fraction(),
        openfnv_ui::console::ConsoleState::min_height()
    );

    console.set_height_fraction(1.5);
    assert_eq!(
        console.height_fraction(),
        openfnv_ui::console::ConsoleState::max_height()
    );

    console.set_height_fraction(f32::NAN);
    assert_eq!(
        console.height_fraction(),
        openfnv_ui::console::ConsoleState::max_height()
    );

    let (mut app, _directory, _data) = save_app();
    app.update();

    let root = app
        .world_mut()
        .query::<(&Node, &BorderColor)>()
        .iter(app.world())
        .find(|(node, _)| node.height == Val::Percent(50.0))
        .map(|(node, border)| (node.clone(), *border))
        .expect("console panel root");

    assert_eq!(root.0.border.top, Val::Px(2.0));
    assert_eq!(root.1.top, crate::menu::HUD_ACCENT);
}

#[test]
fn console_scrollbar_only_appears_when_output_overflows() {
    let mut console = ConsoleState::default();
    assert!(console.output_scrollbar().is_none());

    console.set_visible_output_rows(4);

    for index in 0..4 {
        console.push_line(format!("line {index}"));
    }

    assert!(console.output_scrollbar().is_none());

    for index in 4..10 {
        console.push_line(format!("line {index}"));
    }

    let bar: OutputScrollbar = console.output_scrollbar().expect("scrollbar");
    assert!((bar.thumb_fraction - 0.4).abs() < 1e-4);
    assert!((bar.position_fraction - 1.0).abs() < 1e-4);

    console.scroll_output_up(6);

    let top = console.output_scrollbar().expect("scrollbar");
    assert!(top.position_fraction.abs() < 1e-4);

    console.scroll_output_to_fraction(0.5);

    let middle = console.output_scrollbar().expect("scrollbar");
    assert!((middle.position_fraction - 0.5).abs() < 1e-4);

    console.scroll_output_to_fraction(1.0);
    assert_eq!(
        console
            .visible_output_lines()
            .last()
            .map(|line| line.text.as_str()),
        Some("line 9")
    );
}

#[test]
fn console_input_arrows_selection_and_word_shortcuts() {
    let mut console = ConsoleState::default();
    console.insert_input("alpha beta");

    assert!(console.move_input_horizontal(true, false, false));
    assert_eq!(console.input_cursor(), 9);

    console.move_input_boundary(false, false);
    assert_eq!(console.input_cursor(), 0);

    console.move_input_horizontal(false, false, true);
    assert_eq!(console.input_cursor(), 5);
    assert_eq!(console.selected_copy_text(), None);

    console.move_input_horizontal(true, true, true);
    assert_eq!(console.selected_copy_text().as_deref(), Some("alpha"));

    console.delete_input_word_back();
    assert_eq!(console.input(), " beta");

    console.insert_input("x");
    console.move_input_boundary(true, false);
    console.delete_input_word_back();
    assert_eq!(console.input(), "x ");

    console.select_all_input();

    let cut = console.cut_input_selection();
    assert_eq!(cut.as_deref(), Some("x "));
    assert_eq!(console.input(), "");
}

#[test]
fn console_input_mouse_word_line_and_drag_selection() {
    let mut console = ConsoleState::default();
    console.insert_input("set gamehour");

    assert!(console.select_input_word_at(5));
    assert_eq!(console.selected_copy_text().as_deref(), Some("gamehour"));

    assert!(console.select_input_word_at(0));
    assert_eq!(console.selected_copy_text().as_deref(), Some("set"));

    console.click_input_column(2, false);
    assert!(console.drag_input_column(5));
    assert_eq!(console.selected_copy_text().as_deref(), Some("t g"));

    assert!(console.select_input_line());
    assert_eq!(
        console.selected_copy_text().as_deref(),
        Some("set gamehour")
    );
}

#[test]
fn console_output_scrollback_and_selection_copy() {
    let mut console = ConsoleState::default();
    console.set_visible_output_rows(10);

    for index in 0..40 {
        console.push_line(format!("line {index}"));
    }

    let visible = console.visible_output_lines();
    assert_eq!(
        visible.first().map(|line| line.text.as_str()),
        Some("line 30")
    );
    assert_eq!(
        visible.last().map(|line| line.text.as_str()),
        Some("line 39")
    );

    console.scroll_output_up(5);
    assert_eq!(first_visible_line(&console), Some("line 25"));

    console.push_line("newest");
    assert_eq!(first_visible_line(&console), Some("line 25"));

    console.scroll_output_page_down();
    assert_eq!(last_visible_line(&console), Some("newest"));

    console.clear_input();
    console.push_line("alpha beta");
    console.push_line("gamma delta");
    console.scroll_output_to_bottom();
    console.begin_output_selection(41, 2);
    console.extend_output_selection(42, 4);
    assert_eq!(
        console.selected_copy_text().as_deref(),
        Some("pha beta\ngamma")
    );
}

fn first_visible_line(console: &ConsoleState) -> Option<&str> {
    console
        .visible_output_lines()
        .first()
        .map(|line| line.text.as_str())
}

fn last_visible_line(console: &ConsoleState) -> Option<&str> {
    console
        .visible_output_lines()
        .last()
        .map(|line| line.text.as_str())
}

#[test]
fn console_output_double_and_triple_click_selection() {
    let mut console = ConsoleState::default();
    console.push_line("alpha beta");
    console.push_line("gamma delta");
    console.set_visible_output_rows(5);

    console.select_output_word_at(0, 7);
    assert_eq!(console.selected_copy_text().as_deref(), Some("beta"));

    console.select_output_line_at(1);
    assert_eq!(console.selected_copy_text().as_deref(), Some("gamma delta"));

    console.clear_output_selection();
    assert_eq!(console.selected_copy_text(), None);
}

#[test]
fn console_completion_popup_lists_and_tab_cycles_commands_and_arguments() {
    let mut console = ConsoleState::default();
    assert!(console.completion_popup().is_none());
    console.insert_input("seta");

    let hint = console.completion_hint().expect("command hint");
    assert!(hint.candidates.iter().any(|value| value == "SetActorValue"));
    assert!(hint.candidates.iter().any(|value| value == "SetAV"));

    let popup = console.completion_popup().expect("command popup");
    assert_eq!(popup.candidates, hint.candidates);
    assert_eq!(popup.selected, 0);

    assert!(console.complete());
    assert_eq!(console.input(), "SetAngle");
    assert_eq!(console.completion_popup().expect("cycle popup").selected, 0);
    assert!(console.complete());
    assert_eq!(console.input(), "SetActorValue");
    assert_eq!(console.completion_popup().expect("cycle popup").selected, 1);
    assert!(console.complete());
    assert_eq!(console.input(), "SetAV");
    assert_eq!(console.completion_popup().expect("cycle popup").selected, 2);
}

#[test]
fn console_history_up_down_restores_draft() {
    let mut console = ConsoleState::default();
    console.record_history("first".to_string());
    console.record_history("second".to_string());
    console.insert_input("draft");

    assert!(console.history_up());
    assert_eq!(console.input(), "second");
    assert!(console.history_up());
    assert_eq!(console.input(), "first");
    assert!(console.history_down());
    assert_eq!(console.input(), "second");
    assert!(console.history_down());
    assert_eq!(console.input(), "draft");
    assert!(!console.history_down());
}

#[test]
fn console_history_skips_duplicate_commands_in_both_directions() {
    let mut console = ConsoleState::default();
    console.record_history("alpha".to_string());
    console.record_history("beta".to_string());
    console.record_history("beta".to_string());
    console.record_history("alpha".to_string());
    console.insert_input("draft");

    for expected in ["alpha", "beta", "beta"] {
        assert!(console.history_up());
        assert_eq!(console.input(), expected);
    }

    for expected in ["alpha", "draft"] {
        assert!(console.history_down());
        assert_eq!(console.input(), expected);
    }

    assert!(!console.history_down());
}

#[test]
fn console_ui_typing_shows_suggestion_popup_and_tab_cycles() {
    let mut app = open_console();
    send_text(&mut app, "seta");

    let mut texts = Vec::new();

    for text in app.world_mut().query::<&Text>().iter(app.world()) {
        texts.push(text.0.clone());
    }

    assert!(
        texts
            .iter()
            .any(|text| text.lines().any(|line| line == "SetAngle")
                && text.lines().any(|line| line == "SetActorValue")
                && text.lines().any(|line| line == "SetAV"))
    );

    press_key(&mut app, KeyCode::Tab);
    assert_eq!(app.world().resource::<ConsoleState>().input(), "SetAngle");

    press_key(&mut app, KeyCode::Tab);
    assert_eq!(
        app.world().resource::<ConsoleState>().input(),
        "SetActorValue"
    );

    press_key(&mut app, KeyCode::Tab);
    assert_eq!(app.world().resource::<ConsoleState>().input(), "SetAV");
}

#[test]
fn console_ctrl_chords_delete_words_and_select_with_arrows() {
    let (mut app, _directory, _data) = save_app();
    press_key(&mut app, KeyCode::Backquote);
    send_text(&mut app, "alpha beta");

    press_chord(&mut app, &[KeyCode::ControlLeft, KeyCode::ArrowLeft]);
    assert_eq!(app.world().resource::<ConsoleState>().input_cursor(), 6);

    press_chord(
        &mut app,
        &[KeyCode::ControlLeft, KeyCode::ShiftLeft, KeyCode::ArrowLeft],
    );
    assert_eq!(
        app.world()
            .resource::<ConsoleState>()
            .selected_copy_text()
            .as_deref(),
        Some("alpha ")
    );

    press_chord(&mut app, &[KeyCode::ControlLeft, KeyCode::Backspace]);
    assert_eq!(app.world().resource::<ConsoleState>().input(), "beta");
}

#[test]
fn console_text_insertion_ignores_controls_and_caps_length() {
    let mut console = ConsoleState::default();
    console.insert_input("a\nb\tc");
    assert_eq!(console.input(), "abc");

    let long = "x".repeat(openfnv_ui::console::ConsoleState::max_input_chars() + 50);
    console.paste_input(&long);
    assert_eq!(
        console.input().chars().count(),
        openfnv_ui::console::ConsoleState::max_input_chars()
    );
}

pub(super) fn press_chord(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(*key);
    }

    advance(app, 1.0 / 60.0);

    for key in keys {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(*key);
    }
}

mod actors;
mod commands;
mod features;
mod primitives;
mod repeat;
mod settings;
mod show_vars;
mod world;
