//! Console visibility, text and selection-highlight rendering.

use bevy::ecs::query::QueryFilter;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use bevy::ui::{ComputedNode, RelativeCursorPosition};

use super::layout;
use super::render_output::OutputMarkerQuery;
use super::scrollbar;
use super::suggestions;
use crate::console::ConsoleState;
use crate::console::highlight;
use crate::console::ui::{
    CONSOLE_GUTTER_COLUMNS, CURSOR_WIDTH, ConsoleInputRow, ConsoleInputSpanQuery, ConsoleMetrics,
    ConsoleMetricsProbe, ConsoleNodeKind, ConsoleNodeQuery, ConsoleOutputViewport,
    ConsoleResizeHandle, ConsoleRoot, ConsoleScrollbarTrack, ConsoleTextKind, ConsoleTextQuery,
};
use crate::ui::{NodeVisibilityQuery, set_visibility};

/// Cached values from the previous console render pass.
pub(crate) struct RenderedConsole {
    /// Last applied open state.
    open: Option<bool>,

    /// Last rendered output revision.
    output_revision: Option<u64>,

    /// Last rendered input revision.
    input_revision: Option<u64>,

    /// Last rendered popup-only revision.
    popup_revision: Option<u64>,

    /// Last measured character advance used for selection geometry.
    cell_width: f32,
}

impl Default for RenderedConsole {
    fn default() -> Self {
        Self {
            open: None,
            output_revision: None,
            input_revision: None,
            popup_revision: None,
            cell_width: 0.0,
        }
    }
}

/// Queries used by the console render system.
#[derive(SystemParam)]
pub(crate) struct ConsoleRenderQueries<'w, 's> {
    /// Console root node and visibility.
    roots: RootQuery<'w, 's>,

    /// Highlight, input text and caret layout nodes.
    nodes: Query<'w, 's, ConsoleNodeQuery>,

    /// Output, input, hint and probe text nodes.
    texts: Query<'w, 's, ConsoleTextQuery>,

    /// Hidden monospace measurement probe.
    probe: Query<'w, 's, &'static TextLayoutInfo, With<ConsoleMetricsProbe>>,

    /// Output viewport geometry.
    output_views: Query<'w, 's, &'static ComputedNode, With<ConsoleOutputViewport>>,

    /// Input row geometry.
    input_rows: Query<'w, 's, &'static ComputedNode, With<ConsoleInputRow>>,

    /// Top-edge resize hover state.
    resize_handles: Query<'w, 's, &'static RelativeCursorPosition, With<ConsoleResizeHandle>>,

    /// Right-edge scrollbar hover state.
    scrollbar_tracks: Query<'w, 's, &'static RelativeCursorPosition, With<ConsoleScrollbarTrack>>,

    /// Scrollbar thumb background updated for hover opacity.
    scrollbar_thumbs: Query<'w, 's, &'static mut BackgroundColor, scrollbar::ScrollbarThumbFilter>,

    /// Pooled scrollback status markers in the gutter.
    output_markers: OutputMarkerQuery<'w, 's>,

    /// Colored input text spans for syntax highlighting.
    input_spans: Query<'w, 's, ConsoleInputSpanQuery>,

    /// Text color of the candidate row list.
    suggestion_colors: Query<'w, 's, &'static mut TextColor, suggestions::SuggestionColorFilter>,
}

/// Updates console geometry, visible text, caret, hints and selection highlights.
pub(crate) fn update(
    mut console: ResMut<ConsoleState>,
    mut metrics: ResMut<ConsoleMetrics>,
    mut queries: ConsoleRenderQueries<'_, '_>,
    mut rendered: Local<RenderedConsole>,
) {
    let open = console.is_open();

    if rendered.open != Some(open) {
        for mut item in &mut queries.roots {
            set_visibility(open, &mut item.node, &mut item.visibility);
        }

        rendered.open = Some(open);
    }

    if !open {
        return;
    }

    let resize_hovered = queries
        .resize_handles
        .iter()
        .any(|cursor| cursor.cursor_over);

    update_root_layout(&console, &mut queries.roots);
    layout::update_top_border(&mut queries.nodes, resize_hovered);

    let cell_width = observe_metrics(&queries.probe, &mut metrics);
    let line_height = metrics.line_height();
    sync_layout(&mut console, cell_width, line_height, &queries);
    console.render_scrollbar(
        &mut queries.nodes,
        &mut queries.scrollbar_thumbs,
        &queries.scrollbar_tracks,
    );
    render_dirty(
        &console,
        &mut queries,
        &mut rendered,
        cell_width,
        line_height,
    );
    rendered.cell_width = cell_width;
}

