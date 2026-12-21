//! Console suggestion cycling, mouse hover, click acceptance and scrolling.

use super::completion::{CompletionCycle, CompletionHint, CompletionPopup, MAX_SUGGESTION_ROWS};
use super::state::ConsoleState;
use super::text::{char_len, char_slice};

/// Suggestion popup cycle, hover, scroll and visual revision state.
#[derive(Debug, Default)]
pub(super) struct CompletionState {
    /// Active Tab-completion cycle over the input token.
    cycle: Option<CompletionCycle>,

    /// Candidate index highlighted by the pointer, when hovering the popup.
    hover: Option<usize>,

    /// First candidate index visible in the suggestion popup window.
    scroll: usize,

    /// Incremented on popup-only visual state changes such as hover or scroll.
    revision: u64,
}

impl CompletionState {
    /// Returns the popup-only revision used to trigger redraws.
    pub(super) const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the active completion cycle, when present.
    pub(super) fn cycle(&self) -> Option<&CompletionCycle> {
        self.cycle.as_ref()
    }

    /// Replaces the active completion cycle.
    pub(super) fn set_cycle(&mut self, cycle: Option<CompletionCycle>) {
        self.cycle = cycle;
    }

    /// Returns the pointer-highlighted candidate index, when present.
    pub(super) const fn hover(&self) -> Option<usize> {
        self.hover
    }

    /// Highlights one candidate index, or clears highlighting with `None`.
    pub(super) fn set_hover(&mut self, hover: Option<usize>) {
        self.hover = hover;
    }

    /// Clears pointer highlighting and reports whether it was set.
    pub(super) fn take_hover(&mut self) -> Option<usize> {
        self.hover.take()
    }

    /// Returns the first visible candidate index in the popup window.
    pub(super) const fn scroll(&self) -> usize {
        self.scroll
    }

    /// Sets the first visible candidate index in the popup window.
    pub(super) fn set_scroll(&mut self, scroll: usize) {
        self.scroll = scroll;
    }

    /// Clears cycling, hover and scroll state and bumps the revision on change.
    pub(super) fn reset(&mut self) {
        let changed = self.cycle.take().is_some() || self.hover.take().is_some();
        self.scroll = 0;

        if changed {
            self.bump_revision();
        }
    }

