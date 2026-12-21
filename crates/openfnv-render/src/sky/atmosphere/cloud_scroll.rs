//! Cloud layer scroll speed derived from the weather byte.

/// UV scroll speed derived from the weather cloud-speed byte.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct CloudScrollSpeed {
    /// UV turns per second at the active wind speed.
    turns_per_second: f32,
}

impl CloudScrollSpeed {
    /// Builds a scroll speed from its UV turns per second.
    #[must_use]
    pub(crate) const fn new(turns_per_second: f32) -> Self {
        Self { turns_per_second }
    }

    /// Returns the UV turns per second.
    #[must_use]
    pub(crate) const fn turns_per_second(self) -> f32 {
        self.turns_per_second
    }

    /// Returns the UV offset advanced over one frame delta.
    #[must_use]
    pub(crate) fn offset(self, delta: f32) -> f32 {
        self.turns_per_second() * delta
    }
}
