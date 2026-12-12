//! Quadtree selection of distant terrain chunks.

use std::sync::Arc;

use bevy::prelude::Vec3;
use openfnv_formats::terrain::{CELL_SIZE, DlodSettings};

use super::super::super::target::CellCoord;
use super::super::terrain_lod::{TerrainBlock, TerrainLodCache};
use super::LOD_Z_OFFSET;
use super::LodRequest;
use super::types::{ChunkMask, DrawnCells, Filter, LodKind};

/// Terrain LOD levels, finest first.
const LEVELS: [i32; 4] = [4, 8, 16, 32];

/// Level-4 and level-8 chunks cover this radius, in game units.
const NEAR_DISTANCE: f32 = 80_000.0;

/// Coarser chunks split while the view is nearer than this times their side.
const SPLIT_MULT: f32 = 1.75;

/// Terrain stops here, in game units.
///
/// The calibrated value from the reference 64-bit engine. No shipped INI file
/// names it; it matches the original skyline at one long view.
const FAR_DISTANCE: f32 = 250_000.0;

/// Returns the visible terrain blocks for one cell, nearest first.
///
/// Levels above 8 stay on the shipped NIF path until their cached-height
/// builder lands.
pub(super) fn visible_blocks(
    source: &openfnv_formats::asset::AssetSource,
    world: &str,
    coord: CellCoord,
) -> Vec<TerrainBlock> {
    let Some(settings) = super::load_settings(source, world) else {
        return Vec::new();
    };
    let mut blocks: Vec<TerrainBlock> = chunks(settings, coord)
        .into_iter()
        .filter(|(level, _, _)| *level <= 8)
        .map(|(level, x, y)| TerrainBlock {
            world: world.to_string(),
            level,
            base: (x, y),
        })
        .collect();

    blocks.sort_by(|a, b| {
        distance2(coord, a.level, a.base.0, a.base.1)
            .total_cmp(&distance2(coord, b.level, b.base.0, b.base.1))
    });

    blocks
}

/// Returns the level-4 block base that contains one cell.
pub(super) fn level4_base(
    source: &openfnv_formats::asset::AssetSource,
    world: &str,
    coord: CellCoord,
) -> Option<(i32, i32)> {
    let settings = super::load_settings(source, world)?;
    let level = LEVELS[0];
    let origin = (
        i32::from(settings.south_west.0),
        i32::from(settings.south_west.1),
    );

    Some((
        align(coord.x, origin.0, level),
        align(coord.y, origin.1, level),
    ))
}

/// Builds the terrain chunks for one cell, farthest first.
pub(super) fn requests(
    world: &str,
    settings: DlodSettings,
    drawn: &Arc<DrawnCells>,
    coord: CellCoord,
    cache: &TerrainLodCache,
) -> Vec<LodRequest> {
    let _span = tracing::info_span!("lod_requests").entered();
    chunks(settings, coord)
        .into_iter()
        .map(|(level, x, y)| request(world, level, (x, y), drawn, cache))
        .collect()
}

/// Selects the visible terrain quadtree leaves, farthest first.
fn chunks(settings: DlodSettings, coord: CellCoord) -> Vec<(i32, i32, i32)> {
    let mut chunks = Vec::new();
    let top = LEVELS[LEVELS.len() - 1];
    let origin = (
        i32::from(settings.south_west.0),
        i32::from(settings.south_west.1),
    );
    let radius = (FAR_DISTANCE / CELL_SIZE).ceil() as i32 + top;

    for x in (align(coord.x - radius, origin.0, top)..=coord.x + radius).step_by(top as usize) {
        for y in (align(coord.y - radius, origin.1, top)..=coord.y + radius).step_by(top as usize) {
            visit(settings, coord, (top, x, y), &mut chunks);
        }
    }

    chunks.sort_by(|a, b| {
        distance2(coord, b.0, b.1, b.2).total_cmp(&distance2(coord, a.0, a.1, a.2))
    });

    chunks
}