    /// Increments the popup revision after hover or scroll state changes.
    pub(super) fn bump_revision(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

impl ConsoleState {
    /// Returns the current hint and completion candidates for the token at the caret.
    pub fn completion_hint(&self) -> Option<CompletionHint> {
        CompletionHint::builder()
            .input(self.input.text())
            .cursor(self.input.cursor())
            .build()
    }

    /// Returns the suggestion popup content for the token at the caret.
    pub fn completion_popup(&self) -> Option<CompletionPopup> {
        let mut popup = if let Some(cycle) = self.completion.cycle() {
            cycle.popup()
        } else {
            let hint = self.completion_hint()?;

            if hint.candidates.is_empty() {
                return None;
            }

            hint.popup()
        };
        let total = popup.candidates.len();
        let selected = self
            .completion
            .hover()
            .unwrap_or(popup.selected)
            .min(total.saturating_sub(1));
        popup.selected = selected;
        popup.window_start = self
            .completion
            .scroll()
            .min(total.saturating_sub(MAX_SUGGESTION_ROWS));

        Some(popup)
    }

    /// Returns the popup-only revision used to trigger redraws on hover or scroll.
    pub const fn popup_revision(&self) -> u64 {
        self.completion.revision()
    }

    /// Accepts the next Tab-completion candidate, cycling on repeated presses.
    pub fn complete(&mut self) -> bool {
        self.cycle_completion(true)
    }

    /// Accepts the previous completion candidate for Shift+Tab reverse cycling.
    pub fn complete_backwards(&mut self) -> bool {
        self.cycle_completion(false)
    }

    /// Clears completion cycling, hover and popup scroll state.
    pub(super) fn reset_completion(&mut self) {
        self.completion.reset();
    }

    /// Highlights the candidate row under the mouse inside the visible window.
    pub fn hover_completion_row(&mut self, row: usize) {
        let Some(popup) = self.completion_popup() else {
            self.clear_completion_hover();

            return;
        };
        let Some(index) = popup.window_start.checked_add(row) else {
            return;
        };

        if index >= popup.candidates.len() || !popup.selectable.get(index).copied().unwrap_or(false)
        {
            self.clear_completion_hover();

            return;
        }

        if self.completion.hover() != Some(index) {
            self.completion.set_hover(Some(index));
            self.completion.bump_revision();
        }
    }

    /// Restores keyboard selection when the pointer leaves the suggestion popup.
    pub fn clear_completion_hover(&mut self) {
        if self.completion.take_hover().is_some() {
            self.completion.bump_revision();
        }
    }

    /// Accepts the clicked candidate and appends a space for the next argument.
    pub fn click_completion_row(&mut self, row: usize) -> bool {
        let Some(popup) = self.completion_popup() else {
            return false;
        };
        let Some(index) = popup.window_start.checked_add(row) else {
            return false;
        };

        if !popup.selectable.get(index).copied().unwrap_or(false) {
            return false;
        }

        let Some(candidate) = popup.candidates.get(index).cloned() else {
            return false;
        };
        let range = if let Some(cycle) = self.active_cycle() {
            cycle.start..cycle.end.min(self.input.len())
        } else {
            let Some(hint) = self.completion_hint() else {
                return false;
            };

            hint.range
        };
        self.input
            .replace_range(range.start..range.end, &format!("{candidate} "));
        self.reset_completion();
        self.history.reset_cursor();
        self.append_required_choice();

        true
    }

    /// Appends required single-choice arguments following the caret token.
    pub(super) fn append_required_choice(&mut self) -> bool {
        let mut changed = false;

        while let Some(hint) = CompletionHint::builder()
            .input(self.input.text())
            .cursor(self.input.cursor())
            .build()
        {
            let single = !hint.command_token
                && !hint.optional
                && hint.candidates.len() == 1
                && hint.selectable.first().copied().unwrap_or(false);
            let Some(candidate) = hint.candidates.first().cloned().filter(|_| single) else {
                break;
            };

            if !self
                .input
                .replace_range(hint.range, &format!("{candidate} "))
            {
                break;
            }

            changed = true;
        }

        if changed {
            self.reset_completion();
            self.history.reset_cursor();
            self.completion.bump_revision();
        }

        changed
    }

    /// Scrolls the visible suggestion window by a signed row delta.
    pub fn scroll_completion(&mut self, rows: isize) -> bool {
        let Some(popup) = self.completion_popup() else {
            return false;
        };
        let max_start = popup.candidates.len().saturating_sub(MAX_SUGGESTION_ROWS);
        let next = (popup.window_start as isize + rows).clamp(0, max_start as isize) as usize;

        if next == popup.window_start {
            return false;
        }

        self.completion.set_scroll(next);
        self.completion.bump_revision();

        true
    }

    /// Returns the active cycle when it still spans the current input token.
    fn active_cycle(&self) -> Option<CompletionCycle> {
        let cycle = self.completion.cycle()?.clone();
        let end = cycle.end.min(self.input.len());
        let valid = end >= cycle.start
            && self.input.cursor() == end
            && char_slice(self.input.text(), cycle.start..end) == cycle.candidates[cycle.index];

        valid.then_some(cycle)
    }

    /// Cycles the active completion forward or backward and starts a fresh cycle.
    fn cycle_completion(&mut self, forwards: bool) -> bool {
        if let Some(cycle) = self.active_cycle() {
            let length = cycle.candidates.len();
            let next = if forwards {
                (cycle.index + 1) % length
            } else {
                (cycle.index + length - 1) % length
            };

            return self.select_cycle_index(&cycle, next);
        }

        let Some(hint) = CompletionHint::builder()
            .input(self.input.text())
            .cursor(self.input.cursor())
            .build()
        else {
            return false;
        };

        let index = if forwards {
            hint.selectable.iter().position(|selectable| *selectable)
        } else {
            hint.selectable.iter().rposition(|selectable| *selectable)
        };
        let Some(index) = index else {
            return false;
        };

        self.apply_hint_candidate(hint, index, None)
    }

    /// Applies one candidate index from a fresh hint and starts a cycle.
    fn apply_hint_candidate(
        &mut self,
        hint: CompletionHint,
        index: usize,
        hover: Option<usize>,
    ) -> bool {
        let Some(candidate) = hint.candidates.get(index).cloned() else {
            return false;
        };
        let start = hint.range.start;
        let end = hint.range.end;
        self.input.replace_range(start..end, &candidate);

        let new_end = start + char_len(&candidate);
        self.completion.set_cycle(Some(CompletionCycle {
            start,
            end: new_end,
            candidates: hint.candidates,
            descriptions: hint.descriptions,
            index,
        }));
        self.completion.set_hover(hover);
        self.reveal_completion_index(index);
        self.history.reset_cursor();
        self.completion.bump_revision();

        true
    }

    /// Applies one selected index to the current completion cycle.
    fn select_cycle_index(&mut self, cycle: &CompletionCycle, index: usize) -> bool {
        let Some(candidate) = cycle.candidates.get(index).cloned() else {
            return false;
        };
        let end = cycle.end.min(self.input.len());
        self.input.replace_range(cycle.start..end, &candidate);

        let new_end = cycle.start + char_len(&candidate);
        self.completion.set_cycle(Some(CompletionCycle {
            start: cycle.start,
            end: new_end,
            candidates: cycle.candidates.clone(),
            descriptions: cycle.descriptions.clone(),
            index,
        }));
        self.completion.set_hover(None);
        self.reveal_completion_index(index);
        self.history.reset_cursor();
        self.completion.bump_revision();

        true
    }

    /// Keeps the selected candidate inside the visible suggestion window.
    fn reveal_completion_index(&mut self, index: usize) {
        let total = self
            .completion
            .cycle()
            .map_or(0, |cycle| cycle.candidates.len());
        let max_start = total.saturating_sub(MAX_SUGGESTION_ROWS);

        let scroll = self.completion.scroll();
        let next = if index < scroll {
            index
        } else if index >= scroll + MAX_SUGGESTION_ROWS {
            index + 1 - MAX_SUGGESTION_ROWS
        } else {
            scroll
        };

        self.completion.set_scroll(next.min(max_start));
    }
}
