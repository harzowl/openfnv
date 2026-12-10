//! Small vector and transform types for the Bevy-free NIF layer.

/// A two-component vector used for texture coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2 {
    /// Horizontal component.
    pub x: f32,

    /// Vertical component.
    pub y: f32,
}

/// A three-component vector in NIF space.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 {
    /// X component.
    pub x: f32,

    /// Y component.
    pub y: f32,

    /// Z component.
    pub z: f32,
}

impl Vector3 {
    /// The zero vector.
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// Builds a vector from three components.
    #[must_use]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Adds two vectors.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    /// Subtracts `other` from `self`.
    #[must_use]
    pub fn subtract(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    /// Multiplies every component by a scalar.
    #[must_use]
    pub fn multiply_scalar(self, scalar: f32) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }

    /// Returns the dot product.
    #[must_use]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Returns the cross product.
    #[must_use]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Returns the Euclidean length.
    #[must_use]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Returns a unit vector, or the zero vector when the input is degenerate.
    #[must_use]
    pub fn normalized(self) -> Self {
        let length = self.length();

        if length > f32::EPSILON {
            self.multiply_scalar(1.0 / length)
        } else {
            Self::ZERO
        }
    }
}

/// A four-component colour in linear float form.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Red channel.
    pub red: f32,

    /// Green channel.
    pub green: f32,

    /// Blue channel.
    pub blue: f32,

    /// Alpha channel.
    pub alpha: f32,
}

impl Color {
    /// The opaque white default used when a mesh has no vertex colours.
    pub const WHITE: Self = Self {
        red: 1.0,
        green: 1.0,
        blue: 1.0,
        alpha: 1.0,
    };
}

/// A 3x3 rotation matrix.
///
/// The file stores nine floats in OpenGL column-major order. Keeping them as
/// three column vectors makes the matrix-vector product a plain sum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix3 {
    /// The first column.
    pub first: Vector3,

    /// The second column.
    pub second: Vector3,

    /// The third column.
    pub third: Vector3,
}

impl Matrix3 {
    /// The identity matrix.
    pub const IDENTITY: Self = Self {
        first: Vector3::new(1.0, 0.0, 0.0),
        second: Vector3::new(0.0, 1.0, 0.0),
        third: Vector3::new(0.0, 0.0, 1.0),
    };

    /// Builds a matrix from the nine floats in file row order.
    ///
    /// The file stores rows; [`Self`] stores columns. Keeping the conversion
    /// here means every matrix read from a NIF is transposed exactly once.
    #[must_use]
    pub const fn from_file(values: [f32; 9]) -> Self {
        Self {
            first: Vector3::new(values[0], values[3], values[6]),
            second: Vector3::new(values[1], values[4], values[7]),
            third: Vector3::new(values[2], values[5], values[8]),
        }
    }

    /// Rotates a vector.
    #[must_use]
    pub fn multiply_vector(self, vector: Vector3) -> Vector3 {
        self.first
            .multiply_scalar(vector.x)
            .plus(self.second.multiply_scalar(vector.y))
            .plus(self.third.multiply_scalar(vector.z))
    }

    /// Multiplies two matrices.
    #[must_use]
    pub fn multiply_matrix(self, other: Self) -> Self {
        Self {
            first: self.multiply_vector(other.first),
            second: self.multiply_vector(other.second),
            third: self.multiply_vector(other.third),
        }
    }
}

impl Default for Matrix3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// A NIF local or world transform: translation, rotation, and uniform scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// Translation in parent space.
    pub translation: Vector3,

    /// Rotation in parent space.
    pub rotation: Matrix3,

    /// Uniform scale.
    pub scale: f32,
}

impl Transform {
    /// The identity transform.
    pub const IDENTITY: Self = Self {
        translation: Vector3::ZERO,
        rotation: Matrix3::IDENTITY,
        scale: 1.0,
    };

    /// Composes a parent transform with a child transform.
    ///
    /// The format applies scale before rotation and translation, so the child's
    /// translation is scaled and rotated by the parent before it is added.
    #[must_use]
    pub fn compose(parent: Self, child: Self) -> Self {
        let rotated = parent
            .rotation
            .multiply_vector(child.translation.multiply_scalar(parent.scale));

        Self {
            translation: parent.translation.plus(rotated),
            rotation: parent.rotation.multiply_matrix(child.rotation),
            scale: parent.scale * child.scale,
        }
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// An authored tangent and its matching bitangent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tangent {
    /// The tangent vector.
    pub tangent: Vector3,

    /// The bitangent vector.
    pub bitangent: Vector3,
}

/// An axis-aligned bounding box in NIF space.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Aabb {
    /// Minimum corner.
    pub min: Vector3,

    /// Maximum corner.
    pub max: Vector3,
}

impl Aabb {
    /// Builds the bounds of a position list.
    ///
    /// An empty list produces a zero-sized box at the origin.
    #[must_use]
    pub fn from_positions(positions: &[Vector3]) -> Self {
        let Some(first) = positions.first() else {
            return Self {
                min: Vector3::ZERO,
                max: Vector3::ZERO,
            };
        };

        let mut min = *first;
        let mut max = *first;

        for position in &positions[1..] {
            min = Vector3::new(
                min.x.min(position.x),
                min.y.min(position.y),
                min.z.min(position.z),
            );
            max = Vector3::new(
                max.x.max(position.x),
                max.y.max(position.y),
                max.z.max(position.z),
            );
        }

        Self { min, max }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_rows_become_columns() {
        let matrix = Matrix3::from_file([0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, -1.0, 0.0]);

        assert_eq!(
            matrix.multiply_vector(Vector3::new(1.0, 0.0, 0.0)),
            Vector3::new(0.0, -1.0, 0.0)
        );
        assert_eq!(
            matrix.multiply_vector(Vector3::new(0.0, 0.0, 1.0)),
            Vector3::new(1.0, 0.0, 0.0)
        );
    }
}
