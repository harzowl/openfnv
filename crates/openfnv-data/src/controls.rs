//! Player-control flags shared by runtime script state and saved state.

/// Player control categories disabled by `DisablePlayerControls`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisabledControls {
    /// Movement is disabled.
    pub movement: bool,

    /// Pip-Boy use is disabled.
    pub pipboy: bool,

    /// Fighting is disabled.
    pub fighting: bool,

    /// Point-of-view switching is disabled.
    pub pov: bool,

    /// Looking is disabled.
    pub looking: bool,

    /// Rollover text is disabled.
    pub rollover: bool,

    /// Sneaking is disabled.
    pub sneaking: bool,
}

impl DisabledControls {
    /// Returns whether any control category is disabled.
    #[must_use]
    pub const fn any(&self) -> bool {
        self.movement
            || self.pipboy
            || self.fighting
            || self.pov
            || self.looking
            || self.rollover
            || self.sneaking
    }
}
