//! Base sun disc opacity at one game hour.

/// Base disc opacity at one game hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SunDiscOpacity {
    /// Base disc opacity in the zero-to-one range.
    alpha: f32,
}

impl SunDiscOpacity {
    /// Builds a disc opacity value.
    pub(super) const fn new(alpha: f32) -> Self {
        Self { alpha }
    }

    /// Returns the disc opacity.
    pub(super) const fn value(self) -> f32 {
        self.alpha
    }
}
