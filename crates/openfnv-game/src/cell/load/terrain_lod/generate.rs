//! Coarse terrain mesh generation from `LAND` heightfields.

use std::collections::HashMap;

use openfnv_formats::FormId;
use openfnv_formats::nif::Vector3;
use openfnv_formats::terrain::{
    CELL_SIZE, GRID_SIDE, GridPoint, Quadrant, SAMPLE_SPACING, Terrain, TerrainColor,
    TerrainQuadrant, UP_NORMAL,
};

use super::CachedTerrain;

/// Grid intervals between generated LOD vertices.
const SAMPLE_STEP: i32 = 4;

/// Output intervals per cell side.
const CELL_INTERVALS: i32 = 32;

/// Weight samples per cell side.
const WEIGHT_INTERVALS: i32 = 32;

/// Number of landscape texture slots beside the base texture.
const LAYER_SLOTS: usize = 6;

/// Landscape texture repeats across one cell edge.
const TILES_PER_CELL: f32 = 16.0;

/// Inputs for one generated block.
pub(crate) struct BlockInput<'a> {
    /// Cells per side.
    pub(super) level: i32,

    /// Cells row-major from the block's south-west corner.
    pub(super) cells: &'a [Option<Terrain>],

    /// Height used by missing cells.
    pub(super) default_height: f32,

    /// Resolved path for every landscape layer.
    pub(super) paths: &'a HashMap<FormId, String>,

    /// Base texture used when no cell supplies one.
    pub(super) fallback_texture: Option<String>,
}