/// Adds the visible leaves below one chunk.
fn visit(
    settings: DlodSettings,
    coord: CellCoord,
    chunk: (i32, i32, i32),
    out: &mut Vec<(i32, i32, i32)>,
) {
    let (level, x, y) = chunk;
    let distance = distance2(coord, level, x, y);

    if distance >= FAR_DISTANCE * FAR_DISTANCE {
        return;
    }

    let split = NEAR_DISTANCE.max(SPLIT_MULT * level as f32 * CELL_SIZE);

    if level > LEVELS[0] && distance < split * split {
        let half = level / 2;

        for (dx, dy) in [(0, 0), (half, 0), (0, half), (half, half)] {
            visit(settings, coord, (half, x + dx, y + dy), out);
        }
    } else if settings.contains(x, y) {
        out.push(chunk);
    }
}

/// The first cell of the level-`level` chunk that holds `cell`.
fn align(cell: i32, origin: i32, level: i32) -> i32 {
    origin + (cell - origin).div_euclid(level) * level
}

/// Squared distance from a cell centre to a chunk square, in game units.
fn distance2(coord: CellCoord, level: i32, x: i32, y: i32) -> f32 {
    super::types::square_distance2(coord, (x, y), level)
}

/// Builds one terrain request.
fn request(
    world: &str,
    level: i32,
    coord: (i32, i32),
    drawn: &Arc<DrawnCells>,
    cache: &TerrainLodCache,
) -> LodRequest {
    let (x, y) = coord;
    let block = TerrainBlock {
        world: world.to_string(),
        level,
        base: coord,
    };
    let generated = cache.has_block(&block);

    LodRequest {
        path: if generated {
            TerrainLodCache::block_key(&block)
        } else {
            format!("meshes\\landscape\\lod\\{world}\\{world}.level{level}.x{x}.y{y}.nif")
        },
        extra: Vec3::new(0.0, LOD_Z_OFFSET, 0.0),
        filter: Filter {
            kind: LodKind::Terrain,
            mask: ChunkMask::new(coord, level, drawn),
        },
        fade_in: false,
        replace: None,
        generated: generated.then_some(block),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    fn settings() -> DlodSettings {
        DlodSettings {
            min_level: 4,
            max_level: 32,
            root_level: 128,
            south_west: (-64, -64),
            north_east: (63, 63),
            block_level: 4,
        }
    }

    #[test]
    fn near_terrain_uses_the_fine_level() {
        let coord = CellCoord::new(0, 0);
        let chunks = chunks(settings(), coord);
        let fine = chunks.iter().filter(|chunk| chunk.0 == 4).count();

        assert!(fine > 0);

        for &(level, x, y) in &chunks {
            if level == 4 {
                // A split parent draws all four children, so a fine chunk can
                // sit up to the parent's diagonal past the near threshold.
                let limit = NEAR_DISTANCE * 1.5;

                assert!(distance2(coord, level, x, y) < limit * limit);
            }
        }
    }

    #[test]
    fn terrain_reaches_the_far_limit_with_coarser_levels() {
        let coord = CellCoord::new(0, 0);
        let chunks = chunks(settings(), coord);

        for level in [8, 16] {
            assert!(chunks.iter().any(|chunk| chunk.0 == level));
        }

        let farthest = chunks
            .iter()
            .map(|&(level, x, y)| distance2(coord, level, x, y).sqrt())
            .fold(0.0, f32::max);

        assert!(farthest > 200_000.0);

        for &(level, x, y) in &chunks {
            assert!(distance2(coord, level, x, y) < FAR_DISTANCE * FAR_DISTANCE);
        }
    }

    #[test]
    fn chunks_do_not_overlap() {
        let chunks = chunks(settings(), CellCoord::new(0, 0));
        let mut cells = BTreeSet::new();
        let mut total = 0;

        for (level, x, y) in chunks {
            total += (level * level) as usize;

            for dx in 0..level {
                for dy in 0..level {
                    cells.insert((x + dx, y + dy));
                }
            }
        }

        assert_eq!(cells.len(), total);
    }
}