/// Renders output and input nodes whose cached revisions are stale.
fn render_dirty(
    console: &ConsoleState,
    queries: &mut ConsoleRenderQueries<'_, '_>,
    rendered: &mut RenderedConsole,
    cell_width: f32,
    line_height: f32,
) {
    let mut force = rendered.cell_width != cell_width;
    let output_revision = console.lines_revision();
    let input_revision = console.input_revision();
    let popup_revision = console.popup_revision();

    if force || rendered.output_revision != Some(output_revision) {
        console.render_output(
            cell_width,
            line_height,
            &mut queries.nodes,
            &mut queries.texts,
            &mut queries.output_markers,
        );
        rendered.output_revision = Some(output_revision);
        force = true;
    }

    if force
        || rendered.input_revision != Some(input_revision)
        || rendered.popup_revision != Some(popup_revision)
    {
        render_input(
            &mut queries.nodes,
            &mut queries.texts,
            &mut queries.input_spans,
            &mut queries.suggestion_colors,
            console,
            cell_width,
            line_height,
        );
        rendered.input_revision = Some(input_revision);
        rendered.popup_revision = Some(popup_revision);
    }
}

/// Filter selecting the console root node outside the layout-node query.
#[derive(QueryFilter)]
struct ConsoleRootFilter {
    /// Restricts updates to the console panel root node.
    root: With<ConsoleRoot>,

    /// Excludes nodes carrying a console geometry role.
    no_kind: Without<ConsoleNodeKind>,
}

/// Query selecting console root nodes outside the layout-node query.
type RootQuery<'w, 's> = Query<'w, 's, NodeVisibilityQuery, ConsoleRootFilter>;

/// Applies the resizable height fraction without disturbing border layout.
fn update_root_layout(console: &ConsoleState, roots: &mut RootQuery<'_, '_>) {
    let height = Val::Percent(console.height_fraction() * 100.0);

    for mut item in roots.iter_mut() {
        if item.node.height != height {
            item.node.height = height;
        }
    }
}

/// Measures the default monospace advance from the hidden text probe.
fn observe_metrics(
    probe: &Query<&TextLayoutInfo, With<ConsoleMetricsProbe>>,
    metrics: &mut ConsoleMetrics,
) -> f32 {
    if let Some(info) = probe.iter().next() {
        let scale = info.scale_factor.max(f32::EPSILON);
        metrics.observe_probe(info.size / scale);
    }

    metrics.cell_width()
}

/// Reports viewport sizes back to the console model for scrolling and horizontal clipping.
fn sync_layout(
    console: &mut ConsoleState,
    cell_width: f32,
    line_height: f32,
    queries: &ConsoleRenderQueries<'_, '_>,
) {
    if let Some(node) = queries.output_views.iter().next() {
        let height = node.size().y * node.inverse_scale_factor();

        if height > 0.0 {
            let rows = ((height / line_height).floor() as usize).max(1);
            console.set_visible_output_rows(rows);
        }
    }

    if let Some(node) = queries.input_rows.iter().next() {
        let width = node.size().x * node.inverse_scale_factor();

        if width > 0.0 && cell_width > 0.0 {
            let columns = ((width / cell_width).floor() as usize).max(1);
            console.set_input_view_columns(columns);
        }
    }
}

/// Renders input text, selection highlight, caret position and hint text.
fn render_input(
    nodes: &mut Query<ConsoleNodeQuery>,
    texts: &mut Query<ConsoleTextQuery>,
    spans: &mut Query<ConsoleInputSpanQuery>,
    suggestion_colors: &mut Query<&mut TextColor, suggestions::SuggestionColorFilter>,
    console: &ConsoleState,
    cell_width: f32,
    line_height: f32,
) {
    let view_start = console.input_view_start() as f32;
    let cursor = console.input_cursor() as f32;
    let selection = console.input_selection();
    let gutter_width = cell_width * CONSOLE_GUTTER_COLUMNS;
    let highlighted = highlight::InputSpans::parse(console.input());

    update_input_spans(spans, &highlighted);
    suggestions::render(
        nodes,
        texts,
        suggestion_colors,
        console,
        cell_width,
        gutter_width,
    );

    let geometry = InputGeometry {
        view_start,
        cursor,
        selection,
        cell_width,
        line_height,
        gutter_width,
    };
    update_input_nodes(nodes, &geometry);
}

