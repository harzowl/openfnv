//! Small vector helpers shared by scene extraction.

/// Right-handed cross product used by the camera basis.
pub(crate) fn cross(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

/// Returns a unit vector, falling back to up for a zero vector.
pub(crate) fn normalize(vector: [f32; 3]) -> [f32; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();

    if length <= f32::EPSILON {
        return [0.0, 1.0, 0.0];
    }

    [vector[0] / length, vector[1] / length, vector[2] / length]
}
