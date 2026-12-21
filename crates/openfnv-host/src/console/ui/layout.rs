//! Spawn helpers for console scrollbar and suggestion popup nodes.

use crate::ui::{
    absolute_position, column_flex, full_percent, grow_flex, hidden_display, no_flex_shrink,
    zero_px,
};

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::*;
use crate::menu::HUD_ACCENT;

/// Eight one-pixel directions outlining console glyphs.
pub(super) const OUTLINE_OFFSETS: [Vec2; 8] = [
    Vec2::new(-1.0, 0.0),
    Vec2::new(1.0, 0.0),
    Vec2::new(0.0, -1.0),
    Vec2::new(0.0, 1.0),
    Vec2::new(-1.0, -1.0),
    Vec2::new(1.0, -1.0),
    Vec2::new(-1.0, 1.0),
    Vec2::new(1.0, 1.0),
];

/// Returns one fixed outline offset, falling back to the first direction.
pub(super) fn outline_offset(index: usize) -> Vec2 {
    OUTLINE_OFFSETS
        .get(index)
        .copied()
        .unwrap_or(OUTLINE_OFFSETS[0])
}

/// Spawns the right-edge scrollbar track and its visible thumb.
pub(super) fn spawn_scrollbar(viewport: &mut ChildSpawnerCommands<'_>) {
    viewport
        .spawn((
            Node {
                position_type: absolute_position(),
                right: Val::Px(0.0),
                top: zero_px(),
                bottom: Val::Px(0.0),
                width: Val::Px(SCROLLBAR_HIT_WIDTH),
                display: hidden_display(),
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            ConsoleScrollbarTrack,
            ConsoleNodeKind::ScrollbarTrack,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    right: Val::Px(SCROLLBAR_RIGHT_INSET),
                    width: Val::Px(SCROLLBAR_WIDTH),
                    height: Val::Percent(10.0),
                    display: hidden_display(),
                    ..absolute_node(Val::Px(0.0), Val::Px(0.0))
                },
                BackgroundColor(SCROLLBAR_IDLE),
                ConsoleScrollbarThumb,
                ConsoleNodeKind::ScrollbarThumb,
            ));
        });
}

/// Spawns the suggestion popup stacked directly above the command line.
pub(super) fn spawn_suggestions(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            align_self: AlignSelf::FlexStart,
            max_width: full_percent(),
            flex_direction: column_flex(),
            flex_shrink: no_flex_shrink(),
            row_gap: Val::Px(2.0),
            display: hidden_display(),
            ..Node::default()
        },
        BackgroundColor(POPUP_BACKGROUND),
        ConsoleNodeKind::SuggestionPopup,
    ))
    .with_children(|popup| {
        popup
            .spawn((
                Node {
                    width: full_percent(),
                    height: Val::Px(0.0),
                    overflow: Overflow::clip(),
                    display: hidden_display(),
                    ..Node::default()
                },
                RelativeCursorPosition::default(),
                ConsoleNodeKind::SuggestionList,
                ConsoleSuggestionList,
            ))
            .with_children(|list| {
                list.spawn((
                    suggestion_highlight_node(),
                    BackgroundColor(super::SELECTION_COLOR),
                    ConsoleNodeKind::SuggestionHighlight,
                ));
                list.spawn((
                    console_text(
                        "",
                        SUGGESTION_FONT_SIZE,
                        Color::WHITE,
                        ConsoleTextKind::SuggestionList,
                    ),
                    ConsoleSuggestionText,
                    absolute_node(Val::Px(POPUP_PADDING_X), Val::Px(0.0)),
                ));
                list.spawn((
                    console_text(
                        "",
                        SUGGESTION_FONT_SIZE,
                        SUGGESTION_DESCRIPTION_COLOR,
                        ConsoleTextKind::SuggestionDescription,
                    ),
                    absolute_node(Val::Px(0.0), Val::Px(0.0)),
                    ConsoleNodeKind::SuggestionDescription,
                ));
            });
    });
}

