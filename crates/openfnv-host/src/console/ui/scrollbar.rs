//! Console scrollback scrollbar visibility, geometry and hover rendering.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::{
    ConsoleNodeKind, ConsoleOutputMarker, ConsoleScrollbarThumb, ConsoleScrollbarTrack,
    SCROLLBAR_HOVER, SCROLLBAR_IDLE, set_display,
};
use crate::console::{ConsoleState, OutputScrollbar};

/// Updates the right-edge scrollbar visibility, thumb geometry and hover opacity.
pub(super) fn render(
    console: &ConsoleState,
    nodes: &mut Query<(&mut Node, &ConsoleNodeKind)>,
    thumbs: &mut Query<
        &mut BackgroundColor,
        (With<ConsoleScrollbarThumb>, Without<ConsoleOutputMarker>),
    >,
    tracks: &Query<&RelativeCursorPosition, With<ConsoleScrollbarTrack>>,
) {
    let scrollbar = console.output_scrollbar();
    let hovered = scrollbar.is_some() && tracks.iter().any(|cursor| cursor.cursor_over);

    for (mut node, kind) in nodes.iter_mut() {
        match *kind {
            ConsoleNodeKind::ScrollbarTrack => set_display(&mut node, scrollbar.is_some()),
            ConsoleNodeKind::ScrollbarThumb => update_thumb(&mut node, scrollbar),
            _ => {}
        }
    }

    let color = if hovered {
        SCROLLBAR_HOVER
    } else {
        SCROLLBAR_IDLE
    };

    for mut background in thumbs.iter_mut() {
        if background.0 != color {
            background.0 = color;
        }
    }
}

/// Positions the scrollbar thumb from the visible viewport share and position.
fn update_thumb(node: &mut Node, scrollbar: Option<OutputScrollbar>) {
    let Some(scrollbar) = scrollbar else {
        set_display(node, false);

        return;
    };
    let travel = (1.0 - scrollbar.thumb_fraction).max(0.0);

    set_display(node, true);
    node.top = Val::Percent(scrollbar.position_fraction * travel * 100.0);
    node.height = Val::Percent(scrollbar.thumb_fraction * 100.0);
}
