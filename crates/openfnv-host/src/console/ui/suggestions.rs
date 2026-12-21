//! Console suggestion popup layout, candidate window and row rendering.

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;

use super::super::completion::CompletionPopup;
use super::{
    CONSOLE_FONT_SIZE, CONSOLE_LINE_HEIGHT, ConsoleInputSpan, ConsoleNodeKind, ConsoleNodeQuery,
    ConsoleSuggestionText, ConsoleTextKind, ConsoleTextQuery, POPUP_PADDING_X,
    SUGGESTION_DISABLED_COLOR, SUGGESTION_FONT_SIZE, set_display,
};
use crate::console::ConsoleState;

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

    /// Whether every visible row is a disabled type hint.
    pub(super) disabled: bool,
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
            disabled: false,
        }
    }
}

impl PopupLayout {
    /// Builds the visible suggestion window around the selected candidate.
    pub(super) fn layout(popup: Option<&CompletionPopup>) -> Self {
        let Some(popup) = popup else {
            return Self::empty();
        };
        let total = popup.candidates.len();
        let start = popup
            .window_start
            .min(total.saturating_sub(CompletionPopup::max_rows()));
        let end = (start + CompletionPopup::max_rows()).min(total);
        let rows = popup.candidates.get(start..end).unwrap_or(&[]);
        let selected_row = popup.selected.checked_sub(start).filter(|row| {
            *row < rows.len() && popup.selectable.get(start + *row).copied().unwrap_or(false)
        });
        let disabled = !rows.is_empty()
            && (start..end).all(|index| popup.selectable.get(index) == Some(&false));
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

        Self {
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
            disabled,
        }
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

/// Filter selecting suggestion-popup text colours outside input spans.
#[derive(QueryFilter)]
pub(super) struct SuggestionColorFilter {
    /// Restricts updates to suggestion popup text nodes.
    suggestion: With<ConsoleSuggestionText>,

    /// Excludes pooled input syntax-highlight spans.
    no_input_span: Without<ConsoleInputSpan>,
}

/// Renders hint text, muted state and popup geometry for the current input.
pub(super) fn render(
    nodes: &mut Query<ConsoleNodeQuery>,
    texts: &mut Query<ConsoleTextQuery>,
    colors: &mut Query<&mut TextColor, SuggestionColorFilter>,
    console: &ConsoleState,
    cell_width: f32,
    gutter_width: f32,
) {
    let popup = PopupLayout::layout(console.completion_popup().as_ref());
    let geometry = popup.geometry(console.input_view_start(), cell_width, gutter_width);
    let hint_color = if popup.disabled {
        SUGGESTION_DISABLED_COLOR
    } else {
        Color::WHITE
    };

    for mut color in colors.iter_mut() {
        if color.0 != hint_color {
            color.0 = hint_color;
        }
    }

    for mut item in texts.iter_mut() {
        match *item.kind {
            ConsoleTextKind::SuggestionList => update_text(&mut item.payload.text, &popup.text),
            ConsoleTextKind::SuggestionDescription => {
                update_text(&mut item.payload.text, &popup.description_text);
            }
            _ => {}
        }
    }

    for mut item in nodes.iter_mut() {
        if matches!(
            *item.kind,
            ConsoleNodeKind::SuggestionPopup
                | ConsoleNodeKind::SuggestionList
                | ConsoleNodeKind::SuggestionHighlight
                | ConsoleNodeKind::SuggestionDescription
        ) {
            update_node(&mut item.node, *item.kind, &popup, geometry);
        }
    }
}

/// Writes one popup text field only when its content changed.
fn update_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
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

impl PopupLayout {
    /// Computes the popup left offset from the hinted argument and fitted width.
    pub(super) fn geometry(
        &self,
        view_start: usize,
        cell_width: f32,
        gutter_width: f32,
    ) -> PopupGeometry {
        let column = self.anchor.saturating_sub(view_start) as f32;
        let suggestion_cell = cell_width * SUGGESTION_FONT_SIZE / CONSOLE_FONT_SIZE;
        let width = self.content_columns as f32 * suggestion_cell + POPUP_PADDING_X * 2.0;

        PopupGeometry {
            left: gutter_width + column * cell_width,
            width,
            description_left: POPUP_PADDING_X + self.description_column as f32 * suggestion_cell,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::completion::CompletionPopup;

    #[test]
    fn disabled_argument_hint_has_no_selection_highlight() {
        let popup = CompletionPopup {
            candidates: vec!["<Amount: number>".to_string()],
            descriptions: vec![String::new()],
            selectable: vec![false],
            selected: 0,
            anchor: 0,
            window_start: 0,
        };
        let layout = PopupLayout::layout(Some(&popup));

        assert!(layout.disabled);
        assert_eq!(layout.selected_row, None);

        let mut node = Node::default();
        update_highlight(&mut node, &layout);
        assert_eq!(node.display, Display::None);
    }
}
