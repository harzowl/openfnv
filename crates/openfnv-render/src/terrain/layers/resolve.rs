//! Resolves shared-boundary ownership and one quadrant's layer palette.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::Quadrant;

use super::merge::{LayerKey, LayerWeight, MergedQuadrant};
use super::{TerrainBoundarySnapshot, TerrainLayerStack};

/// Maximum texture layers one terrain mesh material can sample.
const MAX_TERRAIN_LAYERS: usize = 16;

/// Number of grid samples along one half-cell tile edge in 128-unit steps.
const TILE_SAMPLE_STRIDE: i32 = 16;

/// Merged neighbour quadrants used as canonical boundary owners.
pub(super) struct OwnerQuadrants {
    /// West cell's south-east quadrant.
    west_lower: Option<MergedQuadrant>,

    /// West cell's north-east quadrant.
    west_upper: Option<MergedQuadrant>,

    /// South cell's north-west quadrant.
    south_left: Option<MergedQuadrant>,

    /// South cell's north-east quadrant.
    south_right: Option<MergedQuadrant>,

    /// South-west cell's north-east quadrant.
    southwest: Option<MergedQuadrant>,
}

impl OwnerQuadrants {
    /// Builds merged stacks for the five neighbour boundary quadrants.
    pub(super) fn new(
        boundary: Option<&TerrainBoundarySnapshot>,
        texture_paths: &BTreeMap<FormId, String>,
    ) -> Self {
        let merge = |source: Option<&super::QuadrantSource>| {
            source.map(|source| source.merge(texture_paths))
        };
        let Some(boundary) = boundary else {
            return Self {
                west_lower: None,
                west_upper: None,
                south_left: None,
                south_right: None,
                southwest: None,
            };
        };

        Self {
            west_lower: merge(boundary.west_lower.as_ref()),
            west_upper: merge(boundary.west_upper.as_ref()),
            south_left: merge(boundary.south_left.as_ref()),
            south_right: merge(boundary.south_right.as_ref()),
            southwest: merge(boundary.southwest.as_ref()),
        }
    }

    /// Returns the owner quadrant for an owner tile next to one cell.
    fn quadrant_at(
        &self,
        offset_x: i32,
        offset_y: i32,
        column: i32,
        row: i32,
    ) -> Option<&MergedQuadrant> {
        match (offset_x, offset_y, column, row) {
            (-1, 0, 1, 0) => self.west_lower.as_ref(),
            (-1, 0, 1, 1) => self.west_upper.as_ref(),
            (0, -1, 0, 1) => self.south_left.as_ref(),
            (0, -1, 1, 1) => self.south_right.as_ref(),
            (-1, -1, 1, 1) => self.southwest.as_ref(),
            _ => None,
        }
    }
}

/// One palette entry collected while reconciling boundary vertices.
struct PaletteEntry {
    /// Merged texture identity.
    key: LayerKey,

    /// Representative texture form ID.
    texture: FormId,
}

/// One vertex's layer weight before palette indexing.
struct VertexEntry {
    /// Merged texture identity.
    key: LayerKey,

    /// Representative texture form ID.
    texture: FormId,

    /// Blend weight.
    weight: LayerWeight,
}

/// One quadrant's deduplicated texture palette in shader binding order.
struct Palette {
    /// Palette entries in layer order.
    entries: Vec<PaletteEntry>,

    /// Entry lookup by merged texture identity.
    indices: BTreeMap<LayerKey, usize>,
}

impl Palette {
    /// Starts a palette with the quadrant's own layers in slot order.
    fn new(own_merged: &MergedQuadrant) -> Self {
        let mut palette = Self {
            entries: Vec::new(),
            indices: BTreeMap::new(),
        };

        for layer in &own_merged.layers {
            palette.push(&layer.key, layer.texture);
        }

        palette
    }

    /// Adds a layer identity once and keeps its first representative form.
    fn push(&mut self, key: &LayerKey, texture: FormId) {
        if self.indices.contains_key(key) {
            return;
        }

        let index = self.entries.len();

        self.entries.push(PaletteEntry {
            key: key.clone(),
            texture,
        });
        self.indices.insert(key.clone(), index);
    }

    /// Adds every non-own layer referenced by resolved boundary vertices.
    fn add_vertex_entries(&mut self, vertex_entries: &[Vec<VertexEntry>]) {
        for entries in vertex_entries {
            for entry in entries {
                self.push(&entry.key, entry.texture);
            }
        }
    }

    /// Returns the number of palette layers.
    fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns a layer's palette index.
    fn index(&self, key: &LayerKey) -> Option<usize> {
        self.indices.get(key).copied()
    }

