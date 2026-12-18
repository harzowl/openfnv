//! Console toggle, submission and input event routing.

use bevy::prelude::*;
use openfnv_render::RenderSettings;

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
    mut settings: Option<ResMut<RenderSettings>>,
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
            settings.as_mut(),
            toasts.as_deref_mut(),
        );
    }

    let open = console.is_open();
    let modifiers = Modifiers::read(&input.keys);

    if open {
        handle_open_input(&mut input, &mut console, modifiers, &mut interaction);
    } else {
        interaction.reset();

        for _ in input.keyboard.read() {}
    }
}

/// Applies console editing, pointer and keyboard event handling while open.
fn handle_open_input(
    input: &mut ConsoleInput<'_, '_>,
    console: &mut ConsoleState,
    modifiers: Modifiers,
    interaction: &mut ConsoleInteraction,
) {
    let mut clipboard = input.clipboard.as_deref_mut();
    keys::handle_keys(&input.keys, console, &mut clipboard, modifiers);
    pointer::handle_pointer(input, console, interaction);

    for event in input.keyboard.read() {
        keys::handle_keyboard_event(console, event, modifiers);
    }
}

/// Submits the current input line and appends echoed command output.
fn submit(
    console: &mut ConsoleState,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    mut settings: Option<&mut ResMut<RenderSettings>>,
    toasts: Option<&mut Toasts>,
) {
    let line = console.input().trim().to_string();
    console.clear_input();

    if line.is_empty() {
        return;
    }

    console.record_history(line.clone());

    let borrowed = settings
        .as_mut()
        .map(|settings| settings.bypass_change_detection() as &mut RenderSettings);
    let output = commands::execute_line_result(&line, host, data, borrowed);

    if output.settings_changed
        && let Some(settings) = settings
    {
        settings.set_changed();
    }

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

    if output.close_console {
        console.close();
    }
}
