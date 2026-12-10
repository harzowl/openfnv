//! Shared LOD planning types.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_formats::nif::{NifMesh, NifSegment};

use super::super::super::target::CellCoord;

/// Marks a spawned distant chunk.
#[derive(Debug, Clone, Copy, Default, Component)]
pub(crate) struct LodTerrain;

/// The loaded full-detail cell rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LoadedRange {
    /// Minimum cell X.
    pub(crate) min_x: i32,

    /// Maximum cell X.
    pub(crate) max_x: i32,

    /// Minimum cell Y.
    pub(crate) min_y: i32,

    /// Maximum cell Y.
    pub(crate) max_y: i32,
}

impl LoadedRange {
    /// Builds the full-detail rectangle around the target.
    pub(crate) fn around(coord: CellCoord) -> Self {
        let radius = super::super::ring::RADIUS;

        Self {
            min_x: coord.x - radius,
            max_x: coord.x + radius,
            min_y: coord.y - radius,
            max_y: coord.y + radius,
        }
    }

    /// Returns whether a cell is inside the full-detail rectangle.
    pub(crate) fn contains(self, x: i32, y: i32) -> bool {
        (self.min_x..=self.max_x).contains(&x) && (self.min_y..=self.max_y).contains(&y)
    }

    /// Returns whether a level block overlaps the rectangle.
    pub(crate) fn overlaps(self, base: (i32, i32), level: i32) -> bool {
        let level = level.max(1);

        base.0 <= self.max_x
            && base.0 + level > self.min_x
            && base.1 <= self.max_y
            && base.1 + level > self.min_y
    }
}

/// The level-block grid around the target cell.
#[derive(Debug, Clone, Copy)]
pub(super) struct Grid {
    /// Cells per block.
    pub(super) level: i32,

    /// South-west cell of the target block.
    pub(super) base_x: i32,

    /// South-west cell of the target block.
    pub(super) base_y: i32,
}

impl Grid {
    /// Builds the grid for one target cell and level.
    pub(super) fn new(coord: CellCoord, level: i32) -> Self {
        let level = level.max(1);

        Self {
            level,
            base_x: coord.x.div_euclid(level) * level,
            base_y: coord.y.div_euclid(level) * level,
        }
    }

    /// Returns the block at a grid offset.
    pub(super) fn block(&self, dx: i32, dy: i32) -> (i32, i32) {
        (self.base_x + dx * self.level, self.base_y + dy * self.level)
    }

    /// Returns the full-detail block, which owns the target cell.
    pub(super) fn center(&self) -> (i32, i32) {
        (self.base_x, self.base_y)
    }
}

/// Everything the LOD layer needs for one target cell.
pub(super) struct Plan {
    /// The near level-block grid.
    pub(super) grid: Grid,

    /// Full-detail cells.
    pub(super) loaded: LoadedRange,

    /// High-priority object-block coordinates.
    pub(super) high: BTreeSet<(i32, i32)>,
}

/// Whether a distant chunk is terrain or a segmented object block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LodKind {
    /// Monolithic terrain chunk.
    Terrain,

    /// `BSSegmentedTriShape` object block.
    Object,
}

/// Original LOD geometry kept so one chunk can be re-filtered in place.
#[derive(Component)]
pub(crate) struct LodChunk {
    /// NIF path, used as the chunk identity.
    pub(crate) path: String,

    /// Unfiltered geometry.
    pub(crate) mesh: NifMesh,

    /// Per-cell segments for object blocks.
    pub(crate) segments: Vec<NifSegment>,

    /// South-west cell of the chunk.
    pub(crate) base: (i32, i32),

    /// Cells per side.
    pub(crate) level: i32,

    /// Chunk kind.
    pub(crate) kind: LodKind,

    /// Loaded rectangle used by the current mesh.
    pub(crate) loaded: LoadedRange,
}

impl LodChunk {
    /// Returns whether the chunk overlaps a loaded rectangle.
    pub(crate) fn overlaps(&self, loaded: LoadedRange) -> bool {
        loaded.overlaps(self.base, self.level)
    }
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

/// One LOD mesh filter.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Filter {
    /// Monolithic terrain: drop triangles whose centroid cell is loaded.
    Terrain {
        /// South-west cell of the chunk.
        base: (i32, i32),

        /// Cells per chunk.
        level: i32,

        /// Full-detail cells.
        loaded: LoadedRange,
    },

    /// Segmented object block: drop loaded cell segments.
    Object {
        /// South-west cell of the chunk.
        base: (i32, i32),

        /// Cells per chunk.
        level: i32,

        /// Full-detail cells.
        loaded: LoadedRange,
    },
}

impl Filter {
    /// South-west cell of the chunk.
    pub(crate) fn base(self) -> (i32, i32) {
        match self {
            Self::Terrain { base, .. } | Self::Object { base, .. } => base,
        }
    }

    /// Cells per side.
    pub(crate) fn level(self) -> i32 {
        match self {
            Self::Terrain { level, .. } | Self::Object { level, .. } => level,
        }
    }

    /// Full-detail cells.
    pub(crate) fn loaded(self) -> LoadedRange {
        match self {
            Self::Terrain { loaded, .. } | Self::Object { loaded, .. } => loaded,
        }
    }

    /// Chunk kind.
    pub(crate) fn kind(self) -> LodKind {
        match self {
            Self::Terrain { .. } => LodKind::Terrain,
            Self::Object { .. } => LodKind::Object,
        }
    }
}
