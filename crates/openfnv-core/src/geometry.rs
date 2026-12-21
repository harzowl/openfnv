//! Matrices, rows and index triples shared by engine layers.

use crate::units::Radians;
use crate::vector::{Direction, Offset, Position};

/// One row of a 3 by 3 rotation matrix.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RotationRow {
    /// First component.
    pub x: f32,

    /// Second component.
    pub y: f32,

    /// Third component.
    pub z: f32,
}

impl RotationRow {
    /// Builds a rotation row from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Shared X, Y, Z and W scalar components for rotations and transform rows.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RotationComponents {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,

    /// W component.
    pub w: f32,
}

impl RotationComponents {
    /// Builds scalar components from named values.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

macro_rules! impl_rotation_deref {
    ($owner:ident) => {
        impl std::ops::Deref for $owner {
            type Target = RotationComponents;

            fn deref(&self) -> &Self::Target {
                &self.components
            }
        }

        impl std::ops::DerefMut for $owner {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.components
            }
        }
    };
}

/// One row of a 4 by 4 transform matrix.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TransformRow {
    /// Homogeneous transform row components.
    components: RotationComponents,
}

impl_rotation_deref!(TransformRow);

impl TransformRow {
    /// Builds a transform row from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self {
            components: RotationComponents { x, y, z, w },
        }
    }

    /// Returns the homogeneous bottom row of an affine transform.
    #[must_use]
    pub const fn affine_bottom() -> Self {
        Self::new(0.0, 0.0, 0.0, 1.0)
    }

    /// Returns the first row of a scaled affine matrix.
    #[must_use]
    pub const fn x_row(scale: f32, translation: f32) -> Self {
        Self::new(scale, 0.0, 0.0, translation)
    }

    /// Returns the second row of a scaled affine matrix.
    #[must_use]
    pub const fn y_row(scale: f32, translation: f32) -> Self {
        Self::new(0.0, scale, 0.0, translation)
    }

    /// Returns the third row of a scaled affine matrix.
    #[must_use]
    pub const fn z_row(scale: f32, translation: f32) -> Self {
        Self::new(0.0, 0.0, scale, translation)
    }

    /// Returns a linear transform row with zero translation.
    #[must_use]
    pub const fn linear(x: f32, y: f32, z: f32) -> Self {
        Self::new(x, y, z, 0.0)
    }
}

/// A quaternion orientation in X, Y, Z, W order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Quaternion {
    /// Quaternion orientation components.
    components: RotationComponents,
}

impl_rotation_deref!(Quaternion);

impl Quaternion {
    /// Builds a quaternion from its named components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self {
            components: RotationComponents::new(x, y, z, w),
        }
    }
}

/// A rotation around one normalized direction axis.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AxisAngle {
    /// Normalized rotation axis.
    pub axis: Direction,

    /// Rotation angle around the axis.
    pub angle: Radians,
}

impl AxisAngle {
    /// Builds an axis-angle rotation from its owner values.
    #[must_use]
    pub const fn new(axis: Direction, angle: Radians) -> Self {
        Self { axis, angle }
    }
}

/// A triangle described by three vertex indices.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Triangle {
    /// First vertex index.
    pub first: u32,

    /// Second vertex index.
    pub second: u32,

    /// Third vertex index.
    pub third: u32,
}

impl Triangle {
    /// Builds a triangle from three vertex indices.
    #[must_use]
    pub const fn new(first: u32, second: u32, third: u32) -> Self {
        Self {
            first,
            second,
            third,
        }
    }
}

/// A three by three row rotation matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationMatrix {
    /// Coefficients that produce the rotated X coordinate.
    ///
    /// Each component scales the corresponding input axis, and their sum is
    /// the X component of the rotated result.
    pub first_row: RotationRow,

    /// Coefficients that produce the rotated Y coordinate.
    ///
    /// Each component scales the corresponding input axis, and their sum is
    /// the Y component of the rotated result.
    pub second_row: RotationRow,

    /// Coefficients that produce the rotated Z coordinate.
    ///
    /// Each component scales the corresponding input axis, and their sum is
    /// the Z component of the rotated result.
    pub third_row: RotationRow,
}

