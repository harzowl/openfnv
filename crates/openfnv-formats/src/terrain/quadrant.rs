//! The four terrain quadrants and their grid layout.

use crate::esm::Vector3;

use super::grid::{CELL_HALF_SIZE, GridPoint};

/// The number of quadrants along one cell axis.
const QUADRANT_AXIS: usize = 2;

/// The number of quadrants in one exterior cell.
pub const QUADRANT_COUNT: usize = QUADRANT_AXIS * QUADRANT_AXIS;

/// The number of sample intervals along one quadrant edge.
pub const QUADRANT_STRIDE: usize = 16;

/// The number of samples along one quadrant edge, including the shared edge.
pub const QUADRANT_SAMPLE_SIDE: usize = QUADRANT_STRIDE + 1;

/// The number of samples in one quadrant patch.
pub const QUADRANT_SAMPLE_COUNT: usize = QUADRANT_SAMPLE_SIDE * QUADRANT_SAMPLE_SIDE;

/// A quarter of an exterior cell's terrain grid.
///
/// Quadrants are numbered `q = quad_y * 2 + quad_x`, with `quad_x = q % 2` and
/// `quad_y = q / 2`. Each one is a 17x17 patch with 16 sample intervals per axis;
/// the outer row and column are shared with the neighbouring quadrant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quadrant {
    /// West and south quadrant, `q = 0`.
    BottomLeft,

    /// East and south quadrant, `q = 1`.
    BottomRight,

    /// West and north quadrant, `q = 2`.
    TopLeft,

    /// East and north quadrant, `q = 3`.
    TopRight,
}

impl Quadrant {
    /// The quadrant index for the bottom-left patch.
    const BOTTOM_LEFT_INDEX: u8 = 0;

    /// The quadrant index for the bottom-right patch.
    const BOTTOM_RIGHT_INDEX: u8 = 1;

    /// The quadrant index for the top-left patch.
    const TOP_LEFT_INDEX: u8 = 2;

    /// The quadrant index for the top-right patch.
    const TOP_RIGHT_INDEX: u8 = 3;

    /// The highest valid raw quadrant index.
    pub const MAX_INDEX: u8 = Self::TOP_RIGHT_INDEX;

    /// Every quadrant in index order.
    pub const ALL: [Self; QUADRANT_COUNT] = [
        Self::BottomLeft,
        Self::BottomRight,
        Self::TopLeft,
        Self::TopRight,
    ];

    /// Converts a raw quadrant byte, rejecting values outside 0..3.
    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            Self::BOTTOM_LEFT_INDEX => Some(Self::BottomLeft),
            Self::BOTTOM_RIGHT_INDEX => Some(Self::BottomRight),
            Self::TOP_LEFT_INDEX => Some(Self::TopLeft),
            Self::TOP_RIGHT_INDEX => Some(Self::TopRight),
            _ => None,
        }
    }

    /// Returns the raw quadrant index used by the format.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::BottomLeft => Self::BOTTOM_LEFT_INDEX as usize,
            Self::BottomRight => Self::BOTTOM_RIGHT_INDEX as usize,
            Self::TopLeft => Self::TOP_LEFT_INDEX as usize,
            Self::TopRight => Self::TOP_RIGHT_INDEX as usize,
        }
    }

    /// Returns the `XCLC` bit that hides this quadrant.
    #[must_use]
    pub const fn hidden_flag(self) -> u32 {
        1 << self.index()
    }

    /// Returns whether the low `XCLC` flags hide this quadrant.
    #[must_use]
    pub const fn is_hidden(self, flags: u32) -> bool {
        flags & self.hidden_flag() != 0
    }

    /// Returns the first sample of this quadrant in the cell-wide grid.
    #[must_use]
    pub const fn start(self) -> GridPoint {
        let column = (self.index() % QUADRANT_AXIS) * QUADRANT_STRIDE;
        let row = (self.index() / QUADRANT_AXIS) * QUADRANT_STRIDE;

        GridPoint { row, column }
    }

    /// Returns this quadrant's origin relative to the cell centre.
    ///
    /// The cell centre is `(2048, 2048)` in cell-local coordinates, so the
    /// bottom-left quadrant starts at `(-2048, -2048)` from that centre.
    #[must_use]
    pub const fn local_origin(self) -> Vector3 {
        let x = (self.index() % QUADRANT_AXIS) as f32 * CELL_HALF_SIZE - CELL_HALF_SIZE;
        let y = (self.index() / QUADRANT_AXIS) as f32 * CELL_HALF_SIZE - CELL_HALF_SIZE;

        Vector3 { x, y, z: 0.0 }
    }
}
