//! A position and rotation in world space.

use crate::records::Vector3;
use crate::rotation::Rotation;

/// A position and orientation in world space.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// World position.
    pub position: Vector3,

    /// World rotation in radians.
    pub rotation: Rotation,
}

impl Transform {
    /// Builds a transform from a position and rotation.
    #[must_use]
    pub const fn new(position: Vector3, rotation: Rotation) -> Self {
        Self { position, rotation }
    }
}
