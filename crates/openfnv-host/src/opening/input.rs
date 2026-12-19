//! Keyboard and mouse input for opening modals, subtitles and topic menus.

use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::input::mouse::MouseButton;
use bevy::prelude::*;

use openfnv_game::{AppearanceModal, OpeningModal, Session};

use super::OpeningFocus;
use crate::SessionHost;
use crate::console::ConsoleState;
use crate::menu::StartMenu;

/// Handles keyboard and mouse input for opening modals and dialogue.
pub(crate) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut keyboard: MessageReader<KeyboardInput>,
    menu: Option<Res<StartMenu>>,
    console: Option<Res<ConsoleState>>,
    mut focus: ResMut<OpeningFocus>,
    mut host: ResMut<SessionHost>,
) {
    let events: Vec<KeyboardInput> = keyboard.read().cloned().collect();

    if crate::menu::is_modal_open(menu.as_deref(), console.as_deref()) {
        return;
    }

    let Some(session) = host.session.as_mut() else {
        return;
    };

    if let Some(modal) = session.opening_modal().cloned() {
        handle_modal(&keys, &events, modal, &mut focus, session);

        return;
    }

    handle_scene(&keys, &mouse, &mut focus, session);
}

/// Handles dialogue advance and topic selection when no modal is open.
fn handle_scene(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    focus: &mut OpeningFocus,
    session: &mut Session,
) {
    if session.active_dialogue_line().is_some() {
        if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter])
            || mouse.just_pressed(MouseButton::Left)
        {
            if !session.advance_dialogue_response() {
                session.advance_dialogue();
            }

            focus.selected = 0;
        }

        return;
    }

    if session.dialogue_topics().is_empty() {
        return;
    }

    let count = session.dialogue_topics().len();

    if any_key(keys, &[KeyCode::ArrowDown, KeyCode::KeyS]) {
        focus.selected = (focus.selected + 1) % count;
    }

    if any_key(keys, &[KeyCode::ArrowUp, KeyCode::KeyW]) {
        focus.selected = (focus.selected + count - 1) % count;
    }

    if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]) {
        session.choose_dialogue_topic(focus.selected.min(count - 1));
        focus.selected = 0;
    }
}

/// Applies key input while an opening modal is active.
fn handle_modal(
    keys: &ButtonInput<KeyCode>,
    events: &[KeyboardInput],
    modal: OpeningModal,
    focus: &mut OpeningFocus,
    session: &mut Session,
) {
    match modal {
        OpeningModal::Message { modal: message } => message_keys(keys, &message, focus, session),
        OpeningModal::Name { .. } => name_keys(keys, events, session),
        OpeningModal::Appearance { .. } => appearance_keys(keys, session),
        OpeningModal::Special { modal } => special_keys(keys, &modal, session),
        OpeningModal::Tags { .. } => tags_keys(keys, session),
        OpeningModal::Traits { .. } => traits_keys(keys, session),
    }
}

/// Returns whether any listed key was pressed this frame.
fn any_key(keys: &ButtonInput<KeyCode>, codes: &[KeyCode]) -> bool {
    codes.iter().any(|code| keys.just_pressed(*code))
}

/// Handles message-box button selection.
fn message_keys(
    keys: &ButtonInput<KeyCode>,
    message: &openfnv_game::MessageModal,
    focus: &mut OpeningFocus,
    session: &mut Session,
) {
    if message.buttons.len() > 1 {
        let count = message.buttons.len();

        if any_key(keys, &[KeyCode::ArrowRight, KeyCode::KeyD]) {
            focus.selected = (focus.selected + 1) % count;
        }

        if any_key(keys, &[KeyCode::ArrowLeft, KeyCode::KeyA]) {
            focus.selected = (focus.selected + count - 1) % count;
        }

        if any_key(
            keys,
            &[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space],
        ) {
            session.confirm_opening_message(Some(focus.selected.min(count - 1)));
        }

        return;
    }

    if any_key(
        keys,
        &[
            KeyCode::Enter,
            KeyCode::NumpadEnter,
            KeyCode::Space,
            KeyCode::Escape,
        ],
    ) {
        session.confirm_opening_message(None);
    }
}