/// Builds the hidden selected-row highlight inside the suggestion list.
fn suggestion_highlight_node() -> Node {
    Node {
        width: full_percent(),
        height: Val::Px(CONSOLE_LINE_HEIGHT),
        display: hidden_display(),
        ..absolute_node(Val::Px(0.0), Val::Px(0.0))
    }
}

/// Expands the floating top border symmetrically around its idle center line.
pub(super) fn update_top_border(nodes: &mut Query<ConsoleNodeQuery>, resize_hovered: bool) {
    let thick = if resize_hovered {
        RESIZE_BORDER_HOVER
    } else {
        RESIZE_BORDER_NORMAL
    };
    let height = Val::Px(thick);
    let top = Val::Px(-(thick - RESIZE_BORDER_NORMAL) * 0.5);

    for mut item in nodes.iter_mut() {
        if !matches!(*item.kind, ConsoleNodeKind::TopBorder) {
            continue;
        }

        if item.node.height != height {
            item.node.height = height;
        }

        if item.node.top != top {
            item.node.top = top;
        }
    }
}

/// Spawns the transparent top-edge resize grab area.
pub(super) fn spawn_resize_handle(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        top_bar_node(-RESIZE_HANDLE_OVERHANG, RESIZE_HANDLE_HEIGHT),
        RelativeCursorPosition::default(),
        ConsoleResizeHandle,
    ));
}

/// Builds an absolute full-width bar anchored to the top edge.
fn top_bar_node(top: f32, height: f32) -> Node {
    Node {
        position_type: absolute_position(),
        left: zero_px(),
        right: Val::Px(0.0),
        top: Val::Px(top),
        height: Val::Px(height),
        ..absolute_node(Val::Px(0.0), Val::Px(0.0))
    }
}

/// Spawns the clipped scrollback viewport with highlights behind the text node.
pub(super) fn spawn_output_viewport(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            width: full_percent(),
            flex_grow: grow_flex(),
            min_height: Val::Px(0.0),
            overflow: Overflow::clip(),
            ..Node::default()
        },
        RelativeCursorPosition::default(),
        ConsoleOutputViewport,
    ))
    .with_children(|viewport| {
        for index in 0..HIGHLIGHT_POOL {
            viewport.spawn((
                hidden_selection_node(),
                BackgroundColor(SELECTION_COLOR),
                ConsoleNodeKind::Highlight { index },
            ));
        }

        for (index, offset) in OUTLINE_OFFSETS.iter().enumerate() {
            viewport.spawn((
                console_text(
                    "",
                    CONSOLE_FONT_SIZE,
                    crate::console::highlight::OUTLINE_COLOR,
                    ConsoleTextKind::OutputShadow,
                ),
                absolute_node(Val::Px(offset.x), Val::Px(offset.y)),
                ConsoleNodeKind::OutputOutline { index },
            ));
        }

        viewport.spawn((
            console_text("", CONSOLE_FONT_SIZE, Color::WHITE, ConsoleTextKind::Output),
            absolute_node(Val::Px(0.0), Val::Px(0.0)),
            ConsoleNodeKind::OutputText,
        ));
        spawn_output_markers(viewport);
        spawn_scrollbar(viewport);
    });
}

/// Spawns pooled circular status markers in the scrollback gutter.
fn spawn_output_markers(viewport: &mut ChildSpawnerCommands<'_>) {
    for row in 0..OUTPUT_MARKER_POOL {
        viewport.spawn((
            Node {
                position_type: absolute_position(),
                left: zero_px(),
                top: zero_px(),
                width: Val::Px(OUTPUT_MARKER_SIZE),
                height: Val::Px(OUTPUT_MARKER_SIZE),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                display: hidden_display(),
                ..Node::default()
            },
            BackgroundColor(Color::NONE),
            ConsoleOutputMarker { row },
        ));
    }
}

