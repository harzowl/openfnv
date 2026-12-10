//! Bounded exterior cell ring coordinates.

use super::super::target::CellCoord;

/// Radius of the loaded exterior cell ring, in cells.
///
/// A radius of four loads the 9x9 ring around the target. Full detail reaches
/// four cells in every direction, so low-detail object blocks stay farther
/// from the camera before the hand-over.
pub(super) const RADIUS: i32 = 4;

/// Counts summed across the loaded cell ring.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct RingCounts {
    /// Cells that had an exterior record at their coordinate.
    pub(super) cells: usize,

    /// Visible static references across the ring.
    pub(super) static_references: usize,

    /// Rapier colliders across the ring.
    pub(super) colliders: usize,
}

/// Returns the bounded square ring around `center`.
pub(super) fn coords(center: CellCoord, radius: i32) -> impl Iterator<Item = CellCoord> {
    (-radius..=radius).flat_map(move |dy| {
        (-radius..=radius)
            .map(move |dx| CellCoord::new(center.x.saturating_add(dx), center.y.saturating_add(dy)))
    })
}

/// Returns the squared cell distance between two coordinates.
pub(super) fn ring_distance(a: CellCoord, b: CellCoord) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);

    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_is_bounded_and_centred() {
        let ring: Vec<CellCoord> = coords(CellCoord::new(-18, 0), RADIUS).collect();

        assert_eq!(ring.len(), 81);
        assert!(ring.contains(&CellCoord::new(-18, 0)));
        assert!(ring.contains(&CellCoord::new(-22, -4)));
        assert!(ring.contains(&CellCoord::new(-14, 4)));
    }
}
