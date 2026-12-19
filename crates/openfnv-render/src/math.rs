//! Small vector helpers shared by scene extraction.

use openfnv_core::Direction;

/// Returns a unit direction, falling back to up for a zero vector.
pub(crate) fn normalize(direction: Direction) -> Direction {
    direction.normalized()
}
