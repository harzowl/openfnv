//! Euler rotations in the original X, Y, Z order.

use openfnv_core::{Radians, RotationMatrix, RotationRow};

/// A rotation owned as one orientation value in radians.
///
/// The fields are this owner's named storage. The original records store
/// X, Y, Z Euler angles as pitch, roll and yaw, and the reference transform
/// applies them X, then Y, then Z. Serializers and script/console adapters
/// read the fields only at their explicit encoding or display boundaries.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rotation {
    /// Pitch in radians, about X.
    pub pitch: f32,

    /// Roll in radians, about Y.
    pub roll: f32,

    /// Yaw in radians, about Z.
    pub yaw: f32,
}

impl Rotation {
    /// No rotation; all three angles are zero.
    pub const ZERO: Self = Self {
        pitch: 0.0,
        roll: 0.0,
        yaw: 0.0,
    };

    /// Takes the angles in file order, all in radians.
    #[must_use]
    pub const fn new(pitch: Radians, roll: Radians, yaw: Radians) -> Self {
        Self {
            pitch: pitch.value(),
            roll: roll.value(),
            yaw: yaw.value(),
        }
    }

    /// Builds a rotation around Z only.
    #[must_use]
    pub const fn yaw(yaw: Radians) -> Self {
        Self {
            pitch: 0.0,
            roll: 0.0,
            yaw: yaw.value(),
        }
    }

    /// Builds the 3 by 3 column-vector rotation of this Euler pose.
    ///
    /// The original `NiRotationMatrix::FromEulerAnglesXYZ` builds clockwise
    /// axis matrices from the positive angles and composes them in X, then Y,
    /// then Z order.
    #[must_use]
    pub fn rotation_matrix(&self) -> RotationMatrix {
        let (sx, cx) = self.pitch.sin_cos();
        let (sy, cy) = self.roll.sin_cos();
        let (sz, cz) = self.yaw.sin_cos();

        RotationMatrix::new(
            RotationRow::new(cy * cz, cy * sz, -sy),
            RotationRow::new(cx * -sz + sx * sy * cz, cx * cz + sx * sy * sz, sx * cy),
            RotationRow::new(sx * sz + cx * sy * cz, -sx * cz + cx * sy * sz, cx * cy),
        )
    }
}
