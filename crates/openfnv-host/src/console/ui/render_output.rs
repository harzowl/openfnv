//! Console scrollback text, highlight and gutter marker rendering.

use bevy::prelude::*;

use super::super::ConsoleState;
use super::super::highlight;
use super::super::output::OutputMarker;
use super::layout;
use super::update::set_text_kind;
use super::{
    CONSOLE_GUTTER_COLUMNS, ConsoleNodeKind, ConsoleOutputMarker, ConsoleRoot,
    ConsoleScrollbarThumb, ConsoleTextKind, OUTPUT_MARKER_SIZE,
};

/// One visible selection highlight rectangle: left, top, width and height.
type HighlightRect = (f32, f32, f32, f32);

/// Query of pooled scrollback status circles disjoint from other node queries.
pub(super) type OutputMarkerQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static ConsoleOutputMarker,
    ),
    (
        Without<ConsoleNodeKind>,
        Without<ConsoleRoot>,
        Without<ConsoleScrollbarThumb>,
    ),
>;

/// Renders visible scrollback text, highlights and gutter status circles.
pub(super) fn render_output(
    console: &ConsoleState,
    cell_width: f32,
    line_height: f32,
    nodes: &mut Query<(&mut Node, &ConsoleNodeKind)>,
    texts: &mut Query<(&mut Text, &ConsoleTextKind)>,
    markers: &mut OutputMarkerQuery<'_, '_>,
) {
    let output_text = console.visible_output_text();
    let visible = console.visible_output_lines().len();
    let start_line = console.output_visible_start();
    let gutter_width = cell_width * CONSOLE_GUTTER_COLUMNS;
    let rects = selected_rects(
        console,
        start_line,
        visible,
        cell_width,
        line_height,
        gutter_width,
    );

    set_text_kind(texts, ConsoleTextKind::Output, &output_text);
    set_text_kind(texts, ConsoleTextKind::OutputShadow, &output_text);
    update_output_nodes(nodes, &rects, gutter_width);
    update_output_markers(
        markers,
        console,
        start_line,
        visible,
        cell_width,
        line_height,
    );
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
                .map(|range| {
                    (
                        gutter_width + range.start as f32 * cell_width,
                        row as f32 * line_height,
                        (range.end - range.start) as f32 * cell_width,
                        line_height,
                    )
                })
        })
        .collect()
}

/// Applies highlight, output text and outline horizontal positions.
fn update_output_nodes(
    nodes: &mut Query<(&mut Node, &ConsoleNodeKind)>,
    rects: &[Option<HighlightRect>],
    gutter_width: f32,
) {
    for (mut node, kind) in nodes.iter_mut() {
        match *kind {
            ConsoleNodeKind::Highlight { index } => {
                update_output_highlight(&mut node, index, rects);
            }
            ConsoleNodeKind::OutputText => node.left = Val::Px(gutter_width),
            ConsoleNodeKind::OutputOutline { index } => {
                let offset = layout::outline_offset(index);
                node.left = Val::Px(gutter_width + offset.x);
                node.top = Val::Px(offset.y);
            }
            _ => {}
        }
    }
}

/// Applies one pooled output selection highlight's geometry.
fn update_output_highlight(node: &mut Node, index: usize, rects: &[Option<HighlightRect>]) {
    let Some(Some((left, top, width, height))) = rects.get(index) else {
        node.display = Display::None;

        return;
    };

    node.display = Display::Flex;
    node.left = Val::Px(*left);
    node.top = Val::Px(*top);
    node.width = Val::Px(*width);
    node.height = Val::Px(*height);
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
    for (mut node, mut background, marker) in markers.iter_mut() {
        if marker.row >= visible {
            node.display = Display::None;

            continue;
        }

        let kind = console.output_marker(start_line + marker.row);
        update_output_marker(
            &mut node,
            &mut background,
            marker.row,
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
