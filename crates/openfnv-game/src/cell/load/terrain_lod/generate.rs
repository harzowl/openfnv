//! Coarse terrain mesh generation from `LAND` heightfields.

use std::collections::HashMap;

use openfnv_formats::FormId;
use openfnv_formats::nif::Vector3;
use openfnv_formats::terrain::{
    GRID_SIDE, GridPoint, Quadrant, SAMPLE_SPACING, Terrain, UP_NORMAL,
};

use super::CachedTerrain;

/// Output intervals per block side.
const BLOCK_INTERVALS: i32 = 32;

/// Landscape texture repeats across one cell edge.
const TILES_PER_CELL: f32 = 16.0;

/// Inputs for one generated block.
pub(crate) struct BlockInput<'a> {
    /// Cells per side.
    pub(super) level: i32,

    /// Cells row-major from the block's south-west corner.
    pub(super) cells: &'a [Option<Terrain>],

    /// Linear mean colour for each landscape layer.
    pub(super) colors: &'a HashMap<FormId, [f32; 3]>,

    /// Height used by missing cells.
    pub(super) default_height: f32,

    /// Base texture used to tint the block.
    pub(super) texture: Option<String>,

    /// Linear mean colour of the base texture.
    pub(super) base_average: [f32; 3],
}

/// Builds one coarse terrain block from its cells.
pub(super) fn generate_block(input: &BlockInput<'_>) -> Option<CachedTerrain> {
    if input.level <= 0 || input.cells.len() < (input.level * input.level) as usize {
        return None;
    }

    let capacity = (BLOCK_INTERVALS + 1) as usize * (BLOCK_INTERVALS + 1) as usize;
    let mut positions = Vec::with_capacity(capacity);
    let mut normals = Vec::with_capacity(capacity);
    let mut uvs = Vec::with_capacity(capacity);
    let mut vertex_colors = Vec::with_capacity(capacity);

    for row in 0..=BLOCK_INTERVALS {
        for column in 0..=BLOCK_INTERVALS {
            let sample = sample(input, row, column);

            positions.push(sample.position);
            normals.push(sample.normal);
            uvs.push(sample.uv);
            vertex_colors.push(sample.color);
        }
    }

    let indices = openfnv_engine::terrain_indices(BLOCK_INTERVALS as u32);

    Some(CachedTerrain {
        positions,
        normals,
        uvs,
        colors: vertex_colors,
        indices,
        texture: input.texture.clone(),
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
fn sample(input: &BlockInput<'_>, row: i32, column: i32) -> Sample {
    let (cell_column, local_column) = split(column * input.level, input.level);
    let (cell_row, local_row) = split(row * input.level, input.level);
    let terrain = &input.cells[(cell_row * input.level + cell_column) as usize];

    let point = GridPoint::new(local_row, local_column);
    let height = terrain
        .as_ref()
        .and_then(|terrain| terrain.height_at(point))
        .unwrap_or(input.default_height);
    let normal = terrain
        .as_ref()
        .map(|terrain| terrain.normal_at(point))
        .unwrap_or(UP_NORMAL);
    let tint = terrain.as_ref().map_or([1.0; 4], |terrain| {
        vertex_color(
            terrain,
            local_row,
            local_column,
            input.colors,
            input.base_average,
        )
    });

    let x = column as f32 * input.level as f32 * SAMPLE_SPACING;
    let y = row as f32 * input.level as f32 * SAMPLE_SPACING;
    let position = Vector3 { x, y, z: height };
    let tile = TILES_PER_CELL / 4096.0;
    let uv = [x * tile, y * tile];

    Sample {
        position: [position.x, position.y, position.z],
        normal: [normal.x, normal.y, normal.z],
        uv,
        color: tint,
    }
}

/// Builds the macro colour tint for one coarse vertex.
fn vertex_color(
    terrain: &Terrain,
    row: usize,
    column: usize,
    colors: &HashMap<FormId, [f32; 3]>,
    base_average: [f32; 3],
) -> [f32; 4] {
    let quadrant_x = (column / 16).min(1);
    let quadrant_y = (row / 16).min(1);
    let index = (quadrant_y * 2 + quadrant_x) as u8;
    let Some(quadrant) = Quadrant::from_index(index).and_then(|quadrant| {
        terrain
            .quadrants
            .iter()
            .find(|entry| entry.quadrant == quadrant)
    }) else {
        return [1.0; 4];
    };

    let weight_column = column.saturating_sub(quadrant_x * 16).min(16);
    let weight_row = row.saturating_sub(quadrant_y * 16).min(16);
    let weight_index = (weight_row * 17 + weight_column) as u16;
    let mut base_weight = 1.0;
    let mut blended = [0.0; 3];

    for layer in &quadrant.alpha_layers {
        let weight = layer
            .weights
            .iter()
            .find(|weight| weight.position == weight_index)
            .map_or(0.0, |weight| weight.weight);
        base_weight -= weight;

        if let Some(color) = colors.get(&layer.texture.texture) {
            add_scaled(&mut blended, *color, weight);
        }
    }

    let base_color = quadrant
        .base_texture
        .as_ref()
        .and_then(|layer| colors.get(&layer.texture).copied())
        .unwrap_or(base_average);
    add_scaled(&mut blended, base_color, base_weight.max(0.0));

    let vertex = terrain.color_at(GridPoint::new(row, column));
    blended[0] *= vertex.red;
    blended[1] *= vertex.green;
    blended[2] *= vertex.blue;

    [
        tint_channel(blended[0], base_average[0]),
        tint_channel(blended[1], base_average[1]),
        tint_channel(blended[2], base_average[2]),
        1.0,
    ]
}

/// Adds one weighted colour into an accumulator.
fn add_scaled(target: &mut [f32; 3], color: [f32; 3], weight: f32) {
    target[0] += color[0] * weight;
    target[1] += color[1] * weight;
    target[2] += color[2] * weight;
}

/// Converts one blended channel into a multiplier over the base texture.
fn tint_channel(blended: f32, base: f32) -> f32 {
    (blended / base.max(0.05)).clamp(0.0, 2.0)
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
        let input = BlockInput {
            level: 4,
            cells: &cells,
            colors: &HashMap::new(),
            default_height: 0.0,
            texture: Some("textures\\landscape\\test.dds".into()),
            base_average: [1.0; 3],
        };
        let block = generate_block(&input).expect("block");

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
        let input = BlockInput {
            level: 4,
            cells: &cells,
            colors: &HashMap::new(),
            default_height: -2048.0,
            texture: None,
            base_average: [1.0; 3],
        };
        let block = generate_block(&input).expect("block");

        assert!(
            block
                .positions
                .iter()
                .all(|position| position[2] == -2048.0)
        );
    }
}
