//! Console state combining editable input, history, completion and scrollback output.

use std::ops::Range;

use super::completion_state::CompletionState;
use super::history::CommandHistory;
use super::input::InputLine;
use super::output::{OutputBuffer, OutputLine, OutputMarker, OutputScrollbar};
use super::{CONSOLE_DEFAULT_HEIGHT, CONSOLE_MAX_HEIGHT, CONSOLE_MIN_HEIGHT};

/// Open/closed state and dragged height of the console panel.
#[derive(Debug)]
struct ConsolePanel {
    /// Whether the console overlay accepts input.
    open: bool,

    /// Panel height as a fraction of the window height.
    height_fraction: f32,
}

impl ConsolePanel {
    /// Builds a closed panel at the default height fraction.
    fn new() -> Self {
        Self {
            open: false,
            height_fraction: CONSOLE_DEFAULT_HEIGHT,
        }
    }

    /// Returns whether the panel is open.
    const fn is_open(&self) -> bool {
        self.open
    }

    /// Updates the open state and reports whether it changed.
    fn set_open(&mut self, open: bool) -> bool {
        if self.open == open {
            return false;
        }

        self.open = open;

        true
    }

    /// Returns the panel height as a fraction of the window height.
    const fn height_fraction(&self) -> f32 {
        self.height_fraction
    }

    /// Clamps a finite dragging height fraction to the usable console range.
    fn set_height_fraction(&mut self, fraction: f32) {
        if !fraction.is_finite() {
            return;
        }

        self.height_fraction = fraction.clamp(CONSOLE_MIN_HEIGHT, CONSOLE_MAX_HEIGHT);
    }
}

/// Open console input, output scrollback and command history.
#[derive(Debug)]
pub struct ConsoleState {
    /// Panel visibility and height state.
    panel: ConsolePanel,

    /// Editable command line with cursor and selection state.
    pub(super) input: InputLine,

    /// Scrollback buffer with output selection state.
    pub(super) output: OutputBuffer,

    /// Recent unique submitted commands and draft browsing state.
    pub(super) history: CommandHistory,

    /// Suggestion popup cycle, hover, scroll and revision state.
    pub(super) completion: CompletionState,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            panel: ConsolePanel::new(),
            input: InputLine::default(),
            output: OutputBuffer::default(),
            history: CommandHistory::default(),
            completion: CompletionState::default(),
        }
    }
}

impl ConsoleState {
    /// Returns the default console panel height fraction.
    #[must_use]
    pub const fn default_height() -> f32 {
        CONSOLE_DEFAULT_HEIGHT
    }

    /// Returns the smallest draggable console height fraction.
    #[must_use]
    pub const fn min_height() -> f32 {
        CONSOLE_MIN_HEIGHT
    }

    /// Returns the largest draggable console height fraction.
    #[must_use]
    pub const fn max_height() -> f32 {
        CONSOLE_MAX_HEIGHT
    }

    /// Returns the maximum editable console input length in characters.
    #[must_use]
    pub const fn max_input_chars() -> usize {
        super::MAX_INPUT_CHARS
    }

    /// Returns the number of command history entries kept.
    #[must_use]
    pub const fn history_size() -> usize {
        super::CONSOLE_HISTORY_SIZE
    }

