//! Console suggestion popup layout, candidate window and row rendering.

use bevy::prelude::*;

use super::super::completion::CompletionPopup;
use super::{
    CONSOLE_FONT_SIZE, CONSOLE_LINE_HEIGHT, ConsoleNodeKind, POPUP_PADDING_X, SUGGESTION_FONT_SIZE,
    set_display,
};

/// Computed suggestion popup text and row geometry for one render pass.
pub(super) struct PopupLayout {
    /// Visible candidate rows joined by newlines.
    pub(super) text: String,

    /// Aligned visible command descriptions joined by newlines.
    pub(super) description_text: String,

    /// Character index where the hinted argument token begins.
    pub(super) anchor: usize,

    /// Total popup content width in monospace character columns.
    pub(super) content_columns: usize,

    /// Character column where the description column begins.
    description_column: usize,

    /// Number of visible candidate rows.
    row_count: usize,

    /// Row index of the selected candidate within the visible window.
    selected_row: Option<usize>,
}

impl PopupLayout {
    /// Builds an empty hidden popup layout.
    fn empty() -> Self {
        Self {
            text: String::new(),
            description_text: String::new(),
            anchor: 0,
            content_columns: 0,
            description_column: 0,
            row_count: 0,
            selected_row: None,
        }
    }
}

/// Builds the visible suggestion window around the selected candidate.
pub(super) fn layout(popup: Option<&CompletionPopup>) -> PopupLayout {
    let Some(popup) = popup else {
        return PopupLayout::empty();
    };
    let total = popup.candidates.len();
    let start = popup
        .window_start
        .min(total.saturating_sub(CompletionPopup::max_rows()));
    let end = (start + CompletionPopup::max_rows()).min(total);
    let rows = popup.candidates.get(start..end).unwrap_or(&[]);
    let selected_row = popup
        .selected
        .checked_sub(start)
        .filter(|row| *row < rows.len());
    let descriptions: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(index, _)| {
            popup
                .descriptions
                .get(start + index)
                .map_or_else(String::new, |text| truncate_description(text, 40))
        })
        .collect();
    let name_columns = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let description_columns = descriptions
        .iter()
        .map(|description| description.chars().count())
        .max()
        .unwrap_or(0);
    let has_description = description_columns > 0;
    let description_column = if has_description { name_columns + 2 } else { 0 };
    let content_columns = if has_description {
        description_column + description_columns
    } else {
        name_columns
    };

    PopupLayout {
        text: rows.join("\n"),
        description_text: if has_description {
            descriptions.join("\n")
        } else {
            String::new()
        },
        anchor: popup.anchor,
        content_columns,
        description_column,
        row_count: rows.len(),
        selected_row,
    }
}

/// Truncates one description to a readable single-line width.
fn truncate_description(text: &str, max_chars: usize) -> String {
    let single: String = text
        .chars()
        .map(|c| if c == '\n' { ' ' } else { c })
        .collect();

    if single.chars().count() <= max_chars {
        return single;
    }

    let mut shortened: String = single.chars().take(max_chars.saturating_sub(3)).collect();
    shortened.push_str("...");

    shortened
}

/// Pixel offset and width applied to the floating suggestion popup.
#[derive(Clone, Copy)]
pub(super) struct PopupGeometry {
    /// Left offset from the console content edge in logical pixels.
    pub(super) left: f32,

    /// Compact popup width fitted to the visible candidate rows.
    pub(super) width: f32,

    /// Left offset of the description column inside the candidate list.
    pub(super) description_left: f32,
}

/// Applies suggestion popup visibility, height and selected-row geometry.
pub(super) fn update_node(
    node: &mut Node,
    kind: ConsoleNodeKind,
    layout: &PopupLayout,
    geometry: PopupGeometry,
) {
    match kind {
        ConsoleNodeKind::SuggestionPopup => {
            update_popup(node, layout.row_count, geometry);
        }
        ConsoleNodeKind::SuggestionList => update_list(node, layout.row_count),
        ConsoleNodeKind::SuggestionHighlight => update_highlight(node, layout),
        ConsoleNodeKind::SuggestionDescription => {
            update_description(node, layout, geometry);
        }
        _ => {}
    }
}

/// Shows and positions the floating popup at the hinted argument column.
fn update_popup(node: &mut Node, rows: usize, geometry: PopupGeometry) {
    set_display(node, rows > 0);

    if rows > 0 {
        node.left = Val::Px(geometry.left);
        node.width = Val::Px(geometry.width);
    }
}

/// Sizes the clipped candidate list for the number of visible rows.
fn update_list(node: &mut Node, row_count: usize) {
    if row_count == 0 {
        set_display(node, false);
        node.height = Val::Px(0.0);

        return;
    }

    set_display(node, true);
    node.height = Val::Px(row_count as f32 * CONSOLE_LINE_HEIGHT);
}

/// Positions the selected-row highlight over the visible candidate window.
fn update_highlight(node: &mut Node, layout: &PopupLayout) {
    let Some(row) = layout.selected_row else {
        set_display(node, false);

        return;
    };

    set_display(node, true);
    node.top = Val::Px(row as f32 * CONSOLE_LINE_HEIGHT);
    node.height = Val::Px(CONSOLE_LINE_HEIGHT);
}

/// Shows and positions the aligned description column inside the popup.
fn update_description(node: &mut Node, layout: &PopupLayout, geometry: PopupGeometry) {
    let visible = layout.row_count > 0 && !layout.description_text.is_empty();

    set_display(node, visible);

    if visible {
        node.left = Val::Px(geometry.description_left);
    }
}

/// Computes the popup left offset from the hinted argument and fitted width.
pub(super) fn geometry(
    layout: &PopupLayout,
    view_start: usize,
    cell_width: f32,
    gutter_width: f32,
) -> PopupGeometry {
    let column = layout.anchor.saturating_sub(view_start) as f32;
    let suggestion_cell = cell_width * SUGGESTION_FONT_SIZE / CONSOLE_FONT_SIZE;
    let width = layout.content_columns as f32 * suggestion_cell + POPUP_PADDING_X * 2.0;

    PopupGeometry {
        left: gutter_width + column * cell_width,
        width,
        description_left: POPUP_PADDING_X + layout.description_column as f32 * suggestion_cell,
    }
}