    /// Drops least-used layers when the palette exceeds the material limit.
    fn truncate(&mut self, vertex_entries: &[Vec<VertexEntry>]) {
        if self.len() <= MAX_TERRAIN_LAYERS {
            return;
        }

        tracing::warn!(
            layers = self.len(),
            limit = MAX_TERRAIN_LAYERS,
            "terrain layer palette exceeds material limit; dropping least used layers"
        );

        let totals = self.totals(vertex_entries);
        let mut order: Vec<usize> = (0..self.len()).collect();

        order.sort_by(|left, right| {
            totals[*right]
                .total_cmp(&totals[*left])
                .then_with(|| left.cmp(right))
        });
        order.truncate(MAX_TERRAIN_LAYERS);

        let mut entries = Vec::with_capacity(MAX_TERRAIN_LAYERS);
        let mut indices = BTreeMap::new();

        for index in order {
            let entry = &self.entries[index];

            indices.insert(entry.key.clone(), entries.len());
            entries.push(PaletteEntry {
                key: entry.key.clone(),
                texture: entry.texture,
            });
        }

        self.entries = entries;
        self.indices = indices;
    }

    /// Sums each palette layer's weight across all vertices.
    fn totals(&self, vertex_entries: &[Vec<VertexEntry>]) -> Vec<f32> {
        let mut totals = vec![0.0f32; self.len()];

        for entries in vertex_entries {
            for entry in entries {
                if let Some(index) = self.index(&entry.key) {
                    totals[index] += entry.weight.value();
                }
            }
        }

        totals
    }
}

impl TerrainLayerStack {
    /// Resolves one quadrant's palette and per-vertex weights with boundary ownership.
    pub(super) fn from_quadrant(
        quadrant: Quadrant,
        grid_x: i32,
        grid_y: i32,
        own_merged: &MergedQuadrant,
        own_quadrants: &[MergedQuadrant],
        owners: &OwnerQuadrants,
    ) -> Self {
        let vertex_entries =
            sample_vertices(quadrant, grid_x, grid_y, own_merged, own_quadrants, owners);
        let mut palette = Palette::new(own_merged);

        palette.add_vertex_entries(&vertex_entries);
        palette.truncate(&vertex_entries);

        let weights = flatten_weights(&vertex_entries, &palette);
        let layers = palette
            .entries
            .into_iter()
            .map(|entry| entry.texture)
            .collect();

        Self { layers, weights }
    }
}

/// Samples each quadrant vertex from its canonical south-west owner tile.
fn sample_vertices(
    quadrant: Quadrant,
    grid_x: i32,
    grid_y: i32,
    own_merged: &MergedQuadrant,
    own_quadrants: &[MergedQuadrant],
    owners: &OwnerQuadrants,
) -> Vec<Vec<VertexEntry>> {
    let sample_side = Quadrant::sample_side();
    let context = SampleContext {
        tile: SampleTile::new(
            grid_x,
            grid_y,
            grid_x * 2 + i32::from(quadrant.column() as u8),
            grid_y * 2 + i32::from(quadrant.row() as u8),
        ),
        own_merged,
        own_quadrants,
        owners,
    };
    let mut result = Vec::with_capacity(Quadrant::sample_count());

    for row in 0..sample_side {
        for column in 0..sample_side {
            let source = vertex_source(column, row, &context);
            let entries = source
                .quadrant
                .vertex_layers(source.vertex.value())
                .map(|layer| VertexEntry {
                    key: layer.key.clone(),
                    texture: layer.texture,
                    weight: layer.weight,
                })
                .collect();

            result.push(entries);
        }
    }

    result
}

/// Owning cell grid and half-cell tile coordinates for one quadrant sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SampleTile {
    /// Exterior grid X of the owning cell.
    grid_x: i32,

    /// Exterior grid Y of the owning cell.
    grid_y: i32,

    /// Tile column on the half-cell grid.
    tile_x: i32,

    /// Tile row on the half-cell grid.
    tile_y: i32,
}

impl SampleTile {
    /// Builds the sample tile context from cell grid and tile coordinates.
    const fn new(grid_x: i32, grid_y: i32, tile_x: i32, tile_y: i32) -> Self {
        Self {
            grid_x,
            grid_y,
            tile_x,
            tile_y,
        }
    }

    /// Returns the world X coordinate of one tile sample column.
    fn world_x(self, column: usize) -> i32 {
        self.tile_x * TILE_SAMPLE_STRIDE + column as i32
    }

    /// Returns the world Y coordinate of one tile sample row.
    fn world_y(self, row: usize) -> i32 {
        self.tile_y * TILE_SAMPLE_STRIDE + row as i32
    }

    /// Returns the owner tile X containing one world X coordinate.
    const fn owner_tile_x(self, world_x: i32) -> i32 {
        (world_x - 1).div_euclid(TILE_SAMPLE_STRIDE)
    }

    /// Returns the owner tile Y containing one world Y coordinate.
    const fn owner_tile_y(self, world_y: i32) -> i32 {
        (world_y - 1).div_euclid(TILE_SAMPLE_STRIDE)
    }