/// Spawns the input-row prompt chevron in the left gutter.
fn spawn_input_prompt(row: &mut ChildSpawnerCommands<'_>) {
    for (top, rotation) in [(4.0, -0.65), (9.0, 0.65)] {
        row.spawn((
            Node {
                position_type: absolute_position(),
                left: Val::Px(5.0),
                top: Val::Px(top),
                width: Val::Px(2.0),
                height: Val::Px(8.0),
                border_radius: BorderRadius::all(Val::Px(1.0)),
                ..Node::default()
            },
            UiTransform::from_rotation(Rot2::radians(rotation)),
            BackgroundColor(HUD_ACCENT),
        ));
    }
}

/// Spawns the editable input row with selection highlight, text and caret.
pub(super) fn spawn_input_row(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        full_width_line_node(),
        RelativeCursorPosition::default(),
        ConsoleInputRow,
    ))
    .with_children(|row| {
        spawn_input_prompt(row);
        row.spawn((
            hidden_selection_node(),
            BackgroundColor(SELECTION_COLOR),
            ConsoleNodeKind::InputHighlight,
        ));
        spawn_input_outlines(row);
        row.spawn((
            console_text("", CONSOLE_FONT_SIZE, Color::WHITE, ConsoleTextKind::Input),
            absolute_node(Val::Px(0.0), Val::Px(0.0)),
            ConsoleNodeKind::InputText,
        ))
        .with_children(|input| spawn_input_spans(input, false));
        row.spawn((
            Node {
                width: Val::Px(CURSOR_WIDTH),
                height: Val::Px(CONSOLE_LINE_HEIGHT),
                ..absolute_node(Val::Px(0.0), Val::Px(0.0))
            },
            BackgroundColor(HUD_ACCENT),
            ConsoleNodeKind::Cursor,
        ));
    });
}

/// Spawns outlined copies of the scrolling input text.
fn spawn_input_outlines(row: &mut ChildSpawnerCommands<'_>) {
    for (index, offset) in OUTLINE_OFFSETS.iter().enumerate() {
        row.spawn((
            console_text(
                "",
                CONSOLE_FONT_SIZE,
                crate::console::highlight::OUTLINE_COLOR,
                ConsoleTextKind::Outline,
            ),
            absolute_node(Val::Px(offset.x), Val::Px(offset.y)),
            ConsoleNodeKind::InputOutline { index },
        ))
        .with_children(|input| spawn_input_spans(input, true));
    }
}

/// Spawns pooled colored text spans for one input text layer.
fn spawn_input_spans(input: &mut ChildSpawnerCommands<'_>, outline: bool) {
    let color = if outline {
        crate::console::highlight::OUTLINE_COLOR
    } else {
        Color::WHITE
    };

    for index in 0..INPUT_SPAN_POOL {
        input.spawn((
            TextSpan::new(""),
            TextFont {
                font_size: FontSize::Px(CONSOLE_FONT_SIZE),
                ..TextFont::default()
            },
            TextColor(color),
            LineHeight::Px(CONSOLE_LINE_HEIGHT),
            ConsoleInputSpan { index, outline },
        ));
    }
}

/// Spawns the absolute accent bar that expands symmetrically on hover.
pub(super) fn spawn_top_border(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        top_bar_node(0.0, RESIZE_BORDER_NORMAL),
        BackgroundColor(HUD_ACCENT),
        ConsoleNodeKind::TopBorder,
    ));
}

/// Spawns an off-layout probe used to measure the default monospace advance.
pub(super) fn spawn_metrics_probe(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        console_text(
            "MMMMMMMMMM",
            CONSOLE_FONT_SIZE,
            Color::NONE,
            ConsoleTextKind::Probe,
        ),
        absolute_node(Val::Px(-1000.0), Val::Px(0.0)),
        ConsoleMetricsProbe,
    ));
}
