//! System parameters shared by console interaction systems.

use bevy::clipboard::Clipboard;
use bevy::ecs::{message::MessageReader, query::QueryData, system::SystemParam};
use bevy::input::ButtonInput;
use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseButton};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, RelativeCursorPosition};
use bevy::window::{PrimaryWindow, Window};

use crate::console::ConsoleMetrics;
use crate::console::ui::{
    ConsoleInputRow, ConsoleOutputViewport, ConsoleResizeHandle, ConsoleRoot,
    ConsoleScrollbarTrack, ConsoleSuggestionList,
};
use crate::menu::StartMenu;

/// Cursor coordinates and computed geometry for one console pointer target.
#[derive(QueryData)]
pub(crate) struct CursorNodeQuery {
    /// Cursor position normalized within the node's bounds.
    pub(crate) cursor: &'static RelativeCursorPosition,

    /// Computed node size and scale used to convert cursor coordinates.
    pub(crate) node: &'static ComputedNode,
}

/// Input resources shared by console interaction and pointer mapping.
#[derive(SystemParam)]
pub(crate) struct ConsoleInputResources<'w, 's> {
    /// Frame keyboard state.
    pub(crate) keys: Res<'w, ButtonInput<KeyCode>>,

    /// Frame mouse button state.
    pub(crate) mouse: Res<'w, ButtonInput<MouseButton>>,

    /// Frame wheel delta accumulated by input.
    pub(crate) scroll: Res<'w, AccumulatedMouseScroll>,

    /// Frame time used for click timing.
    pub(crate) time: Res<'w, Time>,

    /// Pause menu state blocking the console toggle.
    pub(crate) menu: Option<Res<'w, StartMenu>>,

    /// Raw keyboard text messages for printable input.
    pub(crate) keyboard: MessageReader<'w, 's, KeyboardInput>,

    /// Optional OS clipboard resource.
    pub(crate) clipboard: Option<ResMut<'w, Clipboard>>,

    /// Measured monospace metrics used for pointer mapping.
    pub(crate) metrics: Res<'w, ConsoleMetrics>,
}

/// UI queries read by console pointer and click handling.
#[derive(SystemParam)]
pub(crate) struct ConsoleInputQueries<'w, 's> {
    /// Primary window cursor position and height.
    pub(crate) windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,

    /// Top resize grab area.
    pub(crate) handles: Query<'w, 's, &'static RelativeCursorPosition, With<ConsoleResizeHandle>>,

    /// Scrollback viewport node and cursor coordinates.
    pub(crate) output_views: Query<'w, 's, CursorNodeQuery, With<ConsoleOutputViewport>>,

    /// Input row node and cursor coordinates.
    pub(crate) input_rows: Query<'w, 's, CursorNodeQuery, With<ConsoleInputRow>>,

    /// Console root cursor coordinates for wheel scrolling.
    pub(crate) roots: Query<'w, 's, &'static RelativeCursorPosition, With<ConsoleRoot>>,

    /// Scrollbar track hit area and hover coordinates.
    pub(crate) scrollbar_tracks: Query<'w, 's, CursorNodeQuery, With<ConsoleScrollbarTrack>>,

    /// Suggestion popup candidate rows for hover, click and wheel input.
    pub(crate) suggestion_lists: Query<'w, 's, CursorNodeQuery, With<ConsoleSuggestionList>>,
}

/// Input resources and UI queries read by the console interaction system.
#[derive(SystemParam)]
pub(crate) struct ConsoleInput<'w, 's> {
    /// Keyboard, mouse, time and clipboard resources.
    pub(crate) resources: ConsoleInputResources<'w, 's>,

    /// UI queries used for pointer targeting and scrolling.
    pub(crate) queries: ConsoleInputQueries<'w, 's>,
}

impl<'w, 's> std::ops::Deref for ConsoleInput<'w, 's> {
    type Target = ConsoleInputResources<'w, 's>;

    fn deref(&self) -> &Self::Target {
        &self.resources
    }
}

impl<'w, 's> std::ops::DerefMut for ConsoleInput<'w, 's> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.resources
    }
}
