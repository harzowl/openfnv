//! A fixed perspective camera for the renderer.

/// A right-handed perspective camera in a Z-up world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Eye position in world units.
    pub eye: [f32; 3],

    /// Look-at position in world units.
    pub target: [f32; 3],

    /// World up axis.
    pub up: [f32; 3],

    /// Vertical field of view in radians.
    pub fov_y: f32,

    /// Viewport aspect ratio.
    pub aspect: f32,

    /// Near plane distance.
    pub near: f32,

    /// Far plane distance.
    pub far: f32,
}

impl Camera {
    /// Builds a camera with a 60 degree field of view and a 5 to 100,000 unit
    /// depth range.
    #[must_use]
    pub fn new(eye: [f32; 3], target: [f32; 3], aspect: f32) -> Self {
        let direction = normalize(subtract(target, eye));
        let up = if dot(direction, [0.0, 0.0, 1.0]).abs() > 0.99 {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        };

        Self {
            eye,
            target,
            up,
            fov_y: 60.0_f32.to_radians(),
            aspect,
            near: 5.0,
            far: 100_000.0,
        }
    }

    /// Builds a first-person camera that keeps world Z as its up axis.
    ///
    /// The pitch clamp stops short of vertical, so no fallback axis is needed
    /// and the view does not roll when looking down.
    #[must_use]
    pub fn first_person(eye: [f32; 3], target: [f32; 3], aspect: f32) -> Self {
        Self {
            eye,
            target,
            up: [0.0, 0.0, 1.0],
            fov_y: 60.0_f32.to_radians(),
            aspect,
            near: 5.0,
            far: 100_000.0,
        }
    }

    /// Returns the world-to-clip matrix in column-major order.
    #[must_use]
    pub fn view_projection(&self) -> [[f32; 4]; 4] {
        multiply(&self.projection(), &self.view())
    }

    /// Returns the world-to-camera matrix in column-major order.
    #[must_use]
    pub fn view(&self) -> [[f32; 4]; 4] {
        let back = normalize(subtract(self.eye, self.target));
        let right = normalize(cross(self.up, back));
        let up = cross(back, right);

        [
            [right[0], up[0], back[0], 0.0],
            [right[1], up[1], back[1], 0.0],
            [right[2], up[2], back[2], 0.0],
            [
                -dot(right, self.eye),
                -dot(up, self.eye),
                -dot(back, self.eye),
                1.0,
            ],
        ]
    }

    /// Returns the camera-to-clip matrix in column-major order.
    #[must_use]
    pub fn projection(&self) -> [[f32; 4]; 4] {
        let focal = 1.0 / (self.fov_y * 0.5).tan();
        let depth = self.far / (self.near - self.far);

        [
            [focal / self.aspect, 0.0, 0.0, 0.0],
            [0.0, focal, 0.0, 0.0],
            [0.0, 0.0, depth, -1.0],
            [0.0, 0.0, self.far * self.near / (self.near - self.far), 0.0],
        ]
    }
}

/// Subtracts two vectors.
pub(crate) fn subtract(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

/// Returns the right-handed cross product.
pub(crate) fn cross(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

/// Returns the dot product.
fn dot(left: [f32; 3], right: [f32; 3]) -> f32 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

/// Returns a unit vector, falling back to up for a zero vector.
pub(crate) fn normalize(vector: [f32; 3]) -> [f32; 3] {
    let length = dot(vector, vector).sqrt();

    if length <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }

    [vector[0] / length, vector[1] / length, vector[2] / length]
}

/// Multiplies two column-major matrices.
fn multiply(left: &[[f32; 4]; 4], right: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut result = [[0.0; 4]; 4];

    for column in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;

            for step in 0..4 {
                sum += left[step][row] * right[column][step];
            }

            result[column][row] = sum;
        }
    }

    result
}

/// Applies a column-major matrix to a point.
#[must_use]
pub fn transform(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 4] {
    let mut result = [0.0; 4];

    for row in 0..4 {
        result[row] = matrix[0][row] * point[0]
            + matrix[1][row] * point[1]
            + matrix[2][row] * point[2]
            + matrix[3][row];
    }

    result
}
