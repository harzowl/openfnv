//! Console overlay layout, rendering and interaction entry points.

mod interact;
mod keys;
mod layout;
mod params;
mod pointer;
mod render_output;
mod scrollbar;
mod suggestions;
mod update;

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::text::{FontSize, LineHeight, TextLayout, TextSpan};
use bevy::ui::RelativeCursorPosition;

use crate::menu::HUD_ACCENT;
use crate::ui::{
    absolute_position, column_flex, full_percent, hidden_display, no_flex_shrink, zero_px,
};

/// Number of highlight rectangles pooled for output selection rendering.
const HIGHLIGHT_POOL: usize = 128;

/// Number of colored text-span children pooled for input syntax highlighting.
const INPUT_SPAN_POOL: usize = 64;

/// Width of the left gutter column in monospace character cells.
pub(crate) const CONSOLE_GUTTER_COLUMNS: f32 = 2.0;

/// Number of pooled scrollback status-circle nodes.
const OUTPUT_MARKER_POOL: usize = 128;

/// Diameter of a scrollback status circle in logical pixels.
pub(crate) const OUTPUT_MARKER_SIZE: f32 = 8.0;

/// Font size of console text in logical pixels.
pub(crate) const CONSOLE_FONT_SIZE: f32 = 16.0;

/// Fixed line height of console text in logical pixels.
pub(crate) const CONSOLE_LINE_HEIGHT: f32 = 20.0;

/// Horizontal padding of the console panel in logical pixels.
const PANEL_PADDING_X: f32 = 16.0;

/// Vertical padding of the console panel in logical pixels.
const PANEL_PADDING_Y: f32 = 8.0;

/// Accent translucent fill used for selected text and suggestion rows.
const SELECTION_COLOR: Color = Color::srgba(0.78, 0.55, 0.12, 0.42);

/// Dark translucent background behind the borderless suggestion popup.
const POPUP_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.78);

/// Font size of suggestion popup candidate rows in logical pixels.
pub(crate) const SUGGESTION_FONT_SIZE: f32 = CONSOLE_FONT_SIZE;

/// Dimmer color for suggestion popup command descriptions.
pub(crate) const SUGGESTION_DESCRIPTION_COLOR: Color = Color::srgba(0.78, 0.78, 0.78, 0.88);

/// Muted color for disabled argument type hints in the suggestion popup.
pub(crate) const SUGGESTION_DISABLED_COLOR: Color = Color::srgba(0.56, 0.56, 0.56, 0.82);

/// Horizontal text inset inside the suggestion popup in logical pixels.
pub(super) const POPUP_PADDING_X: f32 = 8.0;

/// Top accent border thickness in logical pixels when not hovered.
pub(crate) const RESIZE_BORDER_NORMAL: f32 = 2.0;

/// Top accent border thickness in logical pixels while the resize edge is hovered.
pub(crate) const RESIZE_BORDER_HOVER: f32 = 6.0;

/// Hitbox height of the top-edge resize handle in logical pixels.
const RESIZE_HANDLE_HEIGHT: f32 = 18.0;

/// Portion of the resize handle extending above the console panel.
const RESIZE_HANDLE_OVERHANG: f32 = 4.0;

/// Width of the scrollbar hover and drag hit area in logical pixels.
const SCROLLBAR_HIT_WIDTH: f32 = 14.0;

/// Visible width of the scrollbar thumb in logical pixels.
const SCROLLBAR_WIDTH: f32 = 6.0;

/// Right inset of the scrollbar thumb inside its hit area.
const SCROLLBAR_RIGHT_INSET: f32 = 4.0;

/// Scrollbar thumb color when the pointer is outside the scrollbar.
pub(crate) const SCROLLBAR_IDLE: Color = Color::srgba(0.86, 0.86, 0.86, 0.24);

/// Scrollbar thumb color when the pointer is over the scrollbar.
pub(crate) const SCROLLBAR_HOVER: Color = Color::srgba(0.86, 0.86, 0.86, 0.62);

/// Semi-transparent dark console panel background.
const PANEL_BACKGROUND: Color = Color::srgba(0.02, 0.02, 0.02, 0.84);

/// Width of the caret rectangle in logical pixels.
pub(crate) const CURSOR_WIDTH: f32 = 2.0;

/// Root of the bottom-anchored console panel.
#[derive(Component)]
pub(crate) struct ConsoleRoot;

/// Top-edge drag area used to resize the console.
#[derive(Component)]
pub(crate) struct ConsoleResizeHandle;

/// Suggestion candidate list area with pointer-hover coordinates.
#[derive(Component)]
pub(crate) struct ConsoleSuggestionList;

/// Text node rendering candidate rows in the suggestion popup.
#[derive(Component)]
pub(crate) struct ConsoleSuggestionText;

