//! Scrollback output buffer with bounded history and cell-based text selection.

use std::ops::Range;

use super::text::{char_len, char_slice, word_bounds_at};

/// Maximum number of output lines retained in scrollback.
const MAX_SCROLLBACK_LINES: usize = 10_000;

/// Default visible row count before layout reports the actual panel height.
const DEFAULT_VISIBLE_ROWS: usize = 15;

/// Smallest fraction of the output viewport occupied by the scrollbar thumb.
const MIN_SCROLLBAR_THUMB_FRACTION: f32 = 0.06;

/// Scrollbar geometry for the visible scrollback window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct OutputScrollbar {
    /// Viewport share occupied by the thumb, clamped to a usable minimum.
    pub(crate) thumb_fraction: f32,

    /// Thumb travel share from the top, where zero is top and one is bottom.
    pub(crate) position_fraction: f32,
}

/// Status marker shown in the left gutter of one scrollback line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OutputMarker {
    /// No marker; normal command output line.
    #[default]
    None,

    /// Green command-success circle.
    Success,

    /// Red command-failure circle.
    Failure,
}

/// One stored scrollback line with its optional gutter marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OutputLine {
    /// Text drawn in the main output column.
    pub(crate) text: String,

    /// Gutter marker associated with the line.
    pub(crate) marker: OutputMarker,
}

/// One cell coordinate in the output scrollback buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct OutputPoint {
    /// Zero-based line index in the scrollback buffer.
    line: usize,

    /// Zero-based character cell on that line.
    col: usize,
}

/// Anchor and focus endpoints of one output selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OutputSelection {
    /// Endpoint fixed when the selection started.
    anchor: OutputPoint,

    /// Endpoint moved by dragging or word/line selection.
    focus: OutputPoint,
}

impl OutputSelection {
    /// Returns the selected endpoints ordered by line and column.
    fn ordered(self) -> (OutputPoint, OutputPoint) {
        if self.anchor <= self.focus {
            (self.anchor, self.focus)
        } else {
            (self.focus, self.anchor)
        }
    }
}

/// Bounded scrollback storage with selection and viewport state.
#[derive(Debug)]
pub(crate) struct OutputBuffer {
    /// Output lines and gutter markers in arrival order.
    lines: Vec<OutputLine>,

    /// Number of rows scrolled back from the tail.
    scroll_from_bottom: usize,

    /// Number of rows visible in the current viewport.
    visible_rows: usize,

    /// Active text selection, if any.
    selection: Option<OutputSelection>,

    /// Incremented on any content, scroll, viewport or selection change.
    revision: u64,
}

impl Default for OutputBuffer {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            scroll_from_bottom: 0,
            visible_rows: DEFAULT_VISIBLE_ROWS,
            selection: None,
            revision: 0,
        }
    }
}

impl OutputBuffer {
    /// Returns all scrollback line texts for tests.
    #[cfg(test)]
    pub(crate) fn lines(&self) -> Vec<String> {
        self.lines.iter().map(|line| line.text.clone()).collect()
    }

    /// Returns the gutter marker for one absolute line index.
    pub(crate) fn marker(&self, line: usize) -> OutputMarker {
        self.lines
            .get(line)
            .map_or(OutputMarker::None, |entry| entry.marker)
    }

    /// Returns the text of one absolute line index.
    fn line_text(&self, line: usize) -> Option<&str> {
        self.lines.get(line).map(|entry| entry.text.as_str())
    }

    /// Returns the character length of one absolute line index.
    fn line_len(&self, line: usize) -> usize {
        self.line_text(line).map_or(0, char_len)
    }

    /// Returns the revision bumped by every visual or content change.
    pub(crate) const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the line index of the first visible row.
    pub(crate) fn visible_start(&self) -> usize {
        let max_start = self.lines.len().saturating_sub(self.visible_rows);

        max_start.saturating_sub(self.scroll_from_bottom)
    }

    /// Returns the visible scrollback slice.
    pub(crate) fn visible_slice(&self) -> &[OutputLine] {
        let start = self.visible_start();
        let end = (start + self.visible_rows).min(self.lines.len());

        if start <= end {
            &self.lines[start..end]
        } else {
            &[]
        }
    }

