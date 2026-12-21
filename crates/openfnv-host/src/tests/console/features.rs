//! Console syntax highlighting, text outline and reverse completion tests.

use bevy::text::TextSpan;

use super::super::*;
use super::{open_console, press_chord, send_text};
use crate::console::ConsoleState;
use crate::console::highlight::{
    self, COMMAND_COLOR, INVALID_COMMAND_COLOR, NUMBER_COLOR, OUTLINE_COLOR, STRING_COLOR,
};
use crate::console::output::OutputMarker;

#[test]
fn console_highlight_spans_classify_command_strings_and_numbers() {
    let spans = highlight::InputSpans::parse("setav speedmult 200");
    let joined: String = spans.iter().map(|span| span.text.as_str()).collect();

    assert_eq!(joined, "setav speedmult 200");
    assert_eq!(spans[0].color, COMMAND_COLOR);
    assert!(
        spans
            .iter()
            .any(|span| span.text == "speedmult" && span.color == STRING_COLOR)
    );
    assert!(
        spans
            .iter()
            .any(|span| span.text == "200" && span.color == NUMBER_COLOR)
    );

    let invalid = highlight::InputSpans::parse("notacommand");
    assert_eq!(invalid[0].color, INVALID_COMMAND_COLOR);

    let quoted = highlight::InputSpans::parse("save \"my file\" 3.5");
    assert!(
        quoted
            .iter()
            .any(|span| span.text == "\"my file\"" && span.color == STRING_COLOR)
    );
    assert!(
        quoted
            .iter()
            .any(|span| span.text == "3.5" && span.color == NUMBER_COLOR)
    );
}

#[test]
fn console_shift_tab_cycles_completion_backwards() {
    let mut console = ConsoleState::default();
    console.insert_input("player.getpos ");

    assert!(console.complete_backwards());
    assert_eq!(console.input(), "player.getpos z");
    assert!(console.complete_backwards());
    assert_eq!(console.input(), "player.getpos y");
    assert!(console.complete());
    assert_eq!(console.input(), "player.getpos z");
    assert!(console.complete());
    assert_eq!(console.input(), "player.getpos x");
}

#[test]
fn console_completion_cycles_with_shift_and_ctrl_arrows() {
    let mut app = open_console();
    send_text(&mut app, "player.getpos ");

    let chords = [
        ([KeyCode::ShiftLeft, KeyCode::ArrowDown], "player.getpos x"),
        (
            [KeyCode::ControlLeft, KeyCode::ArrowDown],
            "player.getpos y",
        ),
        ([KeyCode::ShiftLeft, KeyCode::ArrowUp], "player.getpos x"),
        ([KeyCode::ControlLeft, KeyCode::ArrowUp], "player.getpos z"),
    ];

    for (keys, expected) in chords {
        press_chord(&mut app, &keys);
        assert_eq!(app.world().resource::<ConsoleState>().input(), expected);
    }
}

#[test]
fn console_ui_renders_colored_spans_outline_and_shift_tab() {
    let mut app = open_console();
    send_text(&mut app, "player.getpos ");
    press_chord(&mut app, &[KeyCode::ShiftLeft, KeyCode::Tab]);

    assert_eq!(
        app.world().resource::<ConsoleState>().input(),
        "player.getpos z"
    );

    let mut query = app.world_mut().query::<(&TextSpan, &TextColor)>();
    let spans: Vec<(String, Color)> = query
        .iter(app.world())
        .map(|(text, color)| (text.0.clone(), color.0))
        .collect();
    let main: String = spans
        .iter()
        .filter(|(_, color)| *color != OUTLINE_COLOR)
        .map(|(text, _)| text.as_str())
        .collect();

    assert_eq!(main, "player.getpos z");
    assert!(
        spans
            .iter()
            .any(|(text, color)| text == "player.getpos" && *color == COMMAND_COLOR)
    );
    assert!(
        spans
            .iter()
            .any(|(text, color)| text == "player.getpos" && *color == OUTLINE_COLOR)
    );
    assert!(
        spans
            .iter()
            .any(|(text, color)| text == "z" && *color == STRING_COLOR)
    );
}

