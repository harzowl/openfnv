//! World snapshots and lock-free chunk extraction for streaming.

use std::collections::BTreeMap;

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_data::Landscape;
use openfnv_models::{ModelCache, ModelPlacement, WorldPlacementExt};
use openfnv_world::{CellHandle, World};

use crate::terrain::{TerrainBoundarySnapshot, TerrainMesh};

use super::chunk::{ChunkKey, ChunkSource, SceneChunk, TerrainDigest};
use super::chunk_static::{
    Statics, default_material, place_model, terrain_boundary_snapshot, terrain_texture_paths,
};
use super::world::{SceneMesh, TerrainSurface};

/// Exterior cell grid coordinates for one terrain snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TerrainGrid {
    /// Exterior cell grid X coordinate.
    x: i32,

    /// Exterior cell grid Y coordinate.
    y: i32,
}

impl TerrainGrid {
    /// Builds terrain cell grid coordinates.
    const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Returns the exterior cell grid X coordinate.
    const fn x(self) -> i32 {
        self.x
    }

    /// Returns the exterior cell grid Y coordinate.
    const fn y(self) -> i32 {
        self.y
    }
}

/// Terrain data captured under the world read lock for one cell chunk.
pub(crate) struct TerrainSnapshot {
    /// Landscape component cloned from the cell.
    landscape: Landscape,

    /// Exterior cell grid coordinates.
    grid: TerrainGrid,

    /// Diffuse texture paths resolved from own and boundary landscape layers.
    texture_paths: BTreeMap<FormId, String>,

    /// Shared boundary owner quadrants captured alongside this cell.
    boundary: TerrainBoundarySnapshot,

    /// Cache digest of this cell's terrain layers and boundary owner data.
    digest: TerrainDigest,
}

/// World-derived inputs for one reusable scene chunk.
pub(crate) struct ChunkSnapshot {
    /// Stable chunk cache key.
    pub(crate) key: ChunkKey,

    /// Terrain data for a cell chunk, when it has a landscape.
    terrain: Option<TerrainSnapshot>,

    /// Static model placements in reference order.
    placements: Vec<ModelPlacement>,
}

impl ChunkSnapshot {
    /// Captures world inputs for every chunk of one window under a short read lock.
    ///
    /// Asset reads, NIF parsing and material preparation then run on the snapshot
    /// without holding the shared world lock.
    #[must_use]
    pub(crate) fn window(world: &World, cell: FormId, radius: i32) -> Option<Vec<Self>> {
        let sources = ChunkSource::window(world, cell, radius)?;
        let mut snapshots = Vec::with_capacity(sources.len());

        for source in sources {
            snapshots.push(snapshot_chunk(world, source)?);
        }

        Some(snapshots)
    }
}

/// Snapshots one cell or persistent-reference chunk.
fn snapshot_chunk(world: &World, source: ChunkSource) -> Option<ChunkSnapshot> {
    match source {
        ChunkSource::Cell { cell, handle } => snapshot_cell_chunk(world, cell, handle.handle()),
        ChunkSource::Reference { key, handle } => {
            let reference = world.reference(handle.handle())?;
            let mut placements = Vec::new();
            world.reference_placements(reference, &mut placements);

            Some(ChunkSnapshot {
                key,
                terrain: None,
                placements,
            })
        }
    }
}

/// Snapshots one cell's terrain and enabled reference placements.
fn snapshot_cell_chunk(world: &World, cell: FormId, handle: CellHandle) -> Option<ChunkSnapshot> {
    let cell_data = world.cell(handle)?;
    let terrain = snapshot_terrain(world, handle, cell_data);
    let key = ChunkKey::Cell {
        cell,
        terrain: terrain
            .as_ref()
            .map_or_else(TerrainDigest::default, |terrain| terrain.digest),
    };
    let mut placements = Vec::new();

    if !world.cell_reference_placements(cell_data, &mut placements, &|| false) {
        return None;
    }

    Some(ChunkSnapshot {
        key,
        terrain,
        placements,
    })
}

/// Captures one cell's landscape, boundary owner data and texture paths.
fn snapshot_terrain(
    world: &World,
    handle: CellHandle,
    cell_data: &openfnv_world::Cell,
) -> Option<TerrainSnapshot> {
    let (Some(landscape), Some(grid)) = (world.landscape(handle), cell_data.grid()) else {
        return None;
    };
    let boundary = terrain_boundary_snapshot(world, cell_data);
    let texture_paths = terrain_texture_paths(world, landscape, &boundary);
    let digest = TerrainDigest::new(boundary.digest(landscape, grid.x, grid.y));

    Some(TerrainSnapshot {
        landscape: landscape.clone(),
        grid: TerrainGrid::new(grid.x, grid.y),
        texture_paths,
        boundary,
        digest,
    })
}

impl ChunkSnapshot {
    /// Builds one chunk from a world snapshot outside the world lock.
    ///
    /// Returns `None` when cancellation is observed before completion.
    pub(crate) fn build(
        self,
        assets: &AssetSource,
        models: &ModelCache,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<SceneChunk> {
        if cancelled() {
            return None;
        }

        let mut chunk = SceneChunk::new(self.key);

        if let Some(terrain) = self.terrain {
            append_terrain_snapshot(&mut chunk, terrain, assets, cancelled)?;
        }

        let mut statics = Statics::default();

        for placement in &self.placements {
            if cancelled() {
                return None;
            }

            place_model(assets, models, placement, &mut statics);
        }

        append_statics(&mut chunk, statics);

        for (path, count) in &chunk.contents.missing_textures {
            tracing::warn!(texture = path, count, "missing texture fallback");
        }

        Some(chunk)
    }
}

/// Appends one snapshot's terrain quadrants and textures to a chunk.
fn append_terrain_snapshot(
    chunk: &mut SceneChunk,
    terrain: TerrainSnapshot,
    assets: &AssetSource,
    cancelled: &dyn Fn() -> bool,
) -> Option<()> {
    let mut loaded = BTreeMap::new();

    for mesh in TerrainMesh::for_landscape_resolved(
        &terrain.landscape,
        terrain.grid.x(),
        terrain.grid.y(),
        &terrain.texture_paths,
        Some(&terrain.boundary),
    ) {
        if cancelled() {
            return None;
        }

        append_terrain_mesh(chunk, &terrain, assets, mesh, &mut loaded);
    }

    Some(())
}

/// Appends one terrain mesh's surface and textures to a chunk.
fn append_terrain_mesh(
    chunk: &mut SceneChunk,
    terrain: &TerrainSnapshot,
    assets: &AssetSource,
    mesh: TerrainMesh,
    loaded: &mut BTreeMap<String, Option<usize>>,
) {
    let TerrainMesh {
        vertices,
        indices,
        layers,
        weights,
        ..
    } = mesh;
    let surface = TerrainSurface::from_layers(
        &layers,
        weights,
        &terrain.texture_paths,
        assets,
        &mut chunk.contents.missing_textures,
        loaded,
        &mut chunk.contents.textures,
    );

    if surface.layers.iter().any(Option::is_some) {
        chunk.contents.record_textured();
    }

    let texture = surface.layers.first().copied().flatten();

    chunk.contents.push_mesh(
        SceneMesh {
            vertices,
            indices,
            material: default_material(),
            texture,
            terrain: Some(surface),
        },
        None,
        None,
    );
    chunk.terrain.increment();
}

/// Appends one static extraction result into a chunk, rebasing texture indices.
fn append_statics(chunk: &mut SceneChunk, statics: Statics) {
    chunk.contents.absorb(statics.contents);
}
