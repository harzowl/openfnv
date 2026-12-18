//! World snapshots and lock-free chunk extraction for streaming.

use std::collections::BTreeMap;

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_data::Landscape;
use openfnv_formats_dds::Dds;
use openfnv_models::{ModelCache, ModelPlacement, cell_reference_placements, reference_placements};
use openfnv_world::{CellHandle, World};

use crate::terrain_meshes;

use super::chunk::{ChunkKey, ChunkSource, SceneChunk, window_chunk_sources};
use super::chunk_static::{Statics, default_material, place_model, terrain_texture_path};
use super::world::SceneMesh;

/// Terrain data captured under the world read lock for one cell chunk.
pub(crate) struct TerrainSnapshot {
    /// Landscape component cloned from the cell.
    landscape: Landscape,

    /// Exterior cell grid X.
    grid_x: i32,

    /// Exterior cell grid Y.
    grid_y: i32,

    /// Diffuse texture paths resolved from landscape base layers.
    texture_paths: BTreeMap<FormId, String>,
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

/// Captures world inputs for every chunk of one window under a short read lock.
///
/// Asset reads, NIF parsing and material preparation then run on the snapshot
/// without holding the shared world lock.
#[must_use]
pub(crate) fn snapshot_window(
    world: &World,
    cell: FormId,
    radius: i32,
) -> Option<Vec<ChunkSnapshot>> {
    let sources = window_chunk_sources(world, cell, radius)?;
    let mut snapshots = Vec::with_capacity(sources.len());

    for source in sources {
        snapshots.push(snapshot_chunk(world, source)?);
    }

    Some(snapshots)
}

/// Snapshots one cell or persistent-reference chunk.
fn snapshot_chunk(world: &World, source: ChunkSource) -> Option<ChunkSnapshot> {
    match source {
        ChunkSource::Cell { key, handle } => snapshot_cell_chunk(world, key, handle),
        ChunkSource::Reference { key, handle } => {
            let reference = world.reference(handle)?;
            let mut placements = Vec::new();
            reference_placements(world, reference, &mut placements);

            Some(ChunkSnapshot {
                key,
                terrain: None,
                placements,
            })
        }
    }
}

/// Snapshots one cell's terrain and enabled reference placements.
fn snapshot_cell_chunk(world: &World, key: ChunkKey, handle: CellHandle) -> Option<ChunkSnapshot> {
    let cell_data = world.cell(handle)?;
    let terrain = snapshot_terrain(world, handle, cell_data);
    let mut placements = Vec::new();

    if !cell_reference_placements(world, cell_data, &mut placements, &|| false) {
        return None;
    }

    Some(ChunkSnapshot {
        key,
        terrain,
        placements,
    })
}

/// Captures one cell's landscape and resolved diffuse texture paths.
fn snapshot_terrain(
    world: &World,
    handle: CellHandle,
    cell_data: &openfnv_world::Cell,
) -> Option<TerrainSnapshot> {
    let (Some(landscape), Some(grid)) = (world.landscape(handle), cell_data.grid()) else {
        return None;
    };
    let mut texture_paths = BTreeMap::new();

    for layer in &landscape.base_layers {
        if let Some(path) = terrain_texture_path(world, layer.texture) {
            texture_paths.insert(layer.texture, path);
        }
    }

    Some(TerrainSnapshot {
        landscape: landscape.clone(),
        grid_x: grid.x,
        grid_y: grid.y,
        texture_paths,
    })
}

/// Builds one chunk from a world snapshot outside the world lock.
///
/// Returns `None` when cancellation is observed before completion.
pub(crate) fn build_chunk_snapshot(
    snapshot: ChunkSnapshot,
    assets: &AssetSource,
    models: &ModelCache,
    cancelled: &dyn Fn() -> bool,
) -> Option<SceneChunk> {
    if cancelled() {
        return None;
    }

    let mut chunk = SceneChunk::new(snapshot.key);

    if let Some(terrain) = snapshot.terrain {
        append_terrain_snapshot(&mut chunk, terrain, assets, cancelled)?;
    }

    let mut statics = Statics::default();

    for placement in &snapshot.placements {
        if cancelled() {
            return None;
        }

        place_model(
            assets,
            models,
            &placement.model,
            &placement.transform,
            &mut statics,
        );
    }

    append_statics(&mut chunk, statics);

    for (path, count) in &chunk.missing_textures {
        tracing::warn!(texture = path, count, "missing texture fallback");
    }

    Some(chunk)
}

/// Appends one snapshot's terrain quadrants and textures to a chunk.
fn append_terrain_snapshot(
    chunk: &mut SceneChunk,
    terrain: TerrainSnapshot,
    assets: &AssetSource,
    cancelled: &dyn Fn() -> bool,
) -> Option<()> {
    for mesh in terrain_meshes(&terrain.landscape, terrain.grid_x, terrain.grid_y) {
        if cancelled() {
            return None;
        }

        let texture =
            load_terrain_texture(chunk, &terrain.texture_paths, mesh.base_texture, assets);
        let texture = texture.map(|dds| {
            chunk.textures.push(dds);

            chunk.textures.len() - 1
        });

        if texture.is_some() {
            chunk.textured += 1;
        }

        chunk.meshes.push(SceneMesh {
            vertices: mesh.vertices,
            indices: mesh.indices,
            material: default_material(),
            texture,
        });
        chunk.fades.push(None);
        chunk.terrain += 1;
    }

    Some(())
}

/// Loads one terrain quadrant texture from its resolved archive path.
fn load_terrain_texture(
    chunk: &mut SceneChunk,
    texture_paths: &BTreeMap<FormId, String>,
    texture_id: Option<FormId>,
    assets: &AssetSource,
) -> Option<Dds> {
    let path = texture_id.and_then(|id| texture_paths.get(&id))?;
    let dds = assets
        .read_texture(path)
        .and_then(|bytes| Dds::from_shared_bytes(bytes).ok());

    if dds.is_none() {
        *chunk.missing_textures.entry(path.clone()).or_default() += 1;
    }

    dds
}

/// Appends one static extraction result into a chunk, rebasing texture indices.
fn append_statics(chunk: &mut SceneChunk, statics: Statics) {
    let offset = chunk.textures.len();
    let texture_count = statics.textures.len();
    let mut meshes = statics.meshes;
    let mut fades = statics.fades;
    let mut textures = statics.textures;
    let missing = statics.missing_textures;

    chunk.textures.append(&mut textures);
    chunk.textured += statics.textured;
    chunk.skipped += statics.skipped;

    for (path, count) in missing {
        *chunk.missing_textures.entry(path).or_default() += count;
    }

    for mut mesh in meshes.drain(..) {
        mesh.texture = mesh.texture.map(|index| offset + index);
        chunk.meshes.push(mesh);
    }

    chunk.fades.append(&mut fades);
    debug_assert_eq!(chunk.meshes.len(), chunk.fades.len());
    debug_assert_eq!(chunk.textures.len(), offset + texture_count);
}
