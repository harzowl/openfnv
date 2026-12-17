//! Bounded console command history with duplicate skipping and draft restore.

use super::CONSOLE_HISTORY_SIZE;

/// Recent submitted commands, browser position and unsent draft.
#[derive(Debug, Default)]
pub(crate) struct CommandHistory {
    /// Unique submitted commands from oldest to newest.
    entries: Vec<String>,

    /// Position while browsing with Up/Down, or `None` at the live draft.
    index: Option<usize>,

    /// Unsent input restored after browsing to the bottom of history.
    draft: String,
}

impl CommandHistory {
    /// Records a command once, moving an existing duplicate to the newest slot.
    pub(crate) fn record(&mut self, line: String) {
        if let Some(position) = self.entries.iter().position(|entry| entry == &line) {
            self.entries.remove(position);
        }

        if self.entries.len() == CONSOLE_HISTORY_SIZE {
            self.entries.remove(0);
        }

        self.entries.push(line);
        self.index = None;
        self.draft.clear();
    }

    /// Returns the previous entry while preserving the unsent draft on first Up.
    pub(crate) fn previous(&mut self, current: &str) -> Option<String> {
        let len = self.entries.len();

        if len == 0 {
            return None;
        }

        let next = match self.index {
            None => {
                self.draft = current.to_string();

                len - 1
            }
            Some(0) => 0,
            Some(index) => index - 1,
        };
        let line = self.entries.get(next)?.clone();

        self.index = Some(next);

        Some(line)
    }

    /// Returns the next entry, restoring the draft after the newest entry.
    pub(crate) fn next(&mut self) -> Option<String> {
        let index = self.index?;

        if let Some(line) = self.entries.get(index + 1) {
            let line = line.clone();
            self.index = Some(index + 1);

            return Some(line);
        }

        self.index = None;

        Some(std::mem::take(&mut self.draft))
    }

    /// Leaves history browsing so the next edit starts from the live input.
    pub(crate) fn reset_cursor(&mut self) {
        self.index = None;
    }
}
