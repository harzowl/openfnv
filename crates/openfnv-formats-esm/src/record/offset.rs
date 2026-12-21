//! Byte offsets within a plugin file.

use std::fmt;

/// Absolute byte index within a plugin file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ByteIndex {
    /// Distance in bytes from the start of the file.
    value: usize,
}

impl ByteIndex {
    /// Wraps a file-relative byte distance; callers validate it against the file length before reading.
    #[must_use]
    pub const fn new(value: usize) -> Self {
        Self { value }
    }

    /// Returns the distance in bytes from the start of the plugin file.
    #[must_use]
    pub const fn value(self) -> usize {
        self.value
    }
}

impl fmt::Display for ByteIndex {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.value)
    }
}
