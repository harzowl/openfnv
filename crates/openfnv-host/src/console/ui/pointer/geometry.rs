//! Pointer geometry and click-count helpers for the console interface.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, RelativeCursorPosition};

use crate::console::ConsoleMetrics;
use crate::console::ConsoleState;
use crate::console::ui::CONSOLE_GUTTER_COLUMNS;
use crate::console::ui::params::CursorNodeQuery;

use super::{ClickRecord, ClickState, ConsoleInteraction, DragTarget};

/// Cursor coordinates and node geometry for the hovered console region.
pub(super) struct HoveredView<'a> {
    /// Cursor coordinates normalized within the hovered node.
    pub(super) cursor: &'a RelativeCursorPosition,

    /// Computed geometry of the hovered node.
    pub(super) node: &'a ComputedNode,
}

impl<'a> HoveredView<'a> {
    /// Returns the hovered node and cursor coordinates for one console region.
    pub(super) fn hovered<T: Component>(
        views: &'a Query<CursorNodeQuery, With<T>>,
    ) -> Option<Self> {
        let view = views.iter().next()?;

        view.cursor.cursor_over.then_some(Self {
            cursor: view.cursor,
            node: view.node,
        })
    }
}

/// Counts consecutive clicks on the same region and within the double-click window.
pub(super) fn click_count(
    interaction: &mut ConsoleInteraction,
    target: DragTarget,
    time: &Time,
    position: Option<Vec2>,
) -> u8 {
    let now = time.elapsed_secs();
    let repeat = interaction.last_click.is_some_and(|last| {
        last.target == target
            && now - last.time <= 0.4
            && last
                .position
                .zip(position)
                .is_none_or(|(a, b)| a.distance(b) <= 8.0)
    });
    let count = if repeat {
        interaction
            .last_click
            .map_or(1, |last| (last.count + 1).min(3))
    } else {
        1
    };

    interaction.last_click = Some(ClickRecord {
        target,
        state: ClickState {
            time: now,
            position,
            count,
        },
    });

    count
}

/// Returns whether pointer travel from drag start has exceeded `threshold`.
pub(super) fn drag_exceeded(origin: Option<Vec2>, cursor: Option<Vec2>, threshold: f32) -> bool {
    origin
        .zip(cursor)
        .is_some_and(|(origin, cursor)| origin.distance(cursor) >= threshold)
}

/// Converts normalized cursor coordinates into logical pixels inside a node.
pub(super) fn local_point(cursor: &RelativeCursorPosition, node: &ComputedNode) -> Option<Vec2> {
    let normalized = cursor.normalized?;
    let size = node.size() * node.inverse_scale_factor();

    Some((normalized + Vec2::splat(0.5)) * size)
}

/// Visible output line and character cell selected by one logical point.
pub(super) struct OutputCell {
    /// Absolute visible output line index.
    pub(super) line: usize,

    /// Zero-based character cell offset from the start of the output line.
    pub(super) column: usize,
}

impl OutputCell {
    /// Maps a logical point in the output viewport to a visible line and character cell.
    pub(super) fn from_point(
        console: &ConsoleState,
        local: Vec2,
        metrics: &ConsoleMetrics,
    ) -> Option<Self> {
        let visible = console.visible_output_lines().len();

        if visible == 0 {
            return None;
        }

        let row = ((local.y / metrics.line_height()).floor() as isize)
            .clamp(0, visible.saturating_sub(1) as isize) as usize;
        let line = console.output_visible_start() + row;
        let gutter = metrics.cell_width() * CONSOLE_GUTTER_COLUMNS;
        let column = (((local.x - gutter) / metrics.cell_width()).floor() as isize).max(0) as usize;

        Some(Self { line, column })
    }
}

impl ConsoleState {
    /// Maps a logical point in the input row to a character column.
    pub(super) fn input_column(&self, local: Vec2, metrics: &ConsoleMetrics) -> usize {
        let gutter = metrics.cell_width() * CONSOLE_GUTTER_COLUMNS;
        let boundary = ((local.x - gutter) / metrics.cell_width() + 0.5).floor() as isize;

        if boundary <= 0 {
            self.input_view_start()
        } else {
            self.input_view_start() + boundary as usize
        }
    }
}
