//! Console overlay layout, key input and view updates.

use bevy::ecs::message::MessageReader;
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::prelude::*;

use crate::console::commands;
use crate::console::{CONSOLE_VISIBLE_LINES, ConsoleState};
use crate::menu::{HUD_ACCENT, StartMenu};
use crate::ui::set_visibility;
use crate::{DataDirectory, SessionHost};

/// Root of the console overlay.
#[derive(Component)]
pub(crate) struct ConsoleRoot;

/// Text node showing recent output lines.
#[derive(Component)]
pub(crate) struct ConsoleOutput;

/// Text node showing the editable input line.
#[derive(Component)]
pub(crate) struct ConsoleInput;

/// Padding in logical pixels around the console text.
const CONSOLE_PADDING: f32 = 24.0;

/// Font size of console text in logical pixels.
const CONSOLE_FONT_SIZE: f32 = 16.0;

/// Spawns the hidden console overlay.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(CONSOLE_PADDING)),
                display: Display::None,
                ..crate::ui::fullscreen_overlay()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            Visibility::Hidden,
            ConsoleRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(""),
                TextFont {
                    font_size: bevy::text::FontSize::Px(CONSOLE_FONT_SIZE),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
                ConsoleOutput,
            ));
            root.spawn((
                Text::new("|"),
                TextFont {
                    font_size: bevy::text::FontSize::Px(CONSOLE_FONT_SIZE),
                    ..TextFont::default()
                },
                TextColor(HUD_ACCENT),
                ConsoleInput,
            ));
        });
}

/// Handles the console toggle, typing, submit and backspace.
pub(crate) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    menu: Option<Res<StartMenu>>,
    mut console: ResMut<ConsoleState>,
    mut host: ResMut<SessionHost>,
    data: Option<Res<DataDirectory>>,
    mut keyboard: MessageReader<KeyboardInput>,
) {
    let menu_open = menu.as_deref().is_some_and(StartMenu::is_open);

    if keys.just_pressed(KeyCode::Backquote) && !menu_open {
        let next = !console.is_open();
        console.set_open(next);
    }

    if console.is_open() && keys.just_pressed(KeyCode::Escape) {
        console.close();
    }

    if console.is_open()
        && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))
    {
        submit(&mut console, &mut host, data.as_deref());
    }

    if console.is_open() && keys.just_pressed(KeyCode::Backspace) {
        console.pop_input();
    }

    let open = console.is_open();

    for event in keyboard.read() {
        if !open || event.state != ButtonState::Pressed {
            continue;
        }

        handle_key(&mut console, event);
    }
}

/// Applies one pressed keyboard event to the open console.
fn handle_key(console: &mut ConsoleState, event: &KeyboardInput) {
    match event.key_code {
        KeyCode::Backquote
        | KeyCode::Escape
        | KeyCode::Enter
        | KeyCode::NumpadEnter
        | KeyCode::Backspace => {}
        _ => console.push_input(event.text.as_deref().unwrap_or("")),
    }
}

/// Submits the current input line and appends command output.
fn submit(console: &mut ConsoleState, host: &mut SessionHost, data: Option<&DataDirectory>) {
    let line = console.input.trim().to_string();
    console.clear_input();

    if line.is_empty() {
        return;
    }

    console.push_line(line.clone());
    console.record_history(line.clone());

    let output = commands::execute_line(&line, host, data);

    for entry in output {
        console.push_line(entry);
    }
}

/// Updates cached visibility and text only when their revisions changed.
pub(crate) fn update(
    console: Res<ConsoleState>,
    mut roots: Query<(&mut Node, &mut Visibility), With<ConsoleRoot>>,
    mut output: Query<&mut Text, (With<ConsoleOutput>, Without<ConsoleInput>)>,
    mut input: Query<&mut Text, (With<ConsoleInput>, Without<ConsoleOutput>)>,
    mut rendered: Local<(Option<bool>, u64, u64)>,
) {
    if rendered.0 != Some(console.is_open()) {
        for (mut node, mut visibility) in &mut roots {
            set_visibility(console.is_open(), &mut node, &mut visibility);
        }

        rendered.0 = Some(console.is_open());
    }

    if rendered.1 != console.lines_revision() {
        let start = console.lines.len().saturating_sub(CONSOLE_VISIBLE_LINES);
        let visible = console.lines[start..].join("\n");

        if let Ok(mut text) = output.single_mut()
            && text.0 != visible
        {
            text.0 = visible;
        }

        rendered.1 = console.lines_revision();
    }

    if rendered.2 != console.input_revision() {
        let line = format!("{}|", console.input);

        if let Ok(mut text) = input.single_mut()
            && text.0 != line
        {
            text.0 = line;
        }

        rendered.2 = console.input_revision();
    }
}
