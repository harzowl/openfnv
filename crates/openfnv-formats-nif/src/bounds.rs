//! Shared bound-sphere and radius values for parsed NIF geometry.

use openfnv_core::Position;

/// A radius in model or game units.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Radius {
    /// Scalar radius length.
    value: f32,
}

impl Radius {
    /// Zero radius.
    pub const ZERO: Self = Self::new(0.0);

    /// Builds a radius from its scalar value.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the scalar radius.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }

    /// Returns this radius multiplied by `factor`.
    #[must_use]
    pub fn scaled(self, factor: f32) -> Self {
        Self::new(self.value * factor)
    }
}

/// A sphere enclosing geometry or collision bounds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BoundingSphere {
    /// Sphere centre in the owning coordinate space.
    pub center: Position,

    /// Sphere radius in the owning coordinate space.
    pub radius: Radius,
}