/// Builds one coarse terrain block from its cells.
pub(super) fn generate_block(input: &BlockInput<'_>) -> Option<CachedTerrain> {
    if input.level <= 0 || input.cells.len() < ((input.level + 1) * (input.level + 1)) as usize {
        return None;
    }

    let (texture, layers) = select_layers(input);
    let intervals = input.level * (CELL_INTERVALS / SAMPLE_STEP);
    let capacity = (intervals + 1) as usize * (intervals + 1) as usize;
    let mut positions = Vec::with_capacity(capacity);
    let mut normals = Vec::with_capacity(capacity);
    let mut uvs = Vec::with_capacity(capacity);
    let mut vertex_colors = Vec::with_capacity(capacity);

    for row in 0..=intervals {
        for column in 0..=intervals {
            let sample = sample(input, row, column);

            positions.push(sample.position);
            normals.push(sample.normal);
            uvs.push(sample.uv);
            vertex_colors.push(sample.color);
        }
    }

    let indices = openfnv_engine::terrain_indices(intervals as u32);
    let weight_side = (input.level * WEIGHT_INTERVALS + 1) as u32;
    let (weights_low, weights_high) = weight_maps(input, texture.as_deref(), &layers);
    let layer_mask = (1u32 << layers.len().min(LAYER_SLOTS) as u32) - 1;

    Some(CachedTerrain {
        positions,
        normals,
        uvs,
        colors: vertex_colors,
        indices,
        texture,
        layers,
        weights_low,
        weights_high,
        weight_side,
        layer_mask,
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
    let (cell_column, local_column) = split(column * SAMPLE_STEP);
    let (cell_row, local_row) = split(row * SAMPLE_STEP);
    let terrain = &input.cells[(cell_row * (input.level + 1) + cell_column) as usize];

    let point = GridPoint::new(local_row, local_column);
    let height = terrain
        .as_ref()
        .and_then(|terrain| terrain.height_at(point))
        .unwrap_or(input.default_height);
    let normal = terrain
        .as_ref()
        .map(|terrain| terrain.normal_at(point))
        .unwrap_or(UP_NORMAL);
    let color = terrain
        .as_ref()
        .map(|terrain| terrain.color_at(point))
        .unwrap_or(TerrainColor::WHITE);

    let x = column as f32 * SAMPLE_STEP as f32 * SAMPLE_SPACING;
    let y = row as f32 * SAMPLE_STEP as f32 * SAMPLE_SPACING;
    let position = Vector3 { x, y, z: height };
    let tile = TILES_PER_CELL / CELL_SIZE;
    let uv = [x * tile, y * tile];

    Sample {
        position: [position.x, position.y, position.z],
        normal: [normal.x, normal.y, normal.z],
        uv,
        color: [color.red, color.green, color.blue, color.alpha],
    }
}

/// Picks the block's base texture and up to six blended layers.
fn select_layers(input: &BlockInput<'_>) -> (Option<String>, Vec<String>) {
    let mut base_counts: HashMap<String, usize> = HashMap::new();
    let mut layer_counts: HashMap<String, usize> = HashMap::new();

    for terrain in input.cells.iter().flatten() {
        for quadrant in &terrain.quadrants {
            count_quadrant(quadrant, input.paths, &mut base_counts, &mut layer_counts);
        }
    }

    let mut bases: Vec<(String, usize)> = base_counts.into_iter().collect();
    bases.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let Some((base, _)) = bases.first() else {
        return (input.fallback_texture.clone(), Vec::new());
    };

    let mut scores = layer_counts;

    for (path, count) in &bases {
        if path != base {
            *scores.entry(path.clone()).or_default() += count;
        }
    }

    let mut candidates: Vec<(String, usize)> = scores.into_iter().collect();

    candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let layers = candidates
        .into_iter()
        .take(LAYER_SLOTS)
        .map(|(path, _)| path)
        .collect();

    (Some(base.clone()), layers)
}

/// Counts one quadrant's base and alpha textures.
fn count_quadrant(
    quadrant: &TerrainQuadrant,
    paths: &HashMap<FormId, String>,
    base_counts: &mut HashMap<String, usize>,
    layer_counts: &mut HashMap<String, usize>,
) {
    if let Some(path) = quadrant_base(quadrant, paths) {
        *base_counts.entry(path.to_string()).or_default() += 1;
    }

    for layer in &quadrant.alpha_layers {
        if let Some(path) = paths.get(&layer.texture.texture) {
            *layer_counts.entry(path.clone()).or_default() += 1;
        }
    }
}

/// Returns one quadrant's base texture path.
fn quadrant_base<'a>(
    quadrant: &TerrainQuadrant,
    paths: &'a HashMap<FormId, String>,
) -> Option<&'a str> {
    let layer = quadrant.base_texture.as_ref()?;

    paths.get(&layer.texture).map(String::as_str)
}

/// Builds the low and high weight maps for one block.
fn weight_maps(
    input: &BlockInput<'_>,
    base: Option<&str>,
    layers: &[String],
) -> (Vec<u8>, Vec<u8>) {
    let side = (input.level * WEIGHT_INTERVALS + 1) as usize;
    let mut low = vec![0u8; side * side * 4];
    let mut high = vec![0u8; side * side * 4];
    let spacing = CELL_SIZE / WEIGHT_INTERVALS as f32;

    for row in 0..side {
        for column in 0..side {
            let x = column as f32 * spacing;
            let y = row as f32 * spacing;
            let weights = weights_at(input, base, layers, x, y);
            let pixel = (row * side + column) * 4;

            for (channel, weight) in weights.iter().take(4).enumerate() {
                low[pixel + channel] = (weight * 255.0).round() as u8;
            }

            high[pixel] = (weights[4] * 255.0).round() as u8;
            high[pixel + 1] = (weights[5] * 255.0).round() as u8;
        }
    }

    (low, high)
}

