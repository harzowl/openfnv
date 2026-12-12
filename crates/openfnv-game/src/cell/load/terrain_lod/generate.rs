//! Coarse terrain mesh generation from `LAND` heightfields.

use openfnv_formats::nif::Vector3;
use openfnv_formats::terrain::{
    GRID_SIDE, GridPoint, SAMPLE_SPACING, Terrain, TerrainColor, UP_NORMAL,
};

use super::CachedTerrain;

/// Output intervals per block side.
const BLOCK_INTERVALS: i32 = 32;

/// Landscape texture repeats across one cell edge.
const TILES_PER_CELL: f32 = 16.0;

/// Builds one coarse terrain block from its cells.
///
/// `cells` is row-major from the block's south-west corner. Missing cells use
/// `default_height` and a white, up-facing sample.
pub(super) fn generate_block(
    level: i32,
    cells: &[Option<Terrain>],
    default_height: f32,
    texture: Option<String>,
) -> Option<CachedTerrain> {
    if level <= 0 || cells.len() < (level * level) as usize {
        return None;
    }

    let capacity = (BLOCK_INTERVALS + 1) as usize * (BLOCK_INTERVALS + 1) as usize;
    let mut positions = Vec::with_capacity(capacity);
    let mut normals = Vec::with_capacity(capacity);
    let mut uvs = Vec::with_capacity(capacity);
    let mut colors = Vec::with_capacity(capacity);

    for row in 0..=BLOCK_INTERVALS {
        for column in 0..=BLOCK_INTERVALS {
            let sample = sample(level, cells, default_height, row, column);

            positions.push(sample.position);
            normals.push(sample.normal);
            uvs.push(sample.uv);
            colors.push(sample.color);
        }
    }

    let indices = openfnv_engine::terrain_indices(BLOCK_INTERVALS as u32);

    Some(CachedTerrain {
        positions,
        normals,
        uvs,
        colors,
        indices,
        texture,
    })
}

/// One generated vertex.
struct Sample {
    /// Bevy-space position relative to the block origin.
    position: [f32; 3],

    /// Bevy-space normal.
    normal: [f32; 3],

    /// Tiled landscape UV.
    uv: [f32; 2],

    /// Vertex colour.
    color: [f32; 4],
}

/// Samples one output vertex from the block's cells.
fn sample(
    level: i32,
    cells: &[Option<Terrain>],
    default_height: f32,
    row: i32,
    column: i32,
) -> Sample {
    let (cell_column, local_column) = split(column * level, level);
    let (cell_row, local_row) = split(row * level, level);
    let terrain = &cells[(cell_row * level + cell_column) as usize];

    let point = GridPoint::new(local_row, local_column);
    let height = terrain
        .as_ref()
        .and_then(|terrain| terrain.height_at(point))
        .unwrap_or(default_height);
    let normal = terrain
        .as_ref()
        .map(|terrain| terrain.normal_at(point))
        .unwrap_or(UP_NORMAL);
    let color = terrain
        .as_ref()
        .map(|terrain| terrain.color_at(point))
        .unwrap_or(TerrainColor::WHITE);

    let x = column as f32 * level as f32 * SAMPLE_SPACING;
    let y = row as f32 * level as f32 * SAMPLE_SPACING;
    let position = Vector3 { x, y, z: height };
    let tile = TILES_PER_CELL / 4096.0;
    let uv = [x * tile, y * tile];

    Sample {
        position: [position.x, position.y, position.z],
        normal: [normal.x, normal.y, normal.z],
        uv,
        color: [color.red, color.green, color.blue, color.alpha],
    }
}

/// Maps a block-wide grid interval to a cell and its local sample index.
fn split(global: i32, level: i32) -> (i32, usize) {
    let cell = global / (GRID_SIDE as i32 - 1);
    let local = (global % (GRID_SIDE as i32 - 1)) as usize;

    if cell >= level {
        (level - 1, GRID_SIDE - 1)
    } else {
        (cell, local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_cells_build_a_full_block() {
        let cells: Vec<_> = (0..16).map(|_| Some(Terrain::flat(0.0))).collect();
        let block = generate_block(4, &cells, 0.0, Some("textures\\landscape\\test.dds".into()))
            .expect("block");

        assert_eq!(block.positions.len(), 33 * 33);
        assert_eq!(block.indices.len(), 32 * 32 * 6);
        assert!(block.positions.iter().all(|position| position[2] == 0.0));
        assert_eq!(
            block.texture.as_deref(),
            Some("textures\\landscape\\test.dds")
        );
    }

    #[test]
    fn missing_cells_use_the_default_height() {
        let cells = vec![None; 16];
        let block = generate_block(4, &cells, -2048.0, None).expect("block");

        assert!(
            block
                .positions
                .iter()
                .all(|position| position[2] == -2048.0)
        );
    }
}