    /// Returns whether the console is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.panel.is_open()
    }

    /// Opens or closes the console overlay, clearing transient input state on close.
    pub fn set_open(&mut self, open: bool) {
        if !self.panel.set_open(open) {
            return;
        }

        if !open {
            self.clear_input();
            self.clear_output_selection();
        }
    }

    /// Closes the console.
    pub fn close(&mut self) {
        self.set_open(false);
    }

    /// Returns the panel height as a fraction of the window height.
    pub const fn height_fraction(&self) -> f32 {
        self.panel.height_fraction()
    }

    /// Clamps a dragging height fraction to the usable console range.
    pub fn set_height_fraction(&mut self, fraction: f32) {
        self.panel.set_height_fraction(fraction);
    }

    /// Appends one output line and marks output state dirty.
    pub fn push_line(&mut self, line: impl Into<String>) {
        self.output.push_line(line);
    }

    /// Inserts printable characters into the input line and exits history/completion modes.
    pub fn push_input(&mut self, text: &str) {
        let _ = self.insert_input(text);
    }

    /// Deletes the selection or the character before the caret.
    pub fn pop_input(&mut self) {
        let changed = self.input.backspace();
        self.finish_edit(changed);
    }

    /// Clears the editable input line and any selection or completion cycle.
    pub fn clear_input(&mut self) {
        let changed = self.input.clear();
        self.reset_completion();
        self.history.reset_cursor();
        self.finish_edit(changed);
    }

    /// Returns the output text revision.
    #[must_use]
    pub const fn lines_revision(&self) -> u64 {
        self.output.revision()
    }

    /// Counts edits to the editable input line since the console started.
    #[must_use]
    pub const fn input_revision(&self) -> u64 {
        self.input.revision()
    }

    /// Records a submitted command once in the bounded history.
    pub fn record_history(&mut self, line: String) {
        self.history.record(line);
    }

    /// Returns the editable input line for tests and rendering.
    #[must_use]
    pub fn input(&self) -> &str {
        self.input.text()
    }

    /// Returns all output lines for tests.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.output.lines()
    }

    /// Returns the full output line slice for UI rendering.
    pub fn visible_output_lines(&self) -> &[OutputLine] {
        self.output.visible_slice()
    }

    /// Returns the visible output joined by hard newlines.
    pub fn visible_output_text(&self) -> String {
        self.output.visible_text()
    }

    /// Returns the scrollback line index at the top of the visible viewport.
    pub fn output_visible_start(&self) -> usize {
        self.output.visible_start()
    }

    /// Updates the output viewport height in visible rows.
    pub fn set_visible_output_rows(&mut self, rows: usize) {
        self.output.set_visible_rows(rows);
    }

    /// Scrolls the output buffer upward by a row count.
    pub fn scroll_output_up(&mut self, rows: usize) {
        self.output.scroll_up(rows);
    }

    /// Scrolls the output buffer downward toward the tail.
    pub fn scroll_output_down(&mut self, rows: usize) {
        self.output.scroll_down(rows);
    }

    /// Scrolls the output buffer upward by one page.
    pub fn scroll_output_page_up(&mut self) {
        self.output.scroll_page_up();
    }

    /// Scrolls the output buffer downward by one page.
    pub fn scroll_output_page_down(&mut self) {
        self.output.scroll_page_down();
    }

    /// Pins output back to the newest line after a command is submitted.
    pub fn scroll_output_to_bottom(&mut self) {
        self.output.scroll_to_bottom();
    }

    /// Starts a selection in the output buffer at one cell coordinate.
    pub fn begin_output_selection(&mut self, line: usize, column: usize) {
        self.input.clear_selection();
        self.output.begin_selection(line, column);
    }

    /// Extends an output selection during a pointer drag.
    pub fn extend_output_selection(&mut self, line: usize, column: usize) {
        self.output.extend_selection(line, column);
    }

    /// Selects a word in the output buffer for double-click selection.
    pub fn select_output_word_at(&mut self, line: usize, column: usize) {
        self.input.clear_selection();
        self.output.select_word_at(line, column);
    }

    /// Selects a whole output line for triple-click selection.
    pub fn select_output_line_at(&mut self, line: usize) {
        self.input.clear_selection();
        self.output.select_line_at(line);
    }

    /// Returns the selected output character range on one line for highlighting.
    pub fn output_selected_range(&self, line: usize) -> Option<Range<usize>> {
        self.output.selected_range_on_line(line)
    }

    /// Clears the output selection while leaving input selection state untouched.
    pub fn clear_output_selection(&mut self) {
        self.output.clear_selection();
    }

    /// Returns selected text from the input when present, otherwise from the output.
    pub fn selected_copy_text(&self) -> Option<String> {
        self.input
            .selected_text()
            .or_else(|| self.output.selected_text())
    }

    /// Copies and deletes the selected input text, clearing output selection.
    pub fn cut_input_selection(&mut self) -> Option<String> {
        let text = self.input.selected_text()?;
        self.output.clear_selection();

        let changed = self.input.delete_selection();
        self.finish_edit(changed);

        Some(text)
    }

    /// Replaces the input selection or inserts pasted text at the caret.
    pub fn paste_input(&mut self, text: &str) -> bool {
        self.insert_input(text)
    }

    /// Inserts one typed string and exits history/completion modes.
    pub fn insert_input(&mut self, text: &str) -> bool {
        let had_completion = self.completion.cycle().is_some();
        let changed = self.input.insert(text);
        let changed = self.finish_edit(changed);

        if text == " " && had_completion && self.append_required_choice() {
            return true;
        }

        changed
    }

    /// Deletes the selection or one character forward.
    pub fn delete_input_forward(&mut self) -> bool {
        let changed = self.input.delete();

        self.finish_edit(changed)
    }

    /// Deletes the selection or one word backward.
    pub fn delete_input_word_back(&mut self) -> bool {
        let changed = self.input.delete_word_back();

        self.finish_edit(changed)
    }

    /// Deletes the selection or one word forward.
    pub fn delete_input_word_forward(&mut self) -> bool {
        let changed = self.input.delete_word_forward();

        self.finish_edit(changed)
    }

    /// Moves the input caret horizontally, optionally by word and extending selection.
    pub fn move_input_horizontal(&mut self, left: bool, extend: bool, word: bool) -> bool {
        let changed = self.input.move_horizontal(left, extend, word);

        self.finish_cursor(changed)
    }

    /// Moves the input caret to the start or end, optionally extending selection.
    pub fn move_input_boundary(&mut self, end: bool, extend: bool) -> bool {
        let changed = self.input.move_boundary(end, extend);

        self.finish_cursor(changed)
    }

    /// Selects all input text and clears any output selection.
    pub fn select_all_input(&mut self) -> bool {
        self.output.clear_selection();

        let changed = self.input.select_all();

        self.finish_cursor(changed)
    }

    /// Moves the input caret to a clicked character column.
    pub fn click_input_column(&mut self, column: usize, extend: bool) -> bool {
        self.output.clear_selection();

        let changed = self.input.set_column(column, extend);

        self.finish_cursor(changed)
    }

    /// Extends an input selection to a column while dragging.
    pub fn drag_input_column(&mut self, column: usize) -> bool {
        self.output.clear_selection();

        let changed = self.input.set_column(column, true);

        self.finish_cursor(changed)
    }

    /// Selects the input word under a character column.
    pub fn select_input_word_at(&mut self, column: usize) -> bool {
        self.output.clear_selection();

        let changed = self.input.select_word_at_column(column);

        self.finish_cursor(changed)
    }

    /// Selects the entire input line.
    pub fn select_input_line(&mut self) -> bool {
        self.output.clear_selection();

        let changed = self.input.select_line();

        self.finish_cursor(changed)
    }

    /// Returns the input caret character column.
    pub fn input_cursor(&self) -> usize {
        self.input.cursor()
    }

    /// Returns the first visible input character column.
    pub fn input_view_start(&self) -> usize {
        self.input.view_start()
    }

    /// Returns the selected input character range for highlighting.
    pub fn input_selection(&self) -> Option<Range<usize>> {
        self.input.selection()
    }

    /// Updates the input viewport width and keeps the caret inside it.
    pub fn set_input_view_columns(&mut self, columns: usize) {
        self.input.set_view_columns(columns);
    }

    /// Replaces the input with the previous unique history entry.
    pub fn history_up(&mut self) -> bool {
        let Some(line) = self.history.previous(self.input.text()) else {
            return false;
        };

        self.input.set_text(line);
        self.reset_completion();

        true
    }

    /// Replaces the input with the next unique history entry or restores the draft.
    pub fn history_down(&mut self) -> bool {
        let Some(line) = self.history.next() else {
            return false;
        };

        self.input.set_text(line);
        self.reset_completion();

        true
    }

    /// Applies the post-edit state reset and returns whether the edit changed anything.
    fn finish_edit(&mut self, changed: bool) -> bool {
        if changed {
            self.after_input_edit();
        }

        changed
    }

    /// Applies the post-cursor state reset and returns whether the cursor changed.
    fn finish_cursor(&mut self, changed: bool) -> bool {
        if changed {
            self.after_cursor_move();
        }

        changed
    }

    /// Clears completion state and text-edit history browsing after an input mutation.
    fn after_input_edit(&mut self) {
        self.reset_completion();
        self.history.reset_cursor();
    }

    /// Clears completion state after a caret or selection change.
    fn after_cursor_move(&mut self) {
        self.reset_completion();
    }
}

impl ConsoleState {
    /// Returns scrollbar geometry when output exceeds the visible viewport rows.
    pub fn output_scrollbar(&self) -> Option<OutputScrollbar> {
        self.output.scrollbar()
    }

    /// Scrolls the output viewport to a fraction from the buffer top.
    pub fn scroll_output_to_fraction(&mut self, fraction: f32) {
        self.output.scroll_to_fraction(fraction);
    }

    /// Appends a submitted command line with its success status marker.
    pub fn push_command_line(&mut self, line: impl Into<String>, success: bool) {
        self.output.push_command_line(line, success);
    }

    /// Returns the gutter marker for one absolute output line.
    pub fn output_marker(&self, line: usize) -> OutputMarker {
        self.output.marker(line)
    }
}
