//! Console toggle, submission and input event routing.

use bevy::prelude::*;

use crate::console::ui::keys::{self, Modifiers};
use crate::console::ui::params::ConsoleInput;
use crate::console::ui::pointer::{self, ConsoleInteraction};
use crate::console::{ConsoleState, commands};
use crate::menu::StartMenu;
use crate::ui::toast::Toasts;
use crate::{DataDirectory, SessionHost};

/// Handles console toggles, keyboard editing, mouse selection, resizing and scrolling.
pub(crate) fn interact(
    mut input: ConsoleInput<'_, '_>,
    mut console: ResMut<ConsoleState>,
    mut host: ResMut<SessionHost>,
    data: Option<Res<DataDirectory>>,
    mut toasts: Option<ResMut<Toasts>>,
    mut interaction: Local<ConsoleInteraction>,
) {
    let menu_open = input.menu.as_deref().is_some_and(StartMenu::is_open);

    if input.keys.just_pressed(KeyCode::Backquote) && !menu_open {
        let next = !console.is_open();
        console.set_open(next);
        *interaction = ConsoleInteraction::default();
    }

    if console.is_open() && input.keys.just_pressed(KeyCode::Escape) {
        console.close();
        *interaction = ConsoleInteraction::default();
    }

    if console.is_open()
        && (input.keys.just_pressed(KeyCode::Enter)
            || input.keys.just_pressed(KeyCode::NumpadEnter))
    {
        submit(
            &mut console,
            &mut host,
            data.as_deref(),
            toasts.as_deref_mut(),
        );
    }

    let open = console.is_open();
    let modifiers = Modifiers::read(&input.keys);

    if open {
        let mut clipboard = input.clipboard.as_deref_mut();
        keys::handle_keys(&input.keys, &mut console, &mut clipboard, modifiers);
        pointer::handle_pointer(&mut input, &mut console, &mut interaction);
    } else {
        interaction.reset();
    }

    for event in input.keyboard.read() {
        if open {
            keys::handle_text_event(&mut console, event, modifiers.blocks_text());
        }
    }
}

/// Submits the current input line and appends echoed command output.
fn submit(
    console: &mut ConsoleState,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    toasts: Option<&mut Toasts>,
) {
    let line = console.input().trim().to_string();
    console.clear_input();

    if line.is_empty() {
        return;
    }

    console.record_history(line.clone());

    let output = commands::execute_line_result(&line, host, data);
    console.push_command_line(line, output.success);

    if let Some(message) = output.toast
        && let Some(toasts) = toasts
    {
        toasts.push(message);
    }

    for entry in output.lines {
        console.push_line(entry);
    }

    console.scroll_output_to_bottom();
}
