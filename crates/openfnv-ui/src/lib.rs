#![deny(unsafe_code)]

//! Data-driven UI state shared by host menus, lists and text widgets.
//!
//! The crate keeps pagination and revision-cached strings independent of Bevy
//! so large save lists and per-frame text updates stay bounded and testable.

use std::ops::Range;

pub mod console;
pub mod debug;
pub mod menu;
pub mod settings;

/// A bounded page cursor over an indexed list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagedList {
    /// Maximum rows rendered or navigated on one page.
    page_size: usize,

    /// Current zero-based page index; clamped to the available pages.
    page: usize,

    /// Total number of rows in the underlying list.
    total: usize,
}

impl PagedList {
    /// Creates a list with at least one row per page.
    #[must_use]
    pub fn new(page_size: usize) -> Self {
        Self {
            page_size: page_size.max(1),
            page: 0,
            total: 0,
        }
    }

    /// Updates the total row count and clamps the current page.
    pub fn set_total(&mut self, total: usize) {
        self.total = total;
        self.clamp_page();
    }

    /// Returns the total number of rows.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.total
    }

    /// Returns the configured rows per page.
    #[must_use]
    pub const fn page_size(&self) -> usize {
        self.page_size
    }

    /// Returns the current zero-based page index.
    #[must_use]
    pub const fn page(&self) -> usize {
        self.page
    }

    /// Returns the number of pages, with an empty list still reporting zero.
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.total.div_ceil(self.page_size)
    }

    /// Returns the half-open index range shown on the current page.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        if self.total == 0 {
            return 0..0;
        }

        let start = self.page.saturating_mul(self.page_size).min(self.total);
        let end = start.saturating_add(self.page_size).min(self.total);

        start..end
    }

    /// Moves to one page index, clamping it to the available pages.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
        self.clamp_page();
    }

    /// Advances one page when a later page exists, returning whether it moved.
    pub fn next_page(&mut self) -> bool {
        if self.page + 1 < self.page_count() {
            self.page += 1;

            true
        } else {
            false
        }
    }

    /// Moves back one page when an earlier page exists, returning whether it moved.
    pub fn previous_page(&mut self) -> bool {
        if self.page > 0 {
            self.page -= 1;

            true
        } else {
            false
        }
    }

    /// Clamps the current page after the total shrinks or empties.
    fn clamp_page(&mut self) {
        let count = self.page_count();

        if count == 0 {
            self.page = 0;
        } else if self.page >= count {
            self.page = count - 1;
        }
    }
}

/// A text value paired with the revision of its last actual change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CachedText {
    /// Current text content.
    value: String,

    /// Revision incremented only when `value` changes.
    revision: u64,
}

impl CachedText {
    /// Returns the current text content.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns the revision of the last actual text change.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Replaces the text and bumps the revision only when the value differs.
    pub fn set(&mut self, value: impl Into<String>) -> bool {
        let value = value.into();

        if self.value == value {
            return false;
        }

        self.value = value;
        self.revision = self.revision.wrapping_add(1);

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_clamp_and_iterate_ranges() {
        let mut list = PagedList::new(4);
        assert_eq!(list.page_count(), 0);
        assert_eq!(list.range(), 0..0);

        list.set_total(10);
        assert_eq!(list.page_count(), 3);
        assert_eq!(list.page(), 0);
        assert_eq!(list.range(), 0..4);

        assert!(list.next_page());
        assert_eq!(list.page(), 1);
        assert_eq!(list.range(), 4..8);
        assert!(list.next_page());
        assert_eq!(list.page(), 2);
        assert_eq!(list.range(), 8..10);
        assert!(!list.next_page());

        list.set_total(5);
        assert_eq!(list.page(), 1);
        assert_eq!(list.range(), 4..5);
        list.set_total(0);
        assert_eq!(list.page(), 0);
        assert_eq!(list.range(), 0..0);
    }

    #[test]
    fn cached_text_bumps_only_on_change() {
        let mut text = CachedText::default();

        assert_eq!(text.revision(), 0);
        assert!(text.set("hello"));
        assert_eq!(text.revision(), 1);
        assert_eq!(text.value(), "hello");
        assert!(!text.set("hello"));
        assert_eq!(text.revision(), 1);
        assert!(text.set("world"));
        assert_eq!(text.revision(), 2);
    }
}