impl RotationMatrix {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::new(
        RotationRow::new(1.0, 0.0, 0.0),
        RotationRow::new(0.0, 1.0, 0.0),
        RotationRow::new(0.0, 0.0, 1.0),
    );

    /// Builds a matrix from its named rows.
    #[must_use]
    pub const fn new(
        first_row: RotationRow,
        second_row: RotationRow,
        third_row: RotationRow,
    ) -> Self {
        Self {
            first_row,
            second_row,
            third_row,
        }
    }

    /// Rotates a position about the origin.
    #[must_use]
    pub fn apply_position(&self, value: Position) -> Position {
        let row =
            |values: RotationRow| values.x * value.x + values.y * value.y + values.z * value.z;

        Position::new(
            row(self.first_row),
            row(self.second_row),
            row(self.third_row),
        )
    }

    /// Rotates a displacement.
    #[must_use]
    pub fn apply_offset(&self, value: Offset) -> Offset {
        let row =
            |values: RotationRow| values.x * value.x + values.y * value.y + values.z * value.z;

        Offset::new(
            row(self.first_row),
            row(self.second_row),
            row(self.third_row),
        )
    }

    /// Rotates a direction.
    #[must_use]
    pub fn apply_direction(&self, value: Direction) -> Direction {
        let row =
            |values: RotationRow| values.x * value.x + values.y * value.y + values.z * value.z;

        Direction::new(
            row(self.first_row),
            row(self.second_row),
            row(self.third_row),
        )
    }

    /// Multiplies two matrices as `self * right`.
    #[must_use]
    pub fn multiply(&self, right: &Self) -> Self {
        Self::new(
            self.row_times(right, self.first_row),
            self.row_times(right, self.second_row),
            self.row_times(right, self.third_row),
        )
    }

    /// Returns the transposed rotation matrix.
    ///
    /// Rows become columns; for an orthonormal rotation the transpose is also
    /// the inverse rotation.
    #[must_use]
    pub fn transpose(&self) -> Self {
        Self::new(
            RotationRow::new(self.first_row.x, self.second_row.x, self.third_row.x),
            RotationRow::new(self.first_row.y, self.second_row.y, self.third_row.y),
            RotationRow::new(self.first_row.z, self.second_row.z, self.third_row.z),
        )
    }

    /// Builds one product row from `right` and a left row.
    fn row_times(&self, right: &Self, left: RotationRow) -> RotationRow {
        RotationRow::new(
            left.x * right.first_row.x + left.y * right.second_row.x + left.z * right.third_row.x,
            left.x * right.first_row.y + left.y * right.second_row.y + left.z * right.third_row.y,
            left.x * right.first_row.z + left.y * right.second_row.z + left.z * right.third_row.z,
        )
    }
}

/// A four by four row transform matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformMatrix {
    /// Coefficients that produce the transformed X coordinate.
    ///
    /// The first three components scale the input axes and `w` adds the
    /// homogeneous translation before the perspective divide.
    pub first_row: TransformRow,

    /// Coefficients that produce the transformed Y coordinate.
    ///
    /// The first three components scale the input axes and `w` adds the
    /// homogeneous translation before the perspective divide.
    pub second_row: TransformRow,

    /// Coefficients that produce the transformed Z coordinate.
    ///
    /// The first three components scale the input axes and `w` adds the
    /// homogeneous translation before the perspective divide.
    pub third_row: TransformRow,

    /// Homogeneous row used for the perspective divide.
    ///
    /// Affine transforms keep it at `(0, 0, 0, 1)`; the scale and translation
    /// live in the first three rows.
    pub fourth_row: TransformRow,
}

