//! A position and rotation in world space.

use openfnv_core::{Offset, Position, Radians, TransformMatrix};
use openfnv_formats_esm::Signature;

use crate::bytes::f32_values;
use crate::error::Result;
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

impl Transform {
    /// Builds the column-vector transform of this pose and uniform scale.
    ///
    /// Rotation is applied before uniform scale and translation.
    pub(crate) fn pose_matrix(&self, scale: f32) -> TransformMatrix {
        TransformMatrix::from_rotation_scale(
            self.rotation.rotation_matrix(),
            Offset::new(self.position.x, self.position.y, self.position.z),
            scale,
        )
    }

    /// Reads six little-endian floats as a world position and rotation.
    pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<Self> {
        let values = f32_values(signature, data, 6)?;
        let position = Position::new(
            values.first().copied().unwrap_or_default(),
            values.get(1).copied().unwrap_or_default(),
            values.get(2).copied().unwrap_or_default(),
        );
        let rotation = Rotation::new(
            Radians::new(values.get(3).copied().unwrap_or_default()),
            Radians::new(values.get(4).copied().unwrap_or_default()),
            Radians::new(values.get(5).copied().unwrap_or_default()),
        );

        Ok(Self::new(position, rotation))
    }
}
