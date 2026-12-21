//! Scrollback line types, markers and scrollbar geometry.

/// Scrollbar geometry for the visible scrollback window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutputScrollbar {
    /// Viewport share occupied by the thumb, clamped to a usable minimum.
    pub thumb_fraction: f32,

    /// Thumb travel share from the top, where zero is top and one is bottom.
    pub position_fraction: f32,
}

/// Status marker shown in the left gutter of one scrollback line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputMarker {
    /// No marker; normal command output line.
    #[default]
    None,

    /// Green command-success circle.
    Success,

    /// Red command-failure circle.
    Failure,
}

/// Text drawn in one scrollback output line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputText {
    /// Stored output line text.
    text: String,
}

impl OutputText {
    /// Wraps one line of output text.
    pub(super) fn new(text: String) -> Self {
        Self { text }
    }

    /// Returns the line text without a gutter marker.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl std::fmt::Display for OutputText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.as_str())
    }
}

impl std::ops::Deref for OutputText {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.text
    }
}

/// One stored scrollback line with its optional gutter marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// Text drawn in the main output column.
    pub text: OutputText,

    /// Gutter marker associated with the line.
    pub marker: OutputMarker,
}