#[test]
fn console_completion_popup_is_per_argument() {
    let mut console = ConsoleState::default();
    console.insert_input("set ");

    assert_eq!(
        console.completion_hint().expect("hint").candidates,
        ["gamehour"]
    );

    let popup = console.completion_popup().expect("set popup");
    assert_eq!(popup.candidates, ["gamehour"]);
    assert_eq!(popup.anchor, 4);

    console.clear_input();
    console.insert_input("player.getpos ");

    let popup = console.completion_popup().expect("choice popup");
    assert_eq!(popup.anchor, 14);

    let hint = console.completion_hint().expect("choice hint");
    assert_eq!(hint.candidates, ["x", "y", "z"]);
    assert!(console.complete());
    assert_eq!(console.input(), "player.getpos x");

    console.clear_input();
    console.insert_input("fw ");

    let popup = console.completion_popup().expect("weather hint popup");
    assert_eq!(popup.candidates, ["<Weather: reference>"]);
    assert_eq!(popup.selectable, [false]);

    console.clear_input();
    console.insert_input("setav ");

    let popup = console.completion_popup().expect("argument popup");
    assert!(popup.candidates.len() > 1);
    assert!(popup.candidates.iter().any(|value| value == "speedmult"));
    assert!(popup.selectable.iter().all(|selectable| *selectable));
}

#[test]
fn console_disabled_argument_hints_are_not_selectable() {
    let mut console = ConsoleState::default();
    console.insert_input("player.setav health ");

    let hint = console.completion_hint().expect("health amount hint");
    assert_eq!(hint.candidates, ["<Amount: number>"]);
    assert_eq!(hint.selectable, [false]);

    let popup = console.completion_popup().expect("hint popup");
    assert_eq!(popup.candidates, ["<Amount: number>"]);
    assert_eq!(popup.selectable, [false]);

    console.hover_completion_row(0);
    assert!(!console.complete());
    assert!(!console.complete_backwards());
    assert!(!console.click_completion_row(0));
    assert_eq!(console.input(), "player.setav health ");

    console.clear_input();
    console.insert_input("player.placeatmehealthpercent ");
    assert_eq!(
        console.completion_hint().expect("base hint").candidates,
        ["<Base: reference>"]
    );
    console.insert_input("00104C0C ");
    assert_eq!(
        console.completion_hint().expect("percent hint").candidates,
        ["<HealthPercent: number>"]
    );
    console.insert_input("50 ");
    assert_eq!(
        console.completion_hint().expect("count hint").candidates,
        ["<SpawnCount: number>"]
    );
    console.insert_input("1 ");
    assert_eq!(
        console.completion_hint().expect("offset hint").candidates,
        ["<Offset: number>"]
    );
    console.insert_input("0 ");
    assert_eq!(
        console
            .completion_hint()
            .expect("direction hint")
            .candidates,
        ["<Orientation: number>"]
    );
}

#[test]
fn console_completion_fills_required_single_choice_arguments() {
    let mut console = ConsoleState::default();
    console.insert_input("set ");
    assert!(console.complete());
    assert_eq!(console.input(), "set gamehour");
    assert!(console.insert_input(" "));
    assert_eq!(console.input(), "set gamehour to ");

    console.clear_input();
    console.insert_input("set ");
    assert!(console.click_completion_row(0));
    assert_eq!(console.input(), "set gamehour to ");

    console.clear_input();
    console.insert_input("player.setav ");
    assert!(console.complete());
    assert!(console.insert_input(" "));
    assert_eq!(console.input(), "player.setav aggression ");
}

#[test]
fn console_completion_mouse_hover_click_and_wheel_scroll() {
    let mut console = ConsoleState::default();
    console.insert_input("player.getpos ");

    console.hover_completion_row(1);

    let popup = console.completion_popup().expect("hover popup");
    assert_eq!(popup.selected, 1);
    console.clear_completion_hover();
    assert_eq!(console.completion_popup().expect("reset popup").selected, 0);
    assert!(console.click_completion_row(2));
    assert_eq!(console.input(), "player.getpos z ");

    console.clear_input();
    console.insert_input("seta");

    let candidates = console.completion_popup().expect("scroll popup").candidates;
    assert!(candidates.len() > 8);
    assert!(console.scroll_completion(3));

    let popup = console.completion_popup().expect("scrolled popup");
    assert_eq!(popup.window_start, 3);
    console.hover_completion_row(0);
    assert_eq!(
        console.completion_popup().expect("selected popup").selected,
        3
    );
    assert!(console.click_completion_row(0));
    assert_eq!(console.input(), format!("{} ", candidates[3]));

    console.clear_input();
    console.insert_input("set ");
    assert!(console.click_completion_row(0));
    assert_eq!(console.input(), "set gamehour to ");
    assert!(console.completion_popup().is_none());
}

#[test]
fn console_command_lines_store_success_and_failure_markers() {
    let mut console = ConsoleState::default();
    console.push_command_line("help", true);
    console.push_line("----CONSOLE COMMANDS--------------------");
    console.push_command_line("nonesuch", false);
    console.push_line("Script command \"nonesuch\" not found.");

    assert_eq!(console.output_marker(0), OutputMarker::Success);
    assert_eq!(console.output_marker(1), OutputMarker::None);
    assert_eq!(console.output_marker(2), OutputMarker::Failure);
    assert_eq!(console.output_marker(3), OutputMarker::None);
}
