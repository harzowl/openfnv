//! Single-line console input with cursor, selection, word movement and viewport tracking.

use std::ops::Range;

use super::MAX_INPUT_CHARS;
use super::text::{
    char_len, char_slice, replace_chars, word_bounds_at, word_end_after, word_start_before,
};

/// Editable command line with a character-indexed caret and selection anchor.
#[derive(Debug, Default)]
pub(crate) struct InputLine {
    /// Current command text.
    text: String,

    /// Caret position in character cells.
    cursor: usize,

    /// Fixed end of a selection; `None` when no selection is active.
    anchor: Option<usize>,

    /// First character column visible in the clipped input row.
    view_start: usize,

    /// Width of the input row in character cells.
    view_columns: usize,

    /// Incremented on any text, cursor, selection or viewport change.
    revision: u64,
}

impl InputLine {
    /// Returns the stored command text.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// Returns the character position of the caret.
    pub(crate) const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns the first visible character column.
    pub(crate) const fn view_start(&self) -> usize {
        self.view_start
    }

    /// Returns the character count of the stored command text.
    pub(crate) fn len(&self) -> usize {
        char_len(&self.text)
    }

    /// Returns the revision bumped by every visual or content change.
    pub(crate) const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the selected character range after sorting its endpoints.
    pub(crate) fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor?;

        if anchor == self.cursor {
            return None;
        }

