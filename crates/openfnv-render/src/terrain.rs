//! Landscape quadrant meshes and blended layer weights.

use std::collections::BTreeMap;

use openfnv_core::{Direction, FormId, Position, Rgba, TextureCoordinate};
use openfnv_data::{CellGrid, ColorGrid, HeightGrid, Landscape, NormalGrid, Quadrant};

use crate::vertex::Vertex;

mod layers;
pub(crate) mod material;

use layers::TerrainLayerStack;
pub(crate) use layers::{QuadrantSource, TerrainBoundarySnapshot};

/// Landscape texture repeats across one cell edge.
///
/// The original maps samples through `4 / fLandTextureTilingMult`; the shipped
/// multiplier of 2 gives 16 repeats across a 4096-unit cell.
const LANDSCAPE_TILES_PER_CELL: f32 = 16.0;

/// Diffuse path used by an `ATXT` layer whose texture form ID is zero.
pub(crate) const DEFAULT_LAND_TEXTURE_PATH: &str = "Landscape\\DirtWasteland01.dds";

/// One quadrant's renderable geometry and blended texture layers.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainMesh {
    /// World-space vertices with position, normal, quadrant UVs and colour.
    pub vertices: Vec<Vertex>,

    /// Triangle indices into `vertices`.
    pub indices: Vec<u32>,

    /// The quadrant this mesh covers.
    pub quadrant: Quadrant,

    /// Texture form IDs in palette order.
    pub layers: Vec<FormId>,

    /// Row-major per-vertex weights, one row per vertex and one column per layer.
    pub weights: Vec<f32>,
}

impl TerrainMesh {
    /// Returns one vertex's weight for one layer.
    #[must_use]
    pub fn weight(&self, vertex: usize, layer: usize) -> Option<f32> {
        let layer_count = self.layers.len();

        if vertex >= self.vertices.len() || layer >= layer_count {
            return None;
        }

        self.weights.get(vertex * layer_count + layer).copied()
    }

    /// Builds one mesh per quadrant for a landscape in an exterior cell.
    ///
    /// `grid_x` and `grid_y` locate the cell on the exterior grid. Returns an
    /// empty list when the landscape has no heights.
    #[must_use]
    pub fn for_landscape(landscape: &Landscape, grid_x: i32, grid_y: i32) -> Vec<Self> {
        Self::for_landscape_resolved(landscape, grid_x, grid_y, &BTreeMap::new(), None)
    }

    /// Builds terrain quadrants with resolved textures and shared boundary owners.
    #[must_use]
    pub(crate) fn for_landscape_resolved(
        landscape: &Landscape,
        grid_x: i32,
        grid_y: i32,
        texture_paths: &BTreeMap<FormId, String>,
        boundary: Option<&TerrainBoundarySnapshot>,
    ) -> Vec<Self> {
        let Some(heights) = landscape.heights.as_ref() else {
            return Vec::new();
        };
        let cell_size = CellGrid::world_size().value();
        let origin = Position::from_xy(grid_x as f32 * cell_size, grid_y as f32 * cell_size);
        let stacks =
            TerrainLayerStack::resolve_cell(landscape, grid_x, grid_y, texture_paths, boundary);

        Quadrant::ALL
            .into_iter()
            .zip(stacks)
            .map(|(quadrant, stack)| {
                build_quadrant(
                    heights,
                    landscape.normals.as_ref(),
                    landscape.colors.as_ref(),
                    origin,
                    quadrant,
                    stack.layers,
                    stack.weights,
                )
            })
            .collect()
    }
}

/// Builds one quadrant mesh, taking missing normals and colours from defaults.
fn build_quadrant(
    heights: &HeightGrid,
    normals: Option<&NormalGrid>,
    colors: Option<&ColorGrid>,
    origin: Position,
    quadrant: Quadrant,
    layers: Vec<FormId>,
    weights: Vec<f32>,
) -> TerrainMesh {
    let vertices = quadrant_vertices(heights, normals, colors, origin, quadrant);

    debug_assert_eq!(weights.len(), vertices.len() * layers.len());

    TerrainMesh {
        vertices,
        indices: quad_indices(),
        quadrant,
        layers,
        weights,
    }
}

/// Builds the positioned, shaded and palette-UV vertices of one quadrant.
fn quadrant_vertices(
    heights: &HeightGrid,
    normals: Option<&NormalGrid>,
    colors: Option<&ColorGrid>,
    origin: Position,
    quadrant: Quadrant,
) -> Vec<Vertex> {
    let start = quadrant.start();
    let (start_column, start_row) = (start.column, start.row);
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
                .unwrap_or_else(Direction::z_axis);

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

    vertices
}

/// Returns one sample's vertex colour, defaulting to opaque white.
fn terrain_color(colors: Option<&ColorGrid>, column: usize, row: usize) -> Rgba {
    let Some(value) = colors.and_then(|grid| grid.color(column, row)) else {
        return Rgba::opaque_white();
    };
    let rgb = crate::sky::atmosphere::color::color(openfnv_data::ByteRgba {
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
