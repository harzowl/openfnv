//! A position and rotation in world space.

use crate::rotation::Rotation;

/// World-space position or offset used by records and the save format.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector3 {
    /// X component in world units.
    pub x: f32,

    /// Y component in world units.
    pub y: f32,

    /// Z component in world units.
    pub z: f32,
}

impl Vector3 {
    /// No axis conversion; components are stored as given.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Returns the X, Y, Z array used by the file and save formats.
    #[must_use]
    pub const fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    /// Builds a vector from the X, Y, Z array used by the formats.
    #[must_use]
    pub const fn from_array(values: [f32; 3]) -> Self {
        Self {
            x: values[0],
            y: values[1],
            z: values[2],
        }
    }
}

/// Position and orientation used by records, cells and the debug save.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// World position in world units.
    pub position: Vector3,

    /// World rotation in radians.
    pub rotation: Rotation,
}

impl Transform {
    /// Pairs a position with its orientation; components are stored as given.
    #[must_use]
    pub const fn new(position: Vector3, rotation: Rotation) -> Self {
        Self { position, rotation }
    }
}
