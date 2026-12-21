//! Console scrollback text, highlight and gutter marker rendering.

use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;

use super::super::ConsoleState;
use super::super::highlight;
use super::super::output::OutputMarker;
use super::layout;
use super::update::set_text_kind;
use super::{
    CONSOLE_GUTTER_COLUMNS, ConsoleNodeKind, ConsoleNodeQuery, ConsoleOutputMarker, ConsoleRoot,
    ConsoleScrollbarThumb, ConsoleTextKind, ConsoleTextQuery, OUTPUT_MARKER_SIZE,
};
use crate::ui::PixelRect;

/// One visible selection highlight rectangle in viewport logical pixels.
struct HighlightRect {
    /// Rectangle placement in viewport coordinates.
    rectangle: PixelRect,
}

impl std::ops::Deref for HighlightRect {
    type Target = PixelRect;

    fn deref(&self) -> &Self::Target {
        &self.rectangle
    }
}

impl std::ops::DerefMut for HighlightRect {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.rectangle
    }
}

/// Mutable node and background queried for one gutter marker.
#[derive(QueryData)]
#[query_data(mutable)]
struct MarkerVisualData {
    /// Marker layout node positioned in the scrollback gutter.
    node: &'static mut UiNode,

    /// Marker colour showing success, failure or hidden state.
    background: &'static mut BackgroundColor,
}

/// Pooled gutter marker node, background and row index queried together.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct OutputMarkerData {
    /// Node and background styling of the marker.
    visuals: MarkerVisualData,

    /// Pool row marker linking the node to one visible output line.
    pub(super) marker: &'static ConsoleOutputMarker,
}

/// Filter excluding console nodes owned by other rendering queries.
#[derive(QueryFilter)]
pub(super) struct OutputMarkerFilter {
    /// Excludes nodes carrying a console geometry role.
    no_kind: Without<ConsoleNodeKind>,

    /// Excludes the console panel root node.
    no_root: Without<ConsoleRoot>,

    /// Excludes the scrollbar thumb background node.
    no_thumb: Without<ConsoleScrollbarThumb>,
}

/// Query of pooled scrollback status circles disjoint from other node queries.
pub(super) type OutputMarkerQuery<'w, 's> = Query<'w, 's, OutputMarkerData, OutputMarkerFilter>;

impl ConsoleState {
    /// Renders visible scrollback text, highlights and gutter status circles.
    pub(super) fn render_output(
        &self,
        cell_width: f32,
        line_height: f32,
        nodes: &mut Query<ConsoleNodeQuery>,
        texts: &mut Query<ConsoleTextQuery>,
        markers: &mut OutputMarkerQuery<'_, '_>,
    ) {
        let output_text = self.visible_output_text();
        let visible = self.visible_output_lines().len();
        let start_line = self.output_visible_start();
        let gutter_width = cell_width * CONSOLE_GUTTER_COLUMNS;
        let rects = selected_rects(
            self,
            start_line,
            visible,
            cell_width,
            line_height,
            gutter_width,
        );

        set_text_kind(texts, ConsoleTextKind::Output, &output_text);
        set_text_kind(texts, ConsoleTextKind::OutputShadow, &output_text);
        update_output_nodes(nodes, &rects, gutter_width);
        update_output_markers(markers, self, start_line, visible, cell_width, line_height);
    }
}

/// Computes visible output selection highlight rectangles.
fn selected_rects(
    console: &ConsoleState,
    start_line: usize,
    visible: usize,
    cell_width: f32,
    line_height: f32,
    gutter_width: f32,
) -> Vec<Option<HighlightRect>> {
    (0..visible)
        .map(|row| {
            console
                .output_selected_range(start_line + row)
                .filter(|range| range.end > range.start)
                .map(|range| HighlightRect {
                    rectangle: PixelRect {
                        left: gutter_width + range.start as f32 * cell_width,
                        top: row as f32 * line_height,
                        width: (range.end - range.start) as f32 * cell_width,
                        height: line_height,
                    },
                })
        })
        .collect()
}

/// Applies highlight, output text and outline horizontal positions.
fn update_output_nodes(
    nodes: &mut Query<ConsoleNodeQuery>,
    rects: &[Option<HighlightRect>],
    gutter_width: f32,
) {
    for mut item in nodes.iter_mut() {
        match *item.kind {
            ConsoleNodeKind::Highlight { index } => {
                update_output_highlight(&mut item.node, index, rects);
            }
            ConsoleNodeKind::OutputText => item.node.left = Val::Px(gutter_width),
            ConsoleNodeKind::OutputOutline { index } => {
                let offset = layout::outline_offset(index);
                item.node.left = Val::Px(gutter_width + offset.x);
                item.node.top = Val::Px(offset.y);
            }
            _ => {}
        }
    }
}

/// Applies one pooled output selection highlight's geometry.
fn update_output_highlight(node: &mut Node, index: usize, rects: &[Option<HighlightRect>]) {
    let Some(Some(rect)) = rects.get(index) else {
        node.display = Display::None;

        return;
    };

    node.display = Display::Flex;
    node.left = Val::Px(rect.left);
    node.top = Val::Px(rect.top);
    node.width = Val::Px(rect.width);
    node.height = Val::Px(rect.height);
}

/// Positions and colors the pooled command-status circles in the gutter.
fn update_output_markers(
    markers: &mut OutputMarkerQuery<'_, '_>,
    console: &ConsoleState,
    start_line: usize,
    visible: usize,
    cell_width: f32,
    line_height: f32,
) {
    for mut item in markers.iter_mut() {
        if item.marker.row >= visible {
            item.visuals.node.display = Display::None;

            continue;
        }

        let kind = console.output_marker(start_line + item.marker.row);
        update_output_marker(
            &mut item.visuals.node,
            &mut item.visuals.background,
            item.marker.row,
            kind,
            cell_width,
            line_height,
        );
    }
}

/// Applies one gutter marker node's visibility, position and color.
fn update_output_marker(
    node: &mut Node,
    background: &mut BackgroundColor,
    row: usize,
    kind: OutputMarker,
    cell_width: f32,
    line_height: f32,
) {
    if kind == OutputMarker::None {
        node.display = Display::None;

        return;
    }

    node.display = Display::Flex;
    node.left = Val::Px((cell_width - OUTPUT_MARKER_SIZE).max(0.0) * 0.5);
    node.top = Val::Px(row as f32 * line_height + (line_height - OUTPUT_MARKER_SIZE) * 0.5);
    background.0 = match kind {
        OutputMarker::Success => highlight::COMMAND_COLOR,
        OutputMarker::Failure => highlight::INVALID_COMMAND_COLOR,
        OutputMarker::None => Color::NONE,
    };
}
