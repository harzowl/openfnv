//! Small vector helpers shared by scene extraction.

use openfnv_core::Direction;

/// Returns a unit direction, falling back to up for a zero vector.
pub(crate) fn normalize(direction: Direction) -> Direction {
    let length =
        (direction.x * direction.x + direction.y * direction.y + direction.z * direction.z).sqrt();

    if length <= f32::EPSILON {
        return Direction::new(0.0, 1.0, 0.0);
    }

    direction.scaled(1.0 / length)
}