        Some(if anchor <= self.cursor {
            anchor..self.cursor
        } else {
            self.cursor..anchor
        })
    }

    /// Copies the selected characters, or returns `None` without a non-empty selection.
    pub(crate) fn selected_text(&self) -> Option<String> {
        self.selection().map(|range| char_slice(&self.text, range))
    }

    /// Clears any selection while leaving the caret where it is.
    pub(crate) fn clear_selection(&mut self) -> bool {
        if self.anchor.take().is_none() {
            return false;
        }

        self.bump();

        true
    }

    /// Replaces the whole line and moves the caret after the replacement.
    pub(crate) fn set_text(&mut self, text: impl Into<String>) {
        let text = text.into();

        if self.text == text && self.cursor == char_len(&text) && self.anchor.is_none() {
            return;
        }

        self.cursor = char_len(&text);
        self.text = text;
        self.anchor = None;
        self.ensure_visible();
        self.bump();
    }

    /// Empties the line and resets the caret and selection; returns whether anything changed.
    pub(crate) fn clear(&mut self) -> bool {
        if self.text.is_empty() && self.cursor == 0 && self.anchor.is_none() {
            return false;
        }

        self.text.clear();
        self.cursor = 0;
        self.anchor = None;
        self.view_start = 0;
        self.bump();

        true
    }

    /// Inserts printable text at the caret, replacing a selection and respecting the character cap.
    pub(crate) fn insert(&mut self, raw: &str) -> bool {
        if raw.is_empty() {
            return false;
        }

        let mut chars: Vec<char> = self.text.chars().collect();
        let range = self.selection().unwrap_or(self.cursor..self.cursor).clone();
        let remaining = MAX_INPUT_CHARS.saturating_sub(chars.len().saturating_sub(range.len()));
        let inserted: Vec<char> = raw
            .chars()
            .filter(|character| !character.is_control())
            .take(remaining)
            .collect();

        if inserted.is_empty() {
            return false;
        }

        let inserted_count = inserted.len();

        chars.splice(range.clone(), inserted);
        self.text = chars.into_iter().collect();
        self.cursor = range.start + inserted_count;
        self.anchor = None;
        self.ensure_visible();
        self.bump();

        true
    }

    /// Deletes the selection or the character before the caret.
    pub(crate) fn backspace(&mut self) -> bool {
        if let Some(range) = self.selection() {
            return self.delete_range(range);
        }

        if self.cursor == 0 {
            return false;
        }

        self.delete_range(self.cursor - 1..self.cursor)
    }

    /// Deletes the selection or the character after the caret.
    pub(crate) fn delete(&mut self) -> bool {
        if let Some(range) = self.selection() {
            return self.delete_range(range);
        }

        if self.cursor >= self.len() {
            return false;
        }

        self.delete_range(self.cursor..self.cursor + 1)
    }

    /// Deletes the selection or the word before the caret.
    pub(crate) fn delete_word_back(&mut self) -> bool {
        if let Some(range) = self.selection() {
            return self.delete_range(range);
        }

        let start = word_start_before(&self.text, self.cursor);

        if start == self.cursor {
            return false;
        }

        self.delete_range(start..self.cursor)
    }

    /// Deletes the selection or the word after the caret.
    pub(crate) fn delete_word_forward(&mut self) -> bool {
        if let Some(range) = self.selection() {
            return self.delete_range(range);
        }

        let end = word_end_after(&self.text, self.cursor);

        if end == self.cursor {
            return false;
        }

        self.delete_range(self.cursor..end)
    }

    /// Deletes the selected characters after copying them is handled by the caller.
    pub(crate) fn delete_selection(&mut self) -> bool {
        let Some(range) = self.selection() else {
            return false;
        };

        self.delete_range(range)
    }

    /// Moves left or right by one character or word, optionally extending the selection.
    pub(crate) fn move_horizontal(&mut self, left: bool, extend: bool, word: bool) -> bool {
        let len = self.len();
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;

        if !extend && let Some(range) = self.selection() {
            let target = if left { range.start } else { range.end };

            return self.finish_cursor_move(target, false, old_cursor, old_anchor);
        }

        let target = if word {
            if left {
                word_start_before(&self.text, self.cursor)
            } else {
                word_end_after(&self.text, self.cursor)
            }
        } else if left {
            self.cursor.saturating_sub(1)
        } else {
            (self.cursor + 1).min(len)
        };

        self.finish_cursor_move(target, extend, old_cursor, old_anchor)
    }

    /// Moves to the first or last character, optionally extending the selection.
    pub(crate) fn move_boundary(&mut self, end: bool, extend: bool) -> bool {
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;
        let target = if end { self.len() } else { 0 };

        self.finish_cursor_move(target, extend, old_cursor, old_anchor)
    }

    /// Selects the entire line when it contains at least one character.
    pub(crate) fn select_all(&mut self) -> bool {
        let len = self.len();

        if len == 0 || (self.anchor == Some(0) && self.cursor == len) {
            return false;
        }

        self.anchor = Some(0);
        self.cursor = len;
        self.ensure_visible();
        self.bump();

        true
    }

    /// Moves the caret to a character column, extending the selection when requested.
    pub(crate) fn set_column(&mut self, column: usize, extend: bool) -> bool {
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;
        let target = column.min(self.len());

        self.finish_cursor_move(target, extend, old_cursor, old_anchor)
    }

    /// Selects the word under a character column for double-click input selection.
    pub(crate) fn select_word_at_column(&mut self, column: usize) -> bool {
        let Some(range) = word_bounds_at(&self.text, column) else {
            return false;
        };

        let changed = self.anchor != Some(range.start) || self.cursor != range.end;
        self.anchor = Some(range.start);
        self.cursor = range.end;
        self.ensure_visible();

        if changed {
            self.bump();
        }

        changed
    }

    /// Selects the whole input line for triple-click selection.
    pub(crate) fn select_line(&mut self) -> bool {
        self.select_all()
    }

    /// Replaces a character range and places the caret after the replacement.
    pub(crate) fn replace_range(&mut self, range: Range<usize>, replacement: &str) -> bool {
        let current = char_slice(&self.text, range.clone());

        if current == replacement {
            return false;
        }

        self.text = replace_chars(&self.text, range.clone(), replacement);
        self.cursor = (range.start + char_len(replacement)).min(self.len());
        self.anchor = None;
        self.ensure_visible();
        self.bump();

        true
    }

    /// Updates the visible character width and scrolls horizontally to keep the caret visible.
    pub(crate) fn set_view_columns(&mut self, columns: usize) {
        let columns = columns.max(1);

        if self.view_columns == columns {
            return;
        }

        self.view_columns = columns;

        if self.ensure_visible() {
            self.bump();
        }
    }

    /// Applies one cursor target and updates selection, viewport and revision.
    fn finish_cursor_move(
        &mut self,
        target: usize,
        extend: bool,
        old_cursor: usize,
        old_anchor: Option<usize>,
    ) -> bool {
        if extend {
            if self.anchor.is_none() {
                self.anchor = Some(old_cursor);
            }
        } else {
            self.anchor = None;
        }

        self.cursor = target;

        if self.cursor == old_cursor && self.anchor == old_anchor {
            return false;
        }

        self.ensure_visible();
        self.bump();

        true
    }

    /// Ensures the caret remains inside the visible character window.
    fn ensure_visible(&mut self) -> bool {
        let columns = self.view_columns.max(1);
        let len = self.len();
        let mut desired = self.view_start;

        if self.cursor < desired {
            desired = self.cursor;
        }

        if self.cursor >= desired.saturating_add(columns) {
            desired = self.cursor + 1 - columns;
        }

        desired = desired.min(len);

        if desired == self.view_start {
            return false;
        }

        self.view_start = desired;

        true
    }

    /// Removes a character range, places the caret at its start and updates the viewport.
    fn delete_range(&mut self, range: Range<usize>) -> bool {
        if range.is_empty() {
            return false;
        }

        self.text = replace_chars(&self.text, range.clone(), "");
        self.cursor = range.start.min(self.len());
        self.anchor = None;
        self.ensure_visible();
        self.bump();

        true
    }

    /// Increments the revision used by the renderer to detect changes.
    fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}