    /// Returns the owning exterior cell coordinate for one owner tile.
    const fn owner_cell(owner_tile: i32) -> i32 {
        owner_tile.div_euclid(2)
    }

    /// Returns whether an exterior cell coordinate is this owning cell.
    const fn owns(self, cell_x: i32, cell_y: i32) -> bool {
        cell_x == self.grid_x && cell_y == self.grid_y
    }

    /// Returns one cell coordinate relative to the owning cell.
    const fn cell_offset(self, owner_cell: i32, own_cell: i32) -> i32 {
        owner_cell - own_cell
    }
}

/// One quadrant's tile coordinates and available owner quadrants.
struct SampleContext<'a> {
    /// Owning cell grid and tile coordinates.
    tile: SampleTile,

    /// This quadrant's own merged layers.
    own_merged: &'a MergedQuadrant,

    /// All four merged quadrants of the owning cell.
    own_quadrants: &'a [MergedQuadrant],

    /// Neighbour quadrants that own shared boundary vertices.
    owners: &'a OwnerQuadrants,
}

/// Vertex index within one merged quadrant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VertexIndex {
    /// Grid-order vertex index.
    index: usize,
}

impl VertexIndex {
    /// Builds a vertex index.
    const fn new(index: usize) -> Self {
        Self { index }
    }

    /// Returns the numeric vertex index.
    const fn value(self) -> usize {
        self.index
    }
}

/// Owner quadrant and vertex index resolved for one tile sample.
struct VertexSource<'a> {
    /// Quadrant that canonically owns the sampled vertex.
    quadrant: &'a MergedQuadrant,

    /// Vertex index within `quadrant`.
    vertex: VertexIndex,
}

/// Resolves a boundary sample from its owning tile or neighbour quadrant.
fn boundary_source<'a>(
    tile: SampleTile,
    world_x: i32,
    world_y: i32,
    own_vertex: VertexIndex,
    context: &'a SampleContext<'a>,
) -> VertexSource<'a> {
    let sample_side = Quadrant::sample_side();
    let (owner_x, owner_y) = (tile.owner_tile_x(world_x), tile.owner_tile_y(world_y));
    let column = (owner_x - tile.grid_x * 2).rem_euclid(2);
    let row = (owner_y - tile.grid_y * 2).rem_euclid(2);
    let owner_vertex = VertexIndex::new(
        usize::try_from(world_y - owner_y * TILE_SAMPLE_STRIDE).unwrap_or_default() * sample_side
            + usize::try_from(world_x - owner_x * TILE_SAMPLE_STRIDE).unwrap_or_default(),
    );
    let cell_x = SampleTile::owner_cell(owner_x);
    let cell_y = SampleTile::owner_cell(owner_y);

    if tile.owns(cell_x, cell_y) {
        return VertexSource {
            quadrant: &context.own_quadrants[usize::try_from(row * 2 + column).unwrap_or_default()],
            vertex: owner_vertex,
        };
    }

    let source = context.owners.quadrant_at(
        tile.cell_offset(cell_x, tile.grid_x),
        tile.cell_offset(cell_y, tile.grid_y),
        column,
        row,
    );

    VertexSource {
        quadrant: source.unwrap_or(context.own_merged),
        vertex: match source {
            Some(_) => owner_vertex,
            None => own_vertex,
        },
    }
}

/// Returns the owner quadrant and vertex index for one tile sample.
fn vertex_source<'a>(
    column: usize,
    row: usize,
    context: &'a SampleContext<'a>,
) -> VertexSource<'a> {
    let own_vertex = VertexIndex::new(row * Quadrant::sample_side() + column);

    if column != 0 && row != 0 {
        return VertexSource {
            quadrant: context.own_merged,
            vertex: own_vertex,
        };
    }

    let (world_x, world_y) = (context.tile.world_x(column), context.tile.world_y(row));

    boundary_source(context.tile, world_x, world_y, own_vertex, context)
}

/// Flattens vertex layer entries into row-major normalized weights.
fn flatten_weights(vertex_entries: &[Vec<VertexEntry>], palette: &Palette) -> Vec<f32> {
    let layer_count = palette.len();
    let mut weights = vec![0.0f32; Quadrant::sample_count() * layer_count];

    for (vertex, entries) in vertex_entries.iter().enumerate() {
        let row = vertex * layer_count;

        accumulate_sample(entries, palette, &mut weights[row..row + layer_count]);
    }

    weights
}

/// Accumulates one vertex's entries and normalizes its weight row.
fn accumulate_sample(entries: &[VertexEntry], palette: &Palette, row: &mut [f32]) {
    for entry in entries {
        if let Some(index) = palette.index(&entry.key) {
            row[index] += entry.weight.value();
        }
    }

    let sum: f32 = row.iter().sum();

    if sum > 0.0 && (sum - 1.0).abs() > 1.0e-4 {
        for weight in row {
            *weight /= sum;
        }
    }
}