    /// Returns the visible lines joined with hard newlines for one UI text node.
    pub(crate) fn visible_text(&self) -> String {
        self.visible_slice()
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Appends an unmarked output line, splitting embedded newlines.
    pub(crate) fn push_line(&mut self, line: impl Into<String>) {
        self.push_with_marker(line.into(), OutputMarker::None);
    }

    /// Appends a submitted command line with a success or failure gutter marker.
    pub(crate) fn push_command_line(&mut self, line: impl Into<String>, success: bool) {
        let marker = if success {
            OutputMarker::Success
        } else {
            OutputMarker::Failure
        };

        self.push_with_marker(line.into(), marker);
    }

    /// Appends one line split on newlines while preserving the oldest-line bound.
    fn push_with_marker(&mut self, line: String, marker: OutputMarker) {
        let was_scrolled = self.scroll_from_bottom > 0;
        let mut added = 0;

        for (index, segment) in line.split('\n').enumerate() {
            if self.lines.len() == MAX_SCROLLBACK_LINES {
                self.lines.remove(0);

                if self.selection.is_some() {
                    self.selection = None;
                }
            }

            self.lines.push(OutputLine {
                text: segment.to_string(),
                marker: if index == 0 {
                    marker
                } else {
                    OutputMarker::None
                },
            });
            added += 1;
        }

        if was_scrolled {
            self.scroll_from_bottom = self
                .scroll_from_bottom
                .saturating_add(added)
                .min(self.max_scroll());
        }

        self.bump();
    }

    /// Updates the visible row count from layout, clamping scrollback to the new height.
    pub(crate) fn set_visible_rows(&mut self, rows: usize) {
        let rows = rows.max(1);

        if self.visible_rows == rows {
            return;
        }

        self.visible_rows = rows;
        self.scroll_from_bottom = self.scroll_from_bottom.min(self.max_scroll());
        self.bump();
    }

    /// Scrolls up by a number of rows from the tail.
    pub(crate) fn scroll_up(&mut self, rows: usize) {
        let next = self
            .scroll_from_bottom
            .saturating_add(rows)
            .min(self.max_scroll());

        if next != self.scroll_from_bottom {
            self.scroll_from_bottom = next;
            self.bump();
        }
    }

    /// Scrolls down toward the tail by a number of rows.
    pub(crate) fn scroll_down(&mut self, rows: usize) {
        let next = self.scroll_from_bottom.saturating_sub(rows);

        if next != self.scroll_from_bottom {
            self.scroll_from_bottom = next;
            self.bump();
        }
    }

    /// Scrolls one visible page upward while keeping one context row.
    pub(crate) fn scroll_page_up(&mut self) {
        self.scroll_up(self.visible_rows.saturating_sub(1).max(1));
    }

    /// Scrolls one visible page downward while keeping one context row.
    pub(crate) fn scroll_page_down(&mut self) {
        self.scroll_down(self.visible_rows.saturating_sub(1).max(1));
    }

    /// Pins the viewport back to the newest line.
    pub(crate) fn scroll_to_bottom(&mut self) {
        if self.scroll_from_bottom == 0 {
            return;
        }

        self.scroll_from_bottom = 0;
        self.bump();
    }

    /// Returns the greatest valid scrolled-back row count.
    fn max_scroll(&self) -> usize {
        self.lines.len().saturating_sub(self.visible_rows)
    }

    /// Returns scrollbar geometry when the buffer exceeds the visible rows.
    pub(crate) fn scrollbar(&self) -> Option<OutputScrollbar> {
        let total = self.lines.len();

        if total <= self.visible_rows {
            return None;
        }

        let visible = self.visible_rows.min(total) as f32;
        let thumb_fraction = (visible / total as f32).clamp(MIN_SCROLLBAR_THUMB_FRACTION, 1.0);
        let max_scroll = self.max_scroll();
        let visible_start = max_scroll.saturating_sub(self.scroll_from_bottom);
        let position_fraction = if max_scroll == 0 {
            0.0
        } else {
            visible_start as f32 / max_scroll as f32
        };

        Some(OutputScrollbar {
            thumb_fraction,
            position_fraction,
        })
    }

    /// Scrolls so the top of the viewport sits at a fraction from the buffer top.
    pub(crate) fn scroll_to_fraction(&mut self, fraction: f32) {
        let max_scroll = self.max_scroll();

        if max_scroll == 0 || !fraction.is_finite() {
            return;
        }

        let position = fraction.clamp(0.0, 1.0);
        let visible_start = (position * max_scroll as f32).round() as usize;
        let scroll_from_bottom = max_scroll.saturating_sub(visible_start.min(max_scroll));

        if scroll_from_bottom != self.scroll_from_bottom {
            self.scroll_from_bottom = scroll_from_bottom;
            self.bump();
        }
    }

    /// Starts a new selection at a clamped cell coordinate.
    pub(crate) fn begin_selection(&mut self, line: usize, column: usize) {
        let point = self.clamp_point(line, column);

        self.selection = Some(OutputSelection {
            anchor: point,
            focus: point,
        });
        self.bump();
    }

    /// Moves the focus endpoint to an extended cell coordinate.
    pub(crate) fn extend_selection(&mut self, line: usize, column: usize) {
        let point = self.clamp_point(line, column);

        match &mut self.selection {
            Some(selection) if selection.focus != point => {
                selection.focus = point;
                self.bump();
            }
            Some(_) => {}
            None => {
                self.selection = Some(OutputSelection {
                    anchor: point,
                    focus: point,
                })
            }
        }
    }

    /// Clears the active output selection.
    pub(crate) fn clear_selection(&mut self) {
        if self.selection.take().is_some() {
            self.bump();
        }
    }

    /// Selects the word or separator run around a cell for double-click selection.
    pub(crate) fn select_word_at(&mut self, line: usize, column: usize) {
        let Some(text) = self.line_text(line) else {
            return;
        };
        let Some(bounds) = word_bounds_at(text, column) else {
            self.begin_selection(line, 0);

            return;
        };

        self.selection = Some(OutputSelection {
            anchor: OutputPoint {
                line,
                col: bounds.start,
            },
            focus: OutputPoint {
                line,
                col: bounds.end.saturating_sub(1),
            },
        });
        self.bump();
    }

    /// Selects all character cells on one line for triple-click selection.
    pub(crate) fn select_line_at(&mut self, line: usize) {
        let len = self.line_len(line);

        if self.line_text(line).is_none() {
            return;
        }

        let end = len.saturating_sub(1);

        self.selection = Some(OutputSelection {
            anchor: OutputPoint { line, col: 0 },
            focus: OutputPoint { line, col: end },
        });
        self.bump();
    }

    /// Copies the selected output text, returning `None` for a collapsed selection.
    pub(crate) fn selected_text(&self) -> Option<String> {
        let selection = self.selection?;

        if selection.anchor == selection.focus {
            return None;
        }

        let (start, end) = selection.ordered();
        let mut selected = Vec::with_capacity(end.line.saturating_sub(start.line) + 1);

        for line in start.line..=end.line {
            let range = self.selection_range_on_line(line, start, end);
            let text = self
                .line_text(line)
                .map_or(String::new(), |text| char_slice(text, range));

            selected.push(text);
        }

        Some(selected.join("\n"))
    }

    /// Returns the selected character range on one line for UI highlight rectangles.
    pub(crate) fn selected_range_on_line(&self, line: usize) -> Option<Range<usize>> {
        let selection = self.selection?;

        if selection.anchor == selection.focus {
            return None;
        }

        let (start, end) = selection.ordered();
        let len = self.line_len(line);
        let range = self.selection_range_on_line(line, start, end);

        if line < start.line || line > end.line || len == 0 && range.is_empty() {
            return None;
        }

        Some(range)
    }

    /// Computes the character range selected on `line` from ordered cell endpoints.
    fn selection_range_on_line(
        &self,
        line: usize,
        start: OutputPoint,
        end: OutputPoint,
    ) -> Range<usize> {
        let len = self.line_len(line);

        if line < start.line || line > end.line {
            return 0..0;
        }

        if start.line == end.line {
            let from = start.col.min(len.saturating_sub(1));
            let to = (end.col + 1).min(len);

            return from..to;
        }

        if line == start.line {
            return start.col.min(len)..len;
        }

        if line == end.line {
            return 0..(end.col + 1).min(len);
        }

        0..len
    }

    /// Clamps an arbitrary line and column to the current buffer contents.
    fn clamp_point(&self, line: usize, column: usize) -> OutputPoint {
        let line = line.min(self.lines.len().saturating_sub(1));
        let len = self.line_len(line);
        let col = column.min(len.saturating_sub(1));

        OutputPoint { line, col }
    }

    /// Increments the revision used by the renderer to detect changes.
    fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}
