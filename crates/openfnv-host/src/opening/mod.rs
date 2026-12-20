//! Opening scene modal UI, dialogue subtitles and input handling.

mod autosave;
mod focus;
mod format;
mod input;
mod layout;
mod notifications;
mod view;
mod voice;

pub(crate) use autosave::autosave_on_request;

#[cfg(test)]
pub(crate) use focus::focus_target_for_speaker;
pub(crate) use focus::update as update_focus;
pub(crate) use input::interact;
pub(crate) use layout::setup;
pub(crate) use notifications::forward_notifications;
pub(crate) use view::update;
pub(crate) use voice::{OpeningVoice, update as update_voice};

use bevy::prelude::*;

/// Centered modal panel width.
pub(super) const MODAL_WIDTH: f32 = 760.0;

/// Subtitle panel width.
pub(super) const DIALOGUE_WIDTH: f32 = 980.0;

/// Topic menu panel width.
pub(super) const MENU_WIDTH: f32 = 560.0;

/// HUD accent shared with the title and pause menu.
pub(super) const ACCENT: Color = Color::srgb(1.0, 182.0 / 255.0, 66.0 / 255.0);

/// Panel background.
pub(super) const PANEL: Color = Color::srgba(0.025, 0.03, 0.03, 0.92);

/// Modal controls hint color.
pub(super) const HINT: Color = Color::srgb(0.72, 0.74, 0.7);

/// Focused button or topic index for multi-button messages and topic menus.
#[derive(Resource, Default)]
pub(crate) struct OpeningFocus {
    /// Selected button or topic.
    pub(super) selected: usize,
}

/// Stable markers for text nodes updated by the opening UI.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextKind {
    /// Objective HUD text.
    Hud,

    /// Modal heading.
    ModalTitle,

    /// Long-form message content shown under the modal heading.
    ModalBody,

    /// Modal option list.
    ModalOptions,

    /// Modal input hint.
    ModalHint,

    /// Dialogue speaker label.
    DialogueSpeaker,

    /// Dialogue subtitle line.
    DialogueText,

    /// Dialogue advance hint.
    DialogueHint,

    /// Topic menu choices.
    MenuText,

    /// Topic menu input hint.
    MenuHint,
}

/// Stable markers for panels and preview swatches.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelKind {
    /// Centered modal panel.
    Modal,

    /// Bottom subtitle panel.
    Dialogue,

    /// Right side topic menu panel.
    Menu,

    /// Appearance preview panel.
    PreviewRoot,
}

/// Marker for the offscreen preview image displayed in the appearance panel.
#[derive(Component)]
pub(crate) struct PreviewImage;