/// One pooled circular success/failure marker in the scrollback gutter.
#[derive(Component)]
pub(crate) struct ConsoleOutputMarker {
    /// Fixed pool row index from the top of the visible viewport.
    pub(crate) row: usize,
}

/// Invisible right-edge scrollbar hit area and hover target.
#[derive(Component)]
pub(crate) struct ConsoleScrollbarTrack;

/// Visible scrollbar thumb inside the output viewport.
#[derive(Component)]
pub(crate) struct ConsoleScrollbarThumb;

/// Clipped viewport containing visible scrollback lines.
#[derive(Component)]
pub(crate) struct ConsoleOutputViewport;

/// Row containing the editable input line and caret.
#[derive(Component)]
pub(crate) struct ConsoleInputRow;

/// Hidden text probe used to measure the monospace cell advance.
#[derive(Component)]
pub(crate) struct ConsoleMetricsProbe;

/// Pooled colored text span inside the input text root.
#[derive(Component)]
pub(crate) struct ConsoleInputSpan {
    /// Fixed pool slot filled from left to right.
    pub(crate) index: usize,

    /// Whether this span belongs to an outline layer behind the main text.
    pub(crate) outline: bool,
}

/// Kind of text node updated by the console render system.
#[derive(Component, Clone, Copy)]
pub(crate) enum ConsoleTextKind {
    /// Visible scrollback text.
    Output,

    /// Editable input text.
    Input,

    /// Candidate rows listed in the suggestion popup.
    SuggestionList,

    /// Command descriptions aligned in the popup's second column.
    SuggestionDescription,

    /// Outline copies behind scrollback output text.
    OutputShadow,

    /// Root text entity for one input outline layer.
    Outline,

    /// Measurement probe that never renders visible text.
    Probe,
}

/// Kind of layout node whose geometry is updated by the console render system.
#[derive(Component, Clone, Copy)]
pub(crate) enum ConsoleNodeKind {
    /// One pooled output selection rectangle.
    Highlight {
        /// Pool slot filled from top to bottom.
        index: usize,
    },

    /// Input selection highlight rectangle.
    InputHighlight,

    /// Input text node shifted by horizontal scrollback.
    InputText,

    /// Accent caret positioned on a cell boundary.
    Cursor,

    /// Suggestion popup container above the command line.
    SuggestionPopup,

    /// Clipped candidate list area inside the suggestion popup.
    SuggestionList,

    /// Highlight rectangle over the selected suggestion row.
    SuggestionHighlight,

    /// Command description text column inside the suggestion popup.
    SuggestionDescription,

    /// Right-edge scrollbar track and hover area.
    ScrollbarTrack,

    /// Scrollbar thumb showing the visible scrollback position.
    ScrollbarThumb,

    /// Floating accent border centered on the panel's top edge.
    TopBorder,

    /// One outlined copy of the horizontally scrolling input text.
    InputOutline {
        /// Index into the fixed outline offset list.
        index: usize,
    },

    /// Main scrollback output text shifted right by the gutter.
    OutputText,

    /// One outlined copy of the scrollback output text.
    OutputOutline {
        /// Index into the fixed outline offset list.
        index: usize,
    },
}

/// Mutable console node paired with the role that selects its geometry updates.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct ConsoleNodeQuery {
    /// Layout node whose position, size or display state is updated.
    pub(super) node: &'static mut Node,

    /// Console role determining which geometry updates apply.
    pub(super) kind: &'static ConsoleNodeKind,
}

/// Mutable text payload queried for one console entity.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct ConsoleTextPayload {
    /// Text payload displayed by the console entity.
    text: &'static mut Text,
}

/// Mutable console text paired with the role that selects its content.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct ConsoleTextQuery {
    /// Text role matched against the requested content update.
    pub(super) kind: &'static ConsoleTextKind,

    /// Text payload receiving the selected content.
    pub(super) payload: ConsoleTextPayload,
}

/// Mutable span content and colour queried for one pooled input layer.
#[derive(QueryData)]
#[query_data(mutable)]
struct InputSpanVisuals {
    /// Text span content displayed by this pooled input layer.
    span: &'static mut TextSpan,

    /// Syntax-highlight colour applied to the span.
    color: &'static mut TextColor,
}

/// Mutable input text span paired with its colour and pool slot marker.
#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct ConsoleInputSpanQuery {
    /// Span content and colour of the pooled input layer.
    visuals: InputSpanVisuals,

    /// Pool slot marker recording the span index and outline layer.
    pub(super) marker: &'static ConsoleInputSpan,
}

/// Measured monospace metrics shared by pointer mapping and rendering.
#[derive(Resource, Debug, Clone, Copy)]
pub(crate) struct ConsoleMetrics {
    /// Advance width of one monospace character in logical pixels.
    cell_width: f32,

