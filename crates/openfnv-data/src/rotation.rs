//! Euler rotations in the original X, Y, Z order.

/// A rotation in radians.
///
/// The original records store X, Y, Z Euler angles as pitch, roll and yaw.
/// The reference transform applies them X, then Y, then Z.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rotation {
    /// Rotation about X.
    pub pitch: f32,

    /// Rotation about Y.
    pub roll: f32,

    /// Rotation about Z.
    pub yaw: f32,
}

impl Rotation {
    /// The zero rotation.
    pub const ZERO: Self = Self {
        pitch: 0.0,
        roll: 0.0,
        yaw: 0.0,
    };

    /// Builds a rotation from pitch, roll and yaw.
    #[must_use]
    pub const fn new(pitch: f32, roll: f32, yaw: f32) -> Self {
        Self { pitch, roll, yaw }
    }

    /// Builds a rotation around Z only.
    #[must_use]
    pub const fn yaw(yaw: f32) -> Self {
        Self {
            pitch: 0.0,
            roll: 0.0,
            yaw,
        }
    }

    /// Returns the X, Y, Z array used by the file and save formats.
    #[must_use]
    pub const fn to_array(self) -> [f32; 3] {
        [self.pitch, self.roll, self.yaw]
    }

    /// Builds a rotation from the X, Y, Z array used by the formats.
    #[must_use]
    pub const fn from_array(values: [f32; 3]) -> Self {
        Self {
            pitch: values[0],
            roll: values[1],
            yaw: values[2],
        }
    }
}
