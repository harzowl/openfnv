//! Named scalar units used by public engine APIs.

/// A duration in seconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Seconds {
    /// Duration measured in seconds for clock and physics conversions.
    value: f32,
}

impl Seconds {
    /// Zero seconds.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds a duration from seconds.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the duration in seconds.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}

/// A game time value stored as fractional hours.
///
/// Fractional hours preserve the clock and weather transition precision. The
/// value wraps to a 24-hour day for display and clock conversions.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct GameTime {
    /// Fractional hours.
    hours: f32,
}

impl GameTime {
    /// Midnight.
    pub const ZERO: Self = Self::from_hours(0.0);

    /// Builds a game time from fractional hours.
    #[must_use]
    pub const fn from_hours(hours: f32) -> Self {
        Self { hours }
    }

    /// Builds a game time from a duration since midnight.
    #[must_use]
    pub fn from_seconds(seconds: Seconds) -> Self {
        Self::from_hours(seconds.value() / 3600.0)
    }

    /// Returns the fractional hours.
    #[must_use]
    pub const fn hours(self) -> f32 {
        self.hours
    }

    /// Returns the wrapped time as seconds since midnight.
    #[must_use]
    pub fn seconds(self) -> Seconds {
        Seconds::new(self.hours.rem_euclid(24.0) * 3600.0)
    }

    /// Returns the wrapped whole minutes since midnight.
    #[must_use]
    pub fn minutes(self) -> u32 {
        ((self.hours.rem_euclid(24.0) * 60.0).floor() as u32).min(1439)
    }

    /// Returns the time wrapped to one day.
    #[must_use]
    pub fn wrapped(self) -> Self {
        Self::from_hours(self.hours.rem_euclid(24.0))
    }
}

impl std::fmt::Display for GameTime {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let minutes = self.minutes();
        let hours = minutes / 60;
        let minutes = minutes % 60;

        write!(formatter, "{hours:02}:{minutes:02}")
    }
}

/// A length or coordinate in game units.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct GameUnits {
    /// Length in game units.
    value: f32,
}

impl GameUnits {
    /// Zero game units.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds a length from game units.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the length in game units.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}

/// A speed in game units per second.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct GameUnitsPerSecond {
    /// Speed in game units per second.
    value: f32,
}

impl GameUnitsPerSecond {
    /// Zero speed.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds a speed from game units per second.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the speed in game units per second.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}

/// An angle in radians.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Radians {
    /// Angle in radians.
    value: f32,
}

impl Radians {
    /// Zero radians.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds an angle from radians.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the angle in radians.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}

/// An angle in degrees.
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Degrees {
    /// Angle in degrees.
    value: f32,
}

impl Degrees {
    /// Zero degrees.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds an angle from degrees.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the angle in degrees.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}
