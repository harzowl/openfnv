//! Named three-axis value types shared by engine layers.

use crate::units::Seconds;

/// A point in three-dimensional space.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Position {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Position {
    /// The origin.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Builds a position from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Builds a position in the horizontal XZ plane at zero Y.
    #[must_use]
    pub const fn from_xz(x: f32, z: f32) -> Self {
        Self { x, y: 0.0, z }
    }

    /// Builds a position in the vertical XY plane at zero Z.
    #[must_use]
    pub const fn from_xy(x: f32, y: f32) -> Self {
        Self { x, y, z: 0.0 }
    }

    /// Returns this position scaled about the origin.
    #[must_use]
    pub fn scaled(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    /// Returns this position shifted by a displacement.
    #[must_use]
    pub fn offset_by(self, offset: Offset) -> Self {
        Self::new(self.x + offset.x, self.y + offset.y, self.z + offset.z)
    }

    /// Returns the displacement from this position to `other`.
    #[must_use]
    pub fn offset_to(self, other: Self) -> Offset {
        Offset::new(other.x - self.x, other.y - self.y, other.z - self.z)
    }
}

/// A displacement or translation in three dimensions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Offset {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Offset {
    /// No displacement.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Builds a displacement from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { z, y, x }
    }

    /// Returns this displacement scaled by a factor.
    #[must_use]
    pub fn scaled(self, factor: f32) -> Self {
        let x = self.x * factor;
        let y = self.y * factor;
        let z = self.z * factor;

        Self::new(x, y, z)
    }

    /// Returns the sum of two displacements.
    #[must_use]
    pub fn offset_by(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

/// A direction in three dimensions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Direction {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Direction {
    /// The zero direction.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Returns the unit direction along the Y axis.
    #[must_use]
    pub const fn y_axis() -> Self {
        Self::new(0.0, 1.0, 0.0)
    }

    /// Returns the unit direction along the Z axis.
    #[must_use]
    pub const fn z_axis() -> Self {
        Self::new(0.0, 0.0, 1.0)
    }

    /// Builds a direction in the horizontal XZ plane at zero Y.
    #[must_use]
    pub const fn from_xz(x: f32, z: f32) -> Self {
        Self::new(x, 0.0, z)
    }

    /// Builds a direction in the vertical XY plane at zero Z.
    #[must_use]
    pub const fn from_xy(x: f32, y: f32) -> Self {
        Self::new(x, y, 0.0)
    }

    /// Builds a direction from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { y, x, z }
    }

    /// Fallback up direction used when a zero vector has no orientation.
    #[must_use]
    pub const fn up() -> Self {
        Self::new(0.0, 1.0, 0.0)
    }

    /// Returns this direction scaled by a factor.
    #[must_use]
    pub fn scaled(self, factor: f32) -> Self {
        let y = self.y * factor;
        let x = self.x * factor;
        let z = self.z * factor;

        Self::new(x, y, z)
    }

    /// Returns a unit copy of this direction, or up for a zero vector.
    #[must_use]
    pub fn normalized(self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();

        if length <= f32::EPSILON {
            Self::up()
        } else {
            self.scaled(1.0 / length)
        }
    }
}

/// A right, up and forward basis in three dimensions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Basis {
    /// Right axis.
    pub right: Direction,

    /// Up axis.
    pub up: Direction,

    /// Forward axis.
    pub forward: Direction,
}

impl Basis {
    /// Builds a basis from its named axes.
    #[must_use]
    pub const fn new(right: Direction, up: Direction, forward: Direction) -> Self {
        Self { right, up, forward }
    }
}

/// A linear velocity in three dimensions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Velocity {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Velocity {
    /// No motion.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Builds a velocity from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { y, z, x }
    }

    /// Returns the displacement covered over `seconds`.
    #[must_use]
    pub fn displacement_over(self, seconds: Seconds) -> Offset {
        let seconds = seconds.value();

        Offset::new(self.x * seconds, self.y * seconds, self.z * seconds)
    }
}

/// A linear acceleration in three dimensions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Acceleration {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Acceleration {
    /// No acceleration.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Builds an acceleration from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { z, x, y }
    }

    /// Returns the velocity change accumulated over `seconds`.
    #[must_use]
    pub fn velocity_change(self, seconds: Seconds) -> Velocity {
        let seconds = seconds.value();

        Velocity::new(self.x * seconds, self.y * seconds, self.z * seconds)
    }
}

/// Named axis extents or half extents of a box.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Extents {
    /// X extent.
    pub x: f32,

    /// Y extent.
    pub y: f32,

    /// Z extent.
    pub z: f32,
}

impl Extents {
    /// Builds extents from their named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { y, x, z }
    }
}

/// A texture coordinate with named components.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextureCoordinate {
    /// Horizontal coordinate.
    pub x: f32,

    /// Vertical coordinate.
    pub y: f32,
}

impl TextureCoordinate {
    /// Builds a texture coordinate from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// A horizontal movement direction with named components.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlanarDirection {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,
}

impl PlanarDirection {
    /// Builds a planar direction from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
