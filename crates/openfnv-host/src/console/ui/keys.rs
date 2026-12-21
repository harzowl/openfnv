//! Console key actions, clipboard shortcuts and printable text insertion.

use bevy::clipboard::Clipboard;
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput};

use crate::console::ConsoleState;

/// Editing and navigation keys that accept OS-generated repeat events.
const REPEATABLE_EDIT_KEYS: [KeyCode; 10] = [
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::Backspace,
    KeyCode::Delete,
];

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
    handle_editing_keys(keys, console, modifiers);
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

/// Applies newly pressed editing keys.
fn handle_editing_keys(
    keys: &ButtonInput<KeyCode>,
    console: &mut ConsoleState,
    modifiers: Modifiers,
) {
    for key in REPEATABLE_EDIT_KEYS {
        if keys.just_pressed(key) {
            apply_edit_key(key, console, modifiers);
        }
    }
}

/// Applies one deletion, cursor motion or history navigation key action.
fn apply_edit_key(key: KeyCode, console: &mut ConsoleState, modifiers: Modifiers) {
    match key {
        KeyCode::ArrowLeft => {
            console.move_input_horizontal(true, modifiers.shift, modifiers.word());
        }
        KeyCode::ArrowRight => {
            console.move_input_horizontal(false, modifiers.shift, modifiers.word());
        }
        KeyCode::ArrowUp => {
            if !cycle_completion_with_arrow(console, modifiers, true) {
                move_history_or_scroll(console, modifiers, true);
            }
        }
        KeyCode::ArrowDown => {
            if !cycle_completion_with_arrow(console, modifiers, false) {
                move_history_or_scroll(console, modifiers, false);
            }
        }
        KeyCode::Home => {
            console.move_input_boundary(false, modifiers.shift);
        }
        KeyCode::End => {
            console.move_input_boundary(true, modifiers.shift);
        }
        KeyCode::PageUp => {
            console.scroll_output_page_up();
        }
        KeyCode::PageDown => {
            console.scroll_output_page_down();
        }
        KeyCode::Backspace => apply_delete_key(console, modifiers, false),
        KeyCode::Delete => apply_delete_key(console, modifiers, true),
        _ => {}
    }
}

/// Applies one backward or forward deletion key action.
fn apply_delete_key(console: &mut ConsoleState, modifiers: Modifiers, forward: bool) {
    if forward {
        if modifiers.shift && !modifiers.control {
            return;
        }

        if modifiers.word() {
            console.delete_input_word_forward();
        } else {
            console.delete_input_forward();
        }
    } else if modifiers.word() {
        console.delete_input_word_back();
    } else {
        console.pop_input();
    }
}

/// Moves one command-history entry or scrolls output for an arrow key.
fn move_history_or_scroll(console: &mut ConsoleState, modifiers: Modifiers, up: bool) {
    if modifiers.control {
        if up {
            console.scroll_output_up(1);
        } else {
            console.scroll_output_down(1);
        }
    } else if up {
        console.history_up();
    } else {
        console.history_down();
    }
}

/// Cycles one completion candidate when Shift or Ctrl is held on an arrow key.
fn cycle_completion_with_arrow(
    console: &mut ConsoleState,
    modifiers: Modifiers,
    backwards: bool,
) -> bool {
    if !modifiers.shift && !modifiers.control {
        return false;
    }

    if backwards {
        console.complete_backwards()
    } else {
        console.complete()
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

impl ConsoleState {
    /// Handles one keyboard event for text insertion and OS-driven key repeat.
    pub(crate) fn handle_keyboard_event(&mut self, event: &KeyboardInput, modifiers: Modifiers) {
        if event.state != ButtonState::Pressed {
            return;
        }

        if event.repeat {
            handle_repeat_event(self, event, modifiers);

            return;
        }

        if !modifiers.blocks_text() {
            insert_event_text(self, event);
        }
    }
}

/// Applies one OS-generated repeated key event for repeatable keys.
fn handle_repeat_event(console: &mut ConsoleState, event: &KeyboardInput, modifiers: Modifiers) {
    if REPEATABLE_EDIT_KEYS.contains(&event.key_code) {
        apply_edit_key(event.key_code, console, modifiers);

        return;
    }

    if !modifiers.blocks_text() {
        insert_event_text(console, event);
    }
}

/// Inserts printable text from one keyboard event when it is a text key.
fn insert_event_text(console: &mut ConsoleState, event: &KeyboardInput) {
    if is_non_text_key(event.key_code) {
        return;
    }

    if let Some(text) = printable_text(event) {
        console.insert_input(text);
    }
}

/// Returns printable text produced by one keyboard event.
fn printable_text(event: &KeyboardInput) -> Option<&str> {
    let text = event.text.as_deref()?;

    (!text.is_empty() && !text.chars().all(char::is_control)).then_some(text)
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
