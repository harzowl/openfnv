//! Shared LOD planning types.

use std::collections::BTreeSet;
use std::sync::Arc;

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use openfnv_formats::nif::{NifMesh, NifSegment};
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

    /// Returns whether a level block contains any drawn cell.
    pub(crate) fn overlaps(&self, base: (i32, i32), level: i32) -> bool {
        let level = level.max(1);

        self.cells.iter().any(|&(x, y)| {
            (base.0..base.0 + level).contains(&x) && (base.1..base.1 + level).contains(&y)
        })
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

    /// Fully drawn cells used by the current mesh.
    pub(crate) loaded: Arc<DrawnCells>,
}

impl LodChunk {
    /// Returns whether the chunk overlaps any fully drawn cell.
    pub(crate) fn overlaps(&self, drawn: &DrawnCells) -> bool {
        drawn.overlaps(self.base, self.level)
    }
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

/// A chunk's crossfade step.
#[derive(Component)]
pub(crate) struct LodFade {
    /// Crossfade role.
    pub(crate) state: LodFadeState,

    /// Dither step, 0 hidden to 16 fully drawn.
    pub(crate) step: u8,

    /// Whether this chunk joined the running crossfade.
    ///
    /// Chunks spawned while another crossfade is running wait at step 0 until
    /// the next transition, so old and new versions always fade together.
    pub(crate) participating: bool,
}

/// Width of the constant dither range, far beyond any draw distance.
const DITHER_WIDTH: f32 = 1.0e8;

/// Returns a visibility range that dithers a fixed number of steps everywhere.
///
/// Bevy derives the dither level from the camera distance; a range this wide
/// keeps the level constant over the whole world, so game code can drive the
/// crossfade.
pub(crate) fn drawn_range(step: u8) -> VisibilityRange {
    let step = step.min(16);
    let offset = -(step as f32) * (DITHER_WIDTH / 16.0);

    VisibilityRange {
        start_margin: offset..offset + DITHER_WIDTH,
        end_margin: 2.0 * DITHER_WIDTH..3.0 * DITHER_WIDTH,
        use_aabb: false,
    }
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

/// A visible range that never crossfades, so the mesh keeps the normal pipeline.
pub(crate) fn at_rest_range() -> VisibilityRange {
    VisibilityRange::abrupt(0.0, f32::MAX)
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

    /// CPU mirror of Bevy's visibility range dither level.
    fn level(range: &VisibilityRange, distance: f32) -> i32 {
        let (x, y, z, w) = (
            range.start_margin.start,
            range.start_margin.end,
            range.end_margin.start,
            range.end_margin.end,
        );
        let (offset, start, end) = if distance >= z {
            (0, z, w)
        } else {
            (-16, x, y)
        };

        offset + (((distance - start) / (end - start) * 16.0).round() as i32).clamp(0, 16)
    }

    /// Bevy's dither test for a pixel threshold.
    fn kept(level: i32, threshold: i32) -> bool {
        if level == 0 {
            return true;
        }

        if level <= -16 || level >= 16 {
            return false;
        }

        !((level >= 0 && level + threshold >= 16) || (level < 0 && 1 + level + threshold <= 0))
    }

    fn drawn(range: &VisibilityRange, distance: f32) -> usize {
        let level = level(range, distance);

        (0..16).filter(|threshold| kept(level, *threshold)).count()
    }

    #[test]
    fn dither_ranges_hold_their_step_at_every_distance() {
        for step in 0..=16 {
            let range = drawn_range(step);

            for distance in [0.0, 1_000.0, 50_000.0, 250_000.0, 300_000.0] {
                assert_eq!(drawn(&range, distance), step as usize, "step {step}");
            }
        }
    }
}
