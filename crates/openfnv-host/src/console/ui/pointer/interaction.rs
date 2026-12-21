//! Transient console pointer drag, resize and click state.

use bevy::math::Vec2;

use super::{ClickRecord, DragTarget};

/// Transient pointer state for resizing and text selection drags.
#[derive(Default)]
pub(crate) struct ConsoleInteraction {
    /// Whether the top border is currently being dragged.
    pub(super) resizing: bool,

    /// Whether the scrollbar thumb is currently being dragged.
    pub(super) scrollbar_drag: bool,

    /// Text region currently being dragged, if any.
    pub(super) drag: Option<DragTarget>,

    /// Window pointer position where a text drag started.
    pub(super) drag_origin: Option<Vec2>,

    /// Last click for double/triple-click detection.
    pub(super) last_click: Option<ClickRecord>,
}

impl ConsoleInteraction {
    /// Clears active drag, resize and click state after the console closes.
    pub(crate) fn reset(&mut self) {
        self.resizing = false;
        self.scrollbar_drag = false;
        self.drag = None;
        self.drag_origin = None;
        self.last_click = None;
    }
}