/// Applies input geometry to the console nodes that display the editable row.
fn update_input_nodes(nodes: &mut Query<ConsoleNodeQuery>, geometry: &InputGeometry) {
    for mut item in nodes.iter_mut() {
        match *item.kind {
            ConsoleNodeKind::SuggestionPopup
            | ConsoleNodeKind::SuggestionList
            | ConsoleNodeKind::SuggestionHighlight
            | ConsoleNodeKind::SuggestionDescription => {}
            ConsoleNodeKind::Highlight { .. }
            | ConsoleNodeKind::InputHighlight
            | ConsoleNodeKind::InputText
            | ConsoleNodeKind::InputOutline { .. }
            | ConsoleNodeKind::Cursor => {
                update_input_node(&mut item.node, *item.kind, geometry.clone())
            }
            ConsoleNodeKind::OutputText
            | ConsoleNodeKind::OutputOutline { .. }
            | ConsoleNodeKind::ScrollbarTrack
            | ConsoleNodeKind::ScrollbarThumb
            | ConsoleNodeKind::TopBorder => {}
        }
    }
}

/// Writes colored input spans into the pooled text-span children.
fn update_input_spans(
    spans: &mut Query<ConsoleInputSpanQuery>,
    highlighted: &[highlight::InputSpan],
) {
    for mut item in spans.iter_mut() {
        if let Some(entry) = highlighted.get(item.marker.index) {
            if item.visuals.span.0 != entry.text {
                item.visuals.span.0 = entry.text.clone();
            }

            let target = if item.marker.outline {
                highlight::OUTLINE_COLOR
            } else {
                entry.color
            };

            if item.visuals.color.0 != target {
                item.visuals.color.0 = target;
            }
        } else if !item.visuals.span.0.is_empty() {
            item.visuals.span.0.clear();
        }
    }
}

/// Input geometry values applied to one console node.
#[derive(Clone)]
struct InputGeometry {
    /// First visible input character column as a float.
    view_start: f32,

    /// Caret character column as a float.
    cursor: f32,

    /// Selected character range in the full input line.
    selection: Option<std::ops::Range<usize>>,

    /// Measured character advance in logical pixels.
    cell_width: f32,

    /// Fixed line height in logical pixels.
    line_height: f32,

    /// Width of the left prompt/status gutter in logical pixels.
    gutter_width: f32,
}

/// Applies text or caret geometry to one node based on its console role.
fn update_input_node(node: &mut Node, kind: ConsoleNodeKind, geometry: InputGeometry) {
    match kind {
        ConsoleNodeKind::InputText => {
            node.left = Val::Px(geometry.gutter_width - geometry.view_start * geometry.cell_width);
        }
        ConsoleNodeKind::InputOutline { index } => {
            let offset = layout::outline_offset(index);
            node.left = Val::Px(
                geometry.gutter_width + offset.x - geometry.view_start * geometry.cell_width,
            );
            node.top = Val::Px(offset.y);
        }
        ConsoleNodeKind::InputHighlight => {
            update_input_highlight(node, &geometry);
        }
        ConsoleNodeKind::Cursor => {
            node.display = Display::Flex;
            node.left = Val::Px(
                geometry.gutter_width
                    + (geometry.cursor - geometry.view_start) * geometry.cell_width,
            );
            node.top = Val::Px(0.0);
            node.width = Val::Px(CURSOR_WIDTH);
            node.height = Val::Px(geometry.line_height);
        }
        ConsoleNodeKind::Highlight { .. }
        | ConsoleNodeKind::SuggestionPopup
        | ConsoleNodeKind::SuggestionList
        | ConsoleNodeKind::SuggestionHighlight
        | ConsoleNodeKind::SuggestionDescription
        | ConsoleNodeKind::OutputText
        | ConsoleNodeKind::OutputOutline { .. }
        | ConsoleNodeKind::ScrollbarTrack
        | ConsoleNodeKind::ScrollbarThumb
        | ConsoleNodeKind::TopBorder => {}
    }
}

/// Shows or hides the input selection highlight for the active selection range.
fn update_input_highlight(node: &mut Node, geometry: &InputGeometry) {
    let Some(range) = geometry
        .selection
        .as_ref()
        .filter(|range| range.end > range.start)
    else {
        if node.display != Display::None {
            node.display = Display::None;
        }

        return;
    };

    node.display = Display::Flex;
    node.left = Val::Px(
        geometry.gutter_width + (range.start as f32 - geometry.view_start) * geometry.cell_width,
    );
    node.top = Val::Px(0.0);
    node.width = Val::Px((range.end - range.start) as f32 * geometry.cell_width);
    node.height = Val::Px(geometry.line_height);
}

/// Writes one console text role only when its displayed string changed.
pub(super) fn set_text_kind(
    texts: &mut Query<ConsoleTextQuery>,
    target: ConsoleTextKind,
    value: &str,
) {
    for mut item in texts.iter_mut() {
        if console_text_matches(*item.kind, target) && item.payload.text.0 != value {
            item.payload.text.0 = value.to_string();
        }
    }
}

/// Compares text roles without requiring a public equality bound on the enum.
fn console_text_matches(kind: ConsoleTextKind, target: ConsoleTextKind) -> bool {
    std::mem::discriminant(&kind) == std::mem::discriminant(&target)
}
