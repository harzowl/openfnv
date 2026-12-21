//! Console scrollback scrollbar visibility, geometry and hover rendering.

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::{
    ConsoleNodeKind, ConsoleNodeQuery, ConsoleOutputMarker, ConsoleScrollbarThumb,
    ConsoleScrollbarTrack, SCROLLBAR_HOVER, SCROLLBAR_IDLE, set_display,
};
use crate::console::{ConsoleState, OutputScrollbar};

/// Filter selecting scrollbar thumb backgrounds outside gutter markers.
#[derive(QueryFilter)]
pub(super) struct ScrollbarThumbFilter {
    /// Restricts updates to the visible scrollbar thumb node.
    thumb: With<ConsoleScrollbarThumb>,

    /// Excludes pooled output gutter marker backgrounds.
    no_marker: Without<ConsoleOutputMarker>,
}

impl ConsoleState {
    /// Updates the right-edge scrollbar visibility, thumb geometry and hover opacity.
    pub(super) fn render_scrollbar(
        &self,
        nodes: &mut Query<ConsoleNodeQuery>,
        thumbs: &mut Query<&mut BackgroundColor, ScrollbarThumbFilter>,
        tracks: &Query<&RelativeCursorPosition, With<ConsoleScrollbarTrack>>,
    ) {
        let scrollbar = self.output_scrollbar();
        let hovered = scrollbar.is_some() && tracks.iter().any(|cursor| cursor.cursor_over);

        for mut item in nodes.iter_mut() {
            match *item.kind {
                ConsoleNodeKind::ScrollbarTrack => {
                    set_display(&mut item.node, scrollbar.is_some());
                }
                ConsoleNodeKind::ScrollbarThumb => update_thumb(&mut item.node, scrollbar),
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