    /// Fixed console line height in logical pixels.
    line_height: f32,
}

impl Default for ConsoleMetrics {
    fn default() -> Self {
        Self {
            cell_width: CONSOLE_FONT_SIZE * 0.6,
            line_height: CONSOLE_LINE_HEIGHT,
        }
    }
}

impl ConsoleMetrics {
    /// Returns the logical advance width of one character cell.
    pub(crate) const fn cell_width(&self) -> f32 {
        self.cell_width
    }

    /// Returns the logical height of one console line.
    pub(crate) const fn line_height(&self) -> f32 {
        self.line_height
    }

    /// Updates the measured cell width when the probe reports a positive advance.
    fn observe_probe(&mut self, probe_size: Vec2) {
        let width = probe_size.x / 10.0;

        if width.is_finite() && width > 0.0 {
            self.cell_width = width;
        }
    }
}

/// Spawns the hidden console overlay with output, input, hint and resize nodes.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: absolute_position(),
                left: zero_px(),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: full_percent(),
                height: Val::Percent(openfnv_ui::console::ConsoleState::default_height() * 100.0),
                flex_direction: column_flex(),
                row_gap: Val::Px(2.0),
                padding: UiRect::axes(Val::Px(PANEL_PADDING_X), Val::Px(PANEL_PADDING_Y)),
                border: UiRect::top(Val::Px(RESIZE_BORDER_NORMAL)),
                display: hidden_display(),
                ..Node::default()
            },
            BorderColor::all(HUD_ACCENT),
            BackgroundColor(PANEL_BACKGROUND),
            Visibility::Hidden,
            RelativeCursorPosition::default(),
            ConsoleRoot,
        ))
        .with_children(|root| {
            layout::spawn_resize_handle(root);
            layout::spawn_output_viewport(root);
            layout::spawn_suggestions(root);
            layout::spawn_input_row(root);
            layout::spawn_metrics_probe(root);
            layout::spawn_top_border(root);
        });
}

/// Builds a console text bundle with the fixed line metrics.
fn console_text(content: &str, size: f32, color: Color, kind: ConsoleTextKind) -> impl Bundle {
    (
        Text::new(content),
        TextFont {
            font_size: FontSize::Px(size),
            ..TextFont::default()
        },
        TextColor(color),
        TextLayout::no_wrap(),
        LineHeight::Px(CONSOLE_LINE_HEIGHT),
        kind,
    )
}

/// Builds an absolutely positioned node at the given logical coordinates.
fn absolute_node(left: Val, top: Val) -> Node {
    crate::ui::absolute_node(left, top)
}

/// Builds a hidden zero-size selection highlight node.
fn hidden_selection_node() -> Node {
    Node {
        width: Val::Px(0.0),
        height: Val::Px(0.0),
        display: hidden_display(),
        ..absolute_node(Val::Px(0.0), Val::Px(0.0))
    }
}

/// Builds a full-width fixed-height row clipped to its bounds.
fn full_width_line_node() -> Node {
    Node {
        width: full_percent(),
        height: Val::Px(CONSOLE_LINE_HEIGHT),
        flex_shrink: no_flex_shrink(),
        overflow: Overflow::clip(),
        ..Node::default()
    }
}

pub(crate) use interact::interact;
pub(crate) use update::update;

/// Applies a flex or hidden display state when it changes.
pub(super) fn set_display(node: &mut Node, visible: bool) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };

    if node.display != display {
        node.display = display;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestion_selection_fills_dark_popup_without_outer_padding() {
        let mut app = crate::tests::app();
        app.update();
        crate::tests::press_key(&mut app, KeyCode::Backquote);
        app.world_mut()
            .resource_mut::<crate::console::ConsoleState>()
            .insert_input("seta");
        crate::tests::advance(&mut app, 1.0 / 60.0);

        let mut popup_padding = None;
        let mut highlight = None;
        let mut background = None;
        let mut query = app
            .world_mut()
            .query::<(&Node, &ConsoleNodeKind, Option<&BackgroundColor>)>();

        for (node, kind, bg) in query.iter(app.world()) {
            match kind {
                ConsoleNodeKind::SuggestionPopup => {
                    popup_padding = Some(node.padding);
                    background = bg.map(|color| color.0);
                }
                ConsoleNodeKind::SuggestionHighlight => {
                    highlight = Some((node.left, node.width));
                }
                _ => {}
            }
        }

        assert_eq!(popup_padding, Some(UiRect::DEFAULT));
        assert_eq!(highlight, Some((Val::Px(0.0), Val::Percent(100.0))));

        let background = background.expect("popup background").to_srgba();

        assert!(
            background.red < 0.05
                && background.green < 0.05
                && background.blue < 0.05
                && background.alpha > 0.5,
            "{background:?}"
        );
    }
}
