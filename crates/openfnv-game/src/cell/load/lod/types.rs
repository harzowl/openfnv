//! Shared LOD planning types.

use std::collections::BTreeSet;
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_formats::terrain::CELL_SIZE;

use super::super::super::target::CellCoord;

/// Marks a spawned distant chunk.
#[derive(Debug, Clone, Copy, Default, Component)]
pub(crate) struct LodTerrain;

/// Cells whose full-detail terrain is fully drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DrawnCells {
    /// The drawn cell coordinates.
    cells: BTreeSet<(i32, i32)>,
}

impl DrawnCells {
    /// Builds the set from cell coordinates.
    pub(crate) fn new(cells: impl IntoIterator<Item = (i32, i32)>) -> Self {
        Self {
            cells: cells.into_iter().collect(),
        }
    }

    /// Returns whether a cell is fully drawn.
    pub(crate) fn contains(&self, x: i32, y: i32) -> bool {
        self.cells.contains(&(x, y))
    }

    /// Returns whether the two sets differ inside one chunk.
    ///
    /// Comparing only the chunk's own cells keeps a cell completing elsewhere
    /// from rebuilding every overlapping LOD block.
    pub(crate) fn differs_in(&self, other: &Self, base: (i32, i32), level: i32) -> bool {
        let level = level.max(1);

        (base.0..base.0 + level)
            .any(|x| (base.1..base.1 + level).any(|y| self.contains(x, y) != other.contains(x, y)))
    }
}

/// Squared distance from a cell centre to a level square, in game units.
pub(super) fn square_distance2(coord: CellCoord, base: (i32, i32), level: i32) -> f32 {
    let size = level as f32 * CELL_SIZE;
    let min_x = base.0 as f32 * CELL_SIZE;
    let min_y = base.1 as f32 * CELL_SIZE;
    let max_x = min_x + size;
    let max_y = min_y + size;
    let point_x = (coord.x as f32 + 0.5) * CELL_SIZE;
    let point_y = (coord.y as f32 + 0.5) * CELL_SIZE;
    let gap_x = (min_x - point_x).max(point_x - max_x).max(0.0);
    let gap_y = (min_y - point_y).max(point_y - max_y).max(0.0);

    gap_x * gap_x + gap_y * gap_y
}

/// Object-block coordinates grouped by load tier.
#[derive(Clone, Default)]
pub(super) struct BlockSets {
    /// Full object blocks.
    pub(super) full: BTreeSet<(i32, i32)>,

    /// High-priority long-range object blocks.
    pub(super) high: BTreeSet<(i32, i32)>,
}

/// One object-LOD block to load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Block {
    /// South-west cell X.
    pub(super) x: i32,

    /// South-west cell Y.
    pub(super) y: i32,

    /// Whether this is the high-priority variant.
    pub(super) high: bool,
}

/// Whether a distant chunk is terrain or a segmented object block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LodKind {
    /// Monolithic terrain chunk.
    Terrain,

    /// `BSSegmentedTriShape` object block.
    Object,
}

/// One spawned LOD chunk.
#[derive(Component)]
pub(crate) struct LodChunk {
    /// NIF path, used as the chunk identity.
    pub(crate) path: String,

    /// South-west cell of the chunk.
    pub(crate) base: (i32, i32),

    /// Cells per side.
    pub(crate) level: i32,

    /// Chunk kind.
    pub(crate) kind: LodKind,

    /// Fully drawn cells used by the current mesh.
    pub(crate) loaded: Arc<DrawnCells>,
}

/// How a LOD chunk takes part in a crossfade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LodFadeState {
    /// Fully drawn.
    Active,

    /// Fading in after a level change.
    Entering,

    /// Fading out before it is despawned.
    Leaving,
}

/// A chunk's crossfade state.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct LodFade {
    /// Crossfade role.
    pub(crate) state: LodFadeState,

    /// Whether this chunk joined the running crossfade.
    ///
    /// Chunks spawned while another crossfade is running start invisible and
    /// wait for the next transition, so old and new versions fade together.
    pub(crate) participating: bool,

    /// Face mode to restore after fading.
    pub(crate) original_mode: AlphaMode,

    /// Base alpha to restore after fading.
    pub(crate) original_alpha: f32,
}

/// The cells one chunk filters against.
#[derive(Debug, Clone)]
pub(crate) struct ChunkMask {
    /// South-west cell of the chunk.
    pub(crate) base: (i32, i32),

    /// Cells per chunk.
    pub(crate) level: i32,

    /// Fully drawn cells.
    pub(crate) drawn: Arc<DrawnCells>,
}

impl ChunkMask {
    /// Builds a mask for one chunk.
    pub(crate) fn new(base: (i32, i32), level: i32, drawn: &Arc<DrawnCells>) -> Self {
        Self {
            base,
            level,
            drawn: Arc::clone(drawn),
        }
    }
}

/// One LOD mesh filter.
#[derive(Debug, Clone)]
pub(crate) struct Filter {
    /// Terrain chunk or segmented object block.
    pub(crate) kind: LodKind,

    /// Cells this chunk covers and the drawn cells it drops.
    pub(crate) mask: ChunkMask,
}

impl Filter {
    /// South-west cell of the chunk.
    pub(crate) fn base(&self) -> (i32, i32) {
        self.mask.base
    }

    /// Cells per side.
    pub(crate) fn level(&self) -> i32 {
        self.mask.level
    }

    /// Fully drawn cells.
    pub(crate) fn drawn(&self) -> &Arc<DrawnCells> {
        &self.mask.drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_ignores_changes_outside_its_own_cells() {
        let old = DrawnCells::new([(0, 0)]);
        let new = DrawnCells::new([(0, 0), (5, 5)]);

        assert!(!old.differs_in(&new, (0, 0), 1));
        assert!(old.differs_in(&new, (5, 5), 1));
        assert!(old.differs_in(&new, (0, 0), 6));
    }
}
