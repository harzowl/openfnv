//! A position and rotation in world space.

use openfnv_core::Position;

use crate::rotation::Rotation;

/// Position and orientation used by records, cells and the debug save.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// World position in world units.
    pub position: Position,

    /// World rotation in radians.
    pub rotation: Rotation,
}

impl Transform {
    /// Pairs a position with its orientation; components are stored as given.
    #[must_use]
    pub const fn new(position: Position, rotation: Rotation) -> Self {
        Self { position, rotation }
    }
}
