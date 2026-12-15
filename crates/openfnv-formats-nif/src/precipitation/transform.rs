//! Affine transforms stored with precipitation model nodes.

use crate::object::Object;

/// Identity 3 by 3 rotation in NIF row order.
const IDENTITY_ROTATION: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A uniform-scale rigid transform in a NIF model's coordinate space.
///
/// `apply_point` scales first, then rotates and translates, matching Gamebryo
/// node placement. Rotations stay in the file's row order for column vectors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecipitationTransform {
    /// Rotation rows multiplying a column vector.
    pub rotation: [[f32; 3]; 3],

    /// Translation added after rotation.
    pub translation: [f32; 3],

    /// Uniform scale applied before rotation.
    pub scale: f32,
}

impl Default for PrecipitationTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl PrecipitationTransform {
    /// Identity transform used for unplaced objects and missing emitters.
    pub const IDENTITY: Self = Self {
        rotation: IDENTITY_ROTATION,
        translation: [0.0; 3],
        scale: 1.0,
    };

    /// Builds a local transform from a scene object's stored fields.
    pub(crate) fn from_object(object: &Object) -> Self {
        Self {
            rotation: object.rotation,
            translation: object.translation,
            scale: object.scale,
        }
    }

    /// Builds a transform with only a uniform scale; used by world-space systems.
    pub(crate) fn scaled(scale: f32) -> Self {
        Self {
            rotation: IDENTITY_ROTATION,
            translation: [0.0; 3],
            scale,
        }
    }

    /// Composes two transforms so `child` is applied before `self`.
    #[must_use]
    pub fn then_child(&self, child: &Self) -> Self {
        Self {
            rotation: matrix_product(&self.rotation, &child.rotation),
            translation: self.apply_point(child.translation),
            scale: self.scale * child.scale,
        }
    }

    /// Returns the transform that maps a point back to the parent space.
    ///
    /// A zero scale has no inverse and becomes the identity, matching the
    /// engine's inverse helper.
    #[must_use]
    pub fn inverse(&self) -> Self {
        if self.scale == 0.0 {
            return Self::IDENTITY;
        }

        let rotation = transpose(&self.rotation);
        let rotated = matrix_vector(&rotation, self.translation);
        let scale = self.scale.recip();

        Self {
            rotation,
            translation: [
                -rotated[0] * scale,
                -rotated[1] * scale,
                -rotated[2] * scale,
            ],
            scale,
        }
    }

    /// Applies scale, rotation and translation to a point.
    #[must_use]
    pub fn apply_point(&self, point: [f32; 3]) -> [f32; 3] {
        let scaled = [
            point[0] * self.scale,
            point[1] * self.scale,
            point[2] * self.scale,
        ];
        let rotated = matrix_vector(&self.rotation, scaled);
        [
            rotated[0] + self.translation[0],
            rotated[1] + self.translation[1],
            rotated[2] + self.translation[2],
        ]
    }

    /// Applies only the rotation to a direction vector.
    #[must_use]
    pub fn apply_rotation(&self, vector: [f32; 3]) -> [f32; 3] {
        matrix_vector(&self.rotation, vector)
    }
}

/// Multiplies two row-major 3 by 3 matrices.
fn matrix_product(left: &[[f32; 3]; 3], right: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut result = [[0.0f32; 3]; 3];

    for (row, values) in result.iter_mut().enumerate() {
        for (column, value) in values.iter_mut().enumerate() {
            *value = left[row][0] * right[0][column]
                + left[row][1] * right[1][column]
                + left[row][2] * right[2][column];
        }
    }

    result
}

/// Multiplies a row-major matrix by a column vector.
fn matrix_vector(matrix: &[[f32; 3]; 3], vector: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * vector[0] + matrix[0][1] * vector[1] + matrix[0][2] * vector[2],
        matrix[1][0] * vector[0] + matrix[1][1] * vector[1] + matrix[1][2] * vector[2],
        matrix[2][0] * vector[0] + matrix[2][1] * vector[1] + matrix[2][2] * vector[2],
    ]
}

/// Transposes a 3 by 3 matrix.
fn transpose(matrix: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    [
        [matrix[0][0], matrix[1][0], matrix[2][0]],
        [matrix[0][1], matrix[1][1], matrix[2][1]],
        [matrix[0][2], matrix[1][2], matrix[2][2]],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROTATION_Z: [[f32; 3]; 3] = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

    #[test]
    fn applies_scale_rotation_and_translation_in_order() {
        let transform = PrecipitationTransform {
            rotation: ROTATION_Z,
            translation: [10.0, 20.0, 30.0],
            scale: 2.0,
        };

        assert_eq!(transform.apply_point([1.0, 0.0, 0.0]), [10.0, 18.0, 30.0]);
        assert_eq!(transform.apply_rotation([1.0, 0.0, 0.0]), [0.0, -1.0, 0.0]);
    }

    #[test]
    fn composing_and_inverting_round_trip() {
        let parent = PrecipitationTransform {
            rotation: ROTATION_Z,
            translation: [10.0, 0.0, 0.0],
            scale: 2.0,
        };
        let child = PrecipitationTransform {
            scale: 0.5,
            translation: [0.0, 0.0, 4.0],
            ..PrecipitationTransform::IDENTITY
        };
        let world = parent.then_child(&child);
        let point = [3.0, -4.0, 5.0];

        assert_eq!(
            world.apply_point(point),
            parent.apply_point(child.apply_point(point))
        );
        assert_eq!(world.inverse().apply_point(world.apply_point(point)), point);
        assert_eq!(
            PrecipitationTransform::scaled(0.0).inverse(),
            PrecipitationTransform::IDENTITY
        );
    }
}