/// Handles text entry for the name modal.
fn name_keys(keys: &ButtonInput<KeyCode>, events: &[KeyboardInput], session: &mut Session) {
    let blocked = any_key(
        keys,
        &[
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ],
    );

    for event in events {
        if event.state != ButtonState::Pressed {
            continue;
        }

        if event.key_code == KeyCode::Backspace {
            session.opening_name_backspace();
        } else if matches!(event.key_code, KeyCode::Enter | KeyCode::NumpadEnter) {
            session.confirm_opening_name();
        } else if !blocked
            && let Some(text) = event.text.as_deref()
            && !text.is_empty()
            && !text.chars().all(char::is_control)
        {
            for character in text.chars() {
                session.opening_name_push(character);
            }
        }
    }
}

/// Handles appearance preset navigation and commit.
fn appearance_keys(keys: &ButtonInput<KeyCode>, session: &mut Session) {
    if any_key(keys, &[KeyCode::ArrowDown, KeyCode::KeyS]) {
        session.opening_appearance_move(1, AppearanceModal::field_count());
    }

    if any_key(keys, &[KeyCode::ArrowUp, KeyCode::KeyW]) {
        session.opening_appearance_move(-1, AppearanceModal::field_count());
    }

    if any_key(keys, &[KeyCode::ArrowRight, KeyCode::KeyD]) {
        session.opening_appearance_adjust(1);
    }

    if any_key(keys, &[KeyCode::ArrowLeft, KeyCode::KeyA]) {
        session.opening_appearance_adjust(-1);
    }

    if keys.just_pressed(KeyCode::KeyR) {
        session.opening_appearance_reset();
    }

    if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]) {
        session.confirm_opening_appearance();
    }
}

/// Handles SPECIAL allocator navigation, reset and commit.
fn special_keys(
    keys: &ButtonInput<KeyCode>,
    modal: &openfnv_game::SpecialModal,
    session: &mut Session,
) {
    if any_key(keys, &[KeyCode::ArrowDown, KeyCode::KeyS]) {
        session.opening_special_move(1);
    }

    if any_key(keys, &[KeyCode::ArrowUp, KeyCode::KeyW]) {
        session.opening_special_move(-1);
    }

    if any_key(keys, &[KeyCode::ArrowRight, KeyCode::KeyD]) {
        session.opening_special_adjust(modal.selected, 1);
    }

    if any_key(keys, &[KeyCode::ArrowLeft, KeyCode::KeyA]) {
        session.opening_special_adjust(modal.selected, -1);
    }

    if keys.just_pressed(KeyCode::KeyR) {
        session.opening_special_reset();
    }

    if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]) {
        session.confirm_opening_special();
    }
}

/// Handles tag-skill navigation, toggling, reset and commit.
fn tags_keys(keys: &ButtonInput<KeyCode>, session: &mut Session) {
    if any_key(keys, &[KeyCode::ArrowDown, KeyCode::KeyS]) {
        session.opening_tags_move(1);
    }

    if any_key(keys, &[KeyCode::ArrowUp, KeyCode::KeyW]) {
        session.opening_tags_move(-1);
    }

    if any_key(keys, &[KeyCode::Space, KeyCode::ArrowRight, KeyCode::KeyD]) {
        session.opening_tags_toggle_row();
    }

    if keys.just_pressed(KeyCode::KeyR) {
        session.opening_tags_reset();
    }

    if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]) {
        session.confirm_opening_tags();
    }
}

/// Handles trait navigation, toggling, reset and commit.
fn traits_keys(keys: &ButtonInput<KeyCode>, session: &mut Session) {
    if any_key(keys, &[KeyCode::ArrowDown, KeyCode::KeyS]) {
        session.opening_traits_move(1);
    }

    if any_key(keys, &[KeyCode::ArrowUp, KeyCode::KeyW]) {
        session.opening_traits_move(-1);
    }

    if any_key(keys, &[KeyCode::Space, KeyCode::ArrowRight, KeyCode::KeyD]) {
        session.opening_traits_toggle_row();
    }

    if keys.just_pressed(KeyCode::KeyR) {
        session.opening_traits_reset();
    }

    if any_key(keys, &[KeyCode::Enter, KeyCode::NumpadEnter]) {
        session.confirm_opening_traits();
    }
}