/// Returns the six layer weights at one block position.
fn weights_at(
    input: &BlockInput<'_>,
    base: Option<&str>,
    layers: &[String],
    x: f32,
    y: f32,
) -> [f32; LAYER_SLOTS] {
    let mut weights = [0.0f32; LAYER_SLOTS];
    let cell_column = (x / CELL_SIZE).floor() as i32;
    let cell_row = (y / CELL_SIZE).floor() as i32;
    let index = cell_row * (input.level + 1) + cell_column;
    let Some(terrain) = input.cells.get(index as usize).and_then(Option::as_ref) else {
        return weights;
    };
    let local_column = ((x - cell_column as f32 * CELL_SIZE) / 128.0).round() as usize;
    let local_row = ((y - cell_row as f32 * CELL_SIZE) / 128.0).round() as usize;
    let Some(quadrant) = quadrant_at(terrain, local_column, local_row) else {
        return weights;
    };
    let weight_index = weight_index(local_column, local_row);
    let mut alpha_total = 0.0f32;

    for layer in &quadrant.alpha_layers {
        let weight = layer
            .weights
            .iter()
            .find(|weight| weight.position == weight_index)
            .map_or(0.0, |weight| weight.weight);
        alpha_total += weight;

        let Some(path) = input.paths.get(&layer.texture.texture) else {
            continue;
        };

        if Some(path.as_str()) == base {
            continue;
        }

        if let Some(slot) = layers.iter().position(|candidate| candidate == path) {
            weights[slot] += weight;
        }
    }

    if let Some(base_path) = quadrant_base(quadrant, input.paths)
        && Some(base_path) != base
        && let Some(slot) = layers.iter().position(|candidate| candidate == base_path)
    {
        weights[slot] += (1.0 - alpha_total).clamp(0.0, 1.0);
    }

    for weight in &mut weights {
        *weight = weight.clamp(0.0, 1.0);
    }

    weights
}

/// Returns the quadrant containing one cell-local weight sample.
fn quadrant_at(
    terrain: &Terrain,
    local_column: usize,
    local_row: usize,
) -> Option<&TerrainQuadrant> {
    let quadrant_x = local_column / 16;
    let quadrant_y = local_row / 16;
    let index = (quadrant_y.min(1) * 2 + quadrant_x.min(1)) as u8;
    let quadrant = Quadrant::from_index(index)?;

    terrain
        .quadrants
        .iter()
        .find(|entry| entry.quadrant == quadrant)
}

/// Returns one weight texel index in a quadrant's 17x17 grid.
fn weight_index(local_column: usize, local_row: usize) -> u16 {
    let weight_column = local_column % 16;
    let weight_row = local_row % 16;

    (weight_row * 17 + weight_column) as u16
}

/// Maps a block-wide grid interval to a cell and its local sample index.
fn split(global: i32) -> (i32, usize) {
    let cell = global / (GRID_SIDE as i32 - 1);
    let local = (global % (GRID_SIDE as i32 - 1)) as usize;

    (cell, local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_cells_build_a_full_block() {
        let cells: Vec<_> = (0..25).map(|_| Some(Terrain::flat(0.0))).collect();
        let input = BlockInput {
            level: 4,
            cells: &cells,
            default_height: 0.0,
            paths: &HashMap::new(),
            fallback_texture: Some("textures\\landscape\\test.dds".into()),
        };
        let block = generate_block(&input).expect("block");

        assert_eq!(block.positions.len(), 33 * 33);
        assert_eq!(block.indices.len(), 32 * 32 * 6);
        assert!(block.positions.iter().all(|position| position[2] == 0.0));
        assert_eq!(
            block.texture.as_deref(),
            Some("textures\\landscape\\test.dds")
        );
        assert_eq!(block.weight_side, 129);
        assert!(block.layers.is_empty());
    }

    #[test]
    fn missing_cells_use_the_default_height() {
        let cells = vec![None; 25];
        let input = BlockInput {
            level: 4,
            cells: &cells,
            default_height: -2048.0,
            paths: &HashMap::new(),
            fallback_texture: None,
        };
        let block = generate_block(&input).expect("block");

        assert!(
            block
                .positions
                .iter()
                .all(|position| position[2] == -2048.0)
        );
        assert!(block.texture.is_none());
    }
}
