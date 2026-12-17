//! Landscape quadrant meshes.

use openfnv_core::{Direction, FormId, Position, Rgba, TextureCoordinate};
use openfnv_data::{CellGrid, ColorGrid, HeightGrid, Landscape, NormalGrid, Quadrant};

use crate::vertex::Vertex;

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
    let cell_size = CellGrid::world_size().value();
    let origin = Position::new(grid_x as f32 * cell_size, grid_y as f32 * cell_size, 0.0);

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
    origin: Position,
    quadrant: Quadrant,
    base_texture: Option<FormId>,
) -> TerrainMesh {
    let (start_column, start_row) = quadrant.start();
    let cell_size = CellGrid::world_size().value();
    let spacing = HeightGrid::sample_spacing().value();
    let side = Quadrant::sample_side();
    let uv_scale = LANDSCAPE_TILES_PER_CELL / cell_size;
    let mut vertices = Vec::with_capacity(side * side);

    for row in 0..side {
        for column in 0..side {
            let cell_column = start_column + column;
            let cell_row = start_row + row;
            let height = heights.height(cell_column, cell_row).unwrap_or(0.0);
            let normal = normals
                .and_then(|grid| grid.normal(cell_column, cell_row))
                .unwrap_or_else(|| Direction::new(0.0, 0.0, 1.0));

            vertices.push(Vertex {
                position: Position::new(
                    origin.x + cell_column as f32 * spacing,
                    origin.y + cell_row as f32 * spacing,
                    origin.z + height,
                ),
                normal,
                uv: TextureCoordinate::new(
                    cell_column as f32 * spacing * uv_scale,
                    cell_row as f32 * spacing * uv_scale,
                ),
                color: terrain_color(colors, cell_column, cell_row),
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

/// Returns one sample's vertex colour, defaulting to opaque white.
fn terrain_color(colors: Option<&ColorGrid>, column: usize, row: usize) -> Rgba {
    let Some(value) = colors.and_then(|grid| grid.color(column, row)) else {
        return Rgba::new(1.0, 1.0, 1.0, 1.0);
    };
    let rgb = crate::sky::color::color(openfnv_data::ByteRgba {
        red: value.red,
        green: value.green,
        blue: value.blue,
        alpha: value.alpha,
    });

    Rgba::new(rgb.red, rgb.green, rgb.blue, f32::from(value.alpha) / 255.0)
}

/// Builds the counter-clockwise triangle list for a quadrant.
fn quad_indices() -> Vec<u32> {
    let side = Quadrant::sample_side();
    let quads = side - 1;
    let mut indices = Vec::with_capacity(quads * quads * 6);

    for row in 0..quads {
        for column in 0..quads {
            let corner = (row * side + column) as u32;
            let right = corner + 1;
            let above = corner + side as u32;
            let diagonal = above + 1;

            indices.extend_from_slice(&[corner, right, above, right, diagonal, above]);
        }
    }

    indices
}