impl TransformMatrix {
    /// The identity matrix.
    pub const IDENTITY: Self = Self::new(
        TransformRow::x_row(1.0, 0.0),
        TransformRow::y_row(1.0, 0.0),
        TransformRow::z_row(1.0, 0.0),
        TransformRow::affine_bottom(),
    );

    /// Builds a matrix from its named rows.
    #[must_use]
    pub const fn new(
        first_row: TransformRow,
        second_row: TransformRow,
        third_row: TransformRow,
        fourth_row: TransformRow,
    ) -> Self {
        Self {
            fourth_row,
            third_row,
            second_row,
            first_row,
        }
    }

    /// Builds an affine matrix from its first three rows.
    #[must_use]
    pub const fn from_rows(
        first_row: TransformRow,
        second_row: TransformRow,
        third_row: TransformRow,
    ) -> Self {
        Self {
            first_row,
            second_row,
            third_row,
            fourth_row: TransformRow::affine_bottom(),
        }
    }

    /// Builds a column-vector transform from rotation rows, translation and uniform scale.
    ///
    /// The file stores the rotation as three matrix rows that multiply a column
    /// vector. Keeping each row in place matches the engine; transposing turns
    /// ceiling-fan blades vertical and rotates room tiles. Scale applies before
    /// the translation component.
    #[must_use]
    pub fn from_rotation_scale(rotation: RotationMatrix, translation: Offset, scale: f32) -> Self {
        let row = |values: RotationRow, offset: f32| {
            TransformRow::new(values.x * scale, values.y * scale, values.z * scale, offset)
        };

        Self::from_rows(
            row(rotation.first_row, translation.x),
            row(rotation.second_row, translation.y),
            row(rotation.third_row, translation.z),
        )
    }

    /// Multiplies two matrices as `self * right`.
    #[must_use]
    pub fn multiply(&self, right: &Self) -> Self {
        let first = self.row_times(right, self.first_row);
        let second = self.row_times(right, self.second_row);
        let third = self.row_times(right, self.third_row);
        let fourth = self.row_times(right, self.fourth_row);

        Self::new(first, second, third, fourth)
    }

    /// Applies this matrix to `point`, dividing by the homogeneous W.
    #[must_use]
    pub fn transform_point(&self, point: Position) -> Position {
        let apply = |row: TransformRow| row.x * point.x + row.y * point.y + row.z * point.z + row.w;
        let w = apply(self.fourth_row);

        if w.abs() <= f32::EPSILON {
            return Position::new(
                apply(self.first_row),
                apply(self.second_row),
                apply(self.third_row),
            );
        }

        Position::new(
            apply(self.first_row) / w,
            apply(self.second_row) / w,
            apply(self.third_row) / w,
        )
    }

    /// Applies the upper three rows to a direction without translation.
    #[must_use]
    pub fn transform_direction(&self, direction: Direction) -> Direction {
        let apply =
            |row: TransformRow| row.x * direction.x + row.y * direction.y + row.z * direction.z;

        Direction::new(
            apply(self.first_row),
            apply(self.second_row),
            apply(self.third_row),
        )
    }

    /// Applies this matrix to every point, returning a new list.
    #[must_use]
    pub fn transform_points(&self, points: &[Position]) -> Vec<Position> {
        points
            .iter()
            .map(|point| self.transform_point(*point))
            .collect()
    }

    /// Builds one product row from `right` and a left row.
    fn row_times(&self, right: &Self, left: TransformRow) -> TransformRow {
        TransformRow::new(
            left.x * right.first_row.x
                + left.y * right.second_row.x
                + left.z * right.third_row.x
                + left.w * right.fourth_row.x,
            left.x * right.first_row.y
                + left.y * right.second_row.y
                + left.z * right.third_row.y
                + left.w * right.fourth_row.y,
            left.x * right.first_row.z
                + left.y * right.second_row.z
                + left.z * right.third_row.z
                + left.w * right.fourth_row.z,
            left.x * right.first_row.w
                + left.y * right.second_row.w
                + left.z * right.third_row.w
                + left.w * right.fourth_row.w,
        )
    }
}
