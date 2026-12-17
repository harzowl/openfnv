//! Console key actions, clipboard shortcuts and printable text insertion.

use bevy::clipboard::Clipboard;
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput};

use crate::console::ConsoleState;

/// Modifier keys read from the frame keyboard state.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Modifiers {
    /// Control is held on either side.
    control: bool,

    /// Shift is held on either side.
    shift: bool,

    /// Alt is held on either side.
    alt: bool,

    /// Super/Command is held on either side.
    super_key: bool,
}

impl Modifiers {
    /// Reads modifier states from the current keyboard input resource.
    pub(crate) fn read(keys: &ButtonInput<KeyCode>) -> Self {
        Self {
            control: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight),
            shift: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            alt: keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight),
            super_key: keys.pressed(KeyCode::SuperLeft) || keys.pressed(KeyCode::SuperRight),
        }
    }

    /// Returns whether text insertion should be suppressed for a shortcut chord.
    pub(crate) const fn blocks_text(self) -> bool {
        self.control || self.alt || self.super_key
    }

    /// Returns whether either shortcut modifier used for word motion is held.
    const fn word(self) -> bool {
        self.control || self.alt
    }
}

/// Applies discrete key actions to the console input and scrollback.
pub(crate) fn handle_keys(
    keys: &ButtonInput<KeyCode>,
    console: &mut ConsoleState,
    clipboard: &mut Option<&mut Clipboard>,
    modifiers: Modifiers,
) {
    handle_shortcuts(keys, console, clipboard, modifiers);
    handle_motion(keys, console, modifiers);
    handle_deletion(keys, console, modifiers);
}

/// Applies copy, cut, paste, select-all and Tab completion shortcuts.
fn handle_shortcuts(
    keys: &ButtonInput<KeyCode>,
    console: &mut ConsoleState,
    clipboard: &mut Option<&mut Clipboard>,
    modifiers: Modifiers,
) {
    if (modifiers.control && keys.just_pressed(KeyCode::KeyC)) || keys.just_pressed(KeyCode::Insert)
    {
        copy_selection(console, clipboard.as_deref_mut());
    }

    let cut = (modifiers.control && keys.just_pressed(KeyCode::KeyX))
        || (!modifiers.control && modifiers.shift && keys.just_pressed(KeyCode::Delete));

    if cut {
        cut_selection(console, clipboard.as_deref_mut());
    }

    let paste = (modifiers.control && keys.just_pressed(KeyCode::KeyV))
        || (!modifiers.control && modifiers.shift && keys.just_pressed(KeyCode::Insert));

    if paste {
        paste_clipboard(console, clipboard.as_deref_mut());
    }

    if modifiers.control && keys.just_pressed(KeyCode::KeyA) {
        console.select_all_input();
    }

    if keys.just_pressed(KeyCode::Tab) {
        if modifiers.shift {
            console.complete_backwards();
        } else {
            console.complete();
        }
    }
}

/// Applies cursor movement, history navigation and scrollback page keys.
fn handle_motion(keys: &ButtonInput<KeyCode>, console: &mut ConsoleState, modifiers: Modifiers) {
    if keys.just_pressed(KeyCode::ArrowLeft) {
        console.move_input_horizontal(true, modifiers.shift, modifiers.word());
    }

    if keys.just_pressed(KeyCode::ArrowRight) {
        console.move_input_horizontal(false, modifiers.shift, modifiers.word());
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        if modifiers.control {
            console.scroll_output_up(1);
        } else {
            console.history_up();
        }
    }

    if keys.just_pressed(KeyCode::ArrowDown) {
        if modifiers.control {
            console.scroll_output_down(1);
        } else {
            console.history_down();
        }
    }

    if keys.just_pressed(KeyCode::Home) {
        console.move_input_boundary(false, modifiers.shift);
    }

    if keys.just_pressed(KeyCode::End) {
        console.move_input_boundary(true, modifiers.shift);
    }

    if keys.just_pressed(KeyCode::PageUp) {
        console.scroll_output_page_up();
    }

    if keys.just_pressed(KeyCode::PageDown) {
        console.scroll_output_page_down();
    }
}

/// Applies character, word and selection deletion keys.
fn handle_deletion(keys: &ButtonInput<KeyCode>, console: &mut ConsoleState, modifiers: Modifiers) {
    if keys.just_pressed(KeyCode::Backspace) {
        if modifiers.word() {
            console.delete_input_word_back();
        } else {
            console.pop_input();
        }
    }

    let plain_delete = !(modifiers.shift && !modifiers.control);

    if keys.just_pressed(KeyCode::Delete) && plain_delete {
        if modifiers.word() {
            console.delete_input_word_forward();
        } else {
            console.delete_input_forward();
        }
    }
}

/// Copies whichever console selection is active.
fn copy_selection(console: &ConsoleState, clipboard: Option<&mut Clipboard>) {
    if let Some(text) = console.selected_copy_text() {
        write_clipboard(clipboard, text);
    }
}

/// Cuts the input selection to the clipboard.
fn cut_selection(console: &mut ConsoleState, clipboard: Option<&mut Clipboard>) {
    if let Some(text) = console.cut_input_selection() {
        write_clipboard(clipboard, text);
    }
}

/// Writes text to the clipboard when the resource is available.
fn write_clipboard(clipboard: Option<&mut Clipboard>, text: String) {
    if let Some(clipboard) = clipboard
        && let Err(error) = clipboard.set_text(text)
    {
        tracing::warn!(?error, "console clipboard write failed");
    }
}

/// Pastes clipboard text into the input line.
fn paste_clipboard(console: &mut ConsoleState, clipboard: Option<&mut Clipboard>) {
    let Some(clipboard) = clipboard else {
        return;
    };
    let mut read = clipboard.fetch_text();

    if let Some(Ok(text)) = read.poll_result() {
        console.paste_input(&text);
    }
}

/// Inserts one printable keyboard event into the console input.
pub(crate) fn handle_text_event(console: &mut ConsoleState, event: &KeyboardInput, blocked: bool) {
    if blocked || event.state != ButtonState::Pressed || is_non_text_key(event.key_code) {
        return;
    }

    let Some(text) = event.text.as_deref() else {
        return;
    };

    if text.is_empty() || text.chars().all(char::is_control) {
        return;
    }

    console.insert_input(text);
}

/// Returns whether a key code is a control or navigation key that must not insert text.
fn is_non_text_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::Backquote
            | KeyCode::Escape
            | KeyCode::Enter
            | KeyCode::NumpadEnter
            | KeyCode::Backspace
            | KeyCode::Delete
            | KeyCode::Tab
            | KeyCode::ArrowLeft
            | KeyCode::ArrowRight
            | KeyCode::ArrowUp
            | KeyCode::ArrowDown
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
            | KeyCode::Insert
    )
}
