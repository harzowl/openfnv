//! Landscape quadrant meshes.

use openfnv_core::FormId;
use openfnv_data::{
    CELL_SIZE, ColorGrid, HeightGrid, Landscape, NormalGrid, Quadrant, SAMPLE_SPACING,
};

use crate::vertex::Vertex;

/// The number of samples along one quadrant edge.
const QUADRANT_SIDE: usize = 17;

/// The number of quads along one quadrant edge.
const QUADRANT_QUADS: usize = QUADRANT_SIDE - 1;

/// Landscape texture repeats across one cell edge.
///
/// The original maps samples through `4 / fLandTextureTilingMult`; the shipped
/// multiplier of 2 gives 16 repeats across a 4096-unit cell.
const LANDSCAPE_TILES_PER_CELL: f32 = 16.0;

/// One quadrant's renderable geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainMesh {
    /// World-space vertices with position, normal and quadrant UVs.
    pub vertices: Vec<Vertex>,

    /// Triangle indices into `vertices`.
    pub indices: Vec<u32>,

    /// The quadrant this mesh covers.
    pub quadrant: Quadrant,

    /// The quadrant's base texture, when the record names one.
    pub base_texture: Option<FormId>,
}

/// Builds one mesh per quadrant for a landscape in an exterior cell.
///
/// `grid_x` and `grid_y` locate the cell on the exterior grid. Returns an
/// empty list when the landscape has no heights.
#[must_use]
pub fn terrain_meshes(landscape: &Landscape, grid_x: i32, grid_y: i32) -> Vec<TerrainMesh> {
    let Some(heights) = landscape.heights.as_ref() else {
        return Vec::new();
    };
    let origin = [grid_x as f32 * CELL_SIZE, grid_y as f32 * CELL_SIZE, 0.0];

    Quadrant::ALL
        .into_iter()
        .map(|quadrant| {
            let base_texture = landscape
                .base_layers
                .iter()
                .find(|layer| layer.quadrant == quadrant)
                .map(|layer| layer.texture);

            build_quadrant(
                heights,
                landscape.normals.as_ref(),
                landscape.colors.as_ref(),
                origin,
                quadrant,
                base_texture,
            )
        })
        .collect()
}

/// Builds one quadrant mesh, taking missing normals and colours from defaults.
fn build_quadrant(
    heights: &HeightGrid,
    normals: Option<&NormalGrid>,
    colors: Option<&ColorGrid>,
    origin: [f32; 3],
    quadrant: Quadrant,
    base_texture: Option<FormId>,
) -> TerrainMesh {
    let (start_column, start_row) = quadrant.start();
    let uv_scale = LANDSCAPE_TILES_PER_CELL / CELL_SIZE;
    let mut vertices = Vec::with_capacity(QUADRANT_SIDE * QUADRANT_SIDE);

    for row in 0..QUADRANT_SIDE {
        for column in 0..QUADRANT_SIDE {
            let cell_column = start_column + column;
            let cell_row = start_row + row;
            let height = heights.height(cell_column, cell_row).unwrap_or(0.0);
            let normal = normals
                .and_then(|grid| grid.normal(cell_column, cell_row))
                .unwrap_or([0.0, 0.0, 1.0]);
            let color = colors
                .and_then(|grid| grid.color(cell_column, cell_row))
                .map_or([1.0; 4], |value| {
                    [
                        f32::from(value[0]) / 255.0,
                        f32::from(value[1]) / 255.0,
                        f32::from(value[2]) / 255.0,
                        f32::from(value[3]) / 255.0,
                    ]
                });

            vertices.push(Vertex {
                position: [
                    origin[0] + cell_column as f32 * SAMPLE_SPACING,
                    origin[1] + cell_row as f32 * SAMPLE_SPACING,
                    origin[2] + height,
                ],
                normal,
                uv: [
                    cell_column as f32 * SAMPLE_SPACING * uv_scale,
                    cell_row as f32 * SAMPLE_SPACING * uv_scale,
                ],
                color,
            });
        }
    }

    TerrainMesh {
        vertices,
        indices: quad_indices(),
        quadrant,
        base_texture,
    }
}

/// Builds the counter-clockwise triangle list for a quadrant.
fn quad_indices() -> Vec<u32> {
    let mut indices = Vec::with_capacity(QUADRANT_QUADS * QUADRANT_QUADS * 6);

    for row in 0..QUADRANT_QUADS {
        for column in 0..QUADRANT_QUADS {
            let corner = (row * QUADRANT_SIDE + column) as u32;
            let right = corner + 1;
            let above = corner + QUADRANT_SIDE as u32;
            let diagonal = above + 1;

            indices.extend_from_slice(&[corner, right, above, right, diagonal, above]);
        }
    }

    indices
}
