//! Reusable per-cell and persistent-reference scene chunks.

use std::collections::{BTreeMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_models::ModelCache;
use openfnv_world::{CellHandle, ReferenceHandle, World};

use crate::terrain_meshes;

use super::chunk_static::{StaticContext, Statics, add_reference};
pub(in crate::scene) use super::chunk_static::{build_statics, default_material, terrain_texture};
use super::fade::ModelFade;
use super::world::SceneMesh;

/// Stable identity of one cached scene chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ChunkKey {
    /// Terrain and statics owned by one cell.
    Cell {
        /// FormID of the cell that owns the terrain and statics.
        cell: FormId,
    },

    /// One persistent reference outside the loaded cell window.
    Reference {
        /// FormID of the placed persistent reference.
        reference: FormId,
    },
}

/// One source selected for a window chunk build.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ChunkSource {
    /// A cell with its terrain and ordered references.
    Cell {
        /// Stable key for reuse across windows.
        key: ChunkKey,

        /// World handle of the cell.
        handle: CellHandle,
    },

    /// A persistent reference filtered by position.
    Reference {
        /// Stable key for reuse across windows.
        key: ChunkKey,

        /// World handle of the placed reference.
        handle: ReferenceHandle,
    },
}

impl ChunkSource {
    /// Returns the stable cache key for this chunk source.
    pub(crate) fn key(self) -> ChunkKey {
        match self {
            Self::Cell { key, .. } | Self::Reference { key, .. } => key,
        }
    }
}

/// Extracted scene data for one reusable cell or persistent-reference chunk.
pub(crate) struct SceneChunk {
    /// Stable key used to reuse the chunk across window changes.
    pub(crate) key: ChunkKey,

    /// Terrain first within the chunk, then placed statics.
    pub(crate) meshes: Vec<SceneMesh>,

    /// Model fade data parallel to `meshes`; `None` for terrain.
    pub(crate) fades: Vec<Option<ModelFade>>,

    /// Texture sources indexed by [`SceneMesh::texture`].
    pub(crate) textures: Vec<Dds>,

    /// Number of leading terrain meshes in this chunk.
    pub(crate) terrain: usize,

    /// Textured draws that resolved a real image.
    pub(crate) textured: usize,

    /// Models skipped because they failed to load.
    pub(crate) skipped: usize,

    /// Missing texture paths and draw counts for diagnostics.
    missing_textures: BTreeMap<String, usize>,
}

impl SceneChunk {
    /// Starts an empty chunk with its stable key.
    fn new(key: ChunkKey) -> Self {
        Self {
            key,
            meshes: Vec::new(),
            fades: Vec::new(),
            textures: Vec::new(),
            terrain: 0,
            textured: 0,
            skipped: 0,
            missing_textures: BTreeMap::new(),
        }
    }
}

/// Lists the chunks needed by one window in deterministic window order.
///
/// Cell chunks keep worldspace window order, followed by persistent references
/// that fall inside the window but belong outside its cells.
#[must_use]
pub(crate) fn window_chunk_sources(
    world: &World,
    cell: FormId,
    radius: i32,
) -> Option<Vec<ChunkSource>> {
    let center = world.cell_by_id(cell)?;
    let cells = world.cells_around(center, radius);
    let mut in_cells = HashSet::new();
    let mut sources = Vec::new();

    for handle in &cells {
        let Some(cell) = world.cell(*handle) else {
            continue;
        };

        in_cells.extend(cell.references().iter().copied());

        let Some(form) = world.form_data(cell.form()).map(openfnv_world::Form::id) else {
            continue;
        };

        sources.push(ChunkSource::Cell {
            key: ChunkKey::Cell { cell: form },
            handle: *handle,
        });
    }

    for handle in world.references_in_window(center, radius) {
        if in_cells.contains(&handle) {
            continue;
        }

        let Some(reference) = world.reference(handle) else {
            continue;
        };
        let Some(form) = world
            .form_data(reference.form())
            .map(openfnv_world::Form::id)
        else {
            continue;
        };

        sources.push(ChunkSource::Reference {
            key: ChunkKey::Reference { reference: form },
            handle,
        });
    }

    Some(sources)
}

/// Extracts one chunk from world state, returning `None` when cancelled.
///
/// The caller only supplies handles from [`window_chunk_sources`], so a missing
/// handle or a cancellation check both stop without reporting a partial chunk.
pub(crate) fn build_chunk(
    world: &World,
    assets: &AssetSource,
    models: &ModelCache,
    source: ChunkSource,
    cancelled: &dyn Fn() -> bool,
) -> Option<SceneChunk> {
    if cancelled() {
        return None;
    }

    let mut chunk = SceneChunk::new(source.key());
    let context = StaticContext {
        world,
        assets,
        models,
    };

    match source {
        ChunkSource::Cell { handle, .. } => {
            build_cell_chunk(&context, &mut chunk, handle, cancelled)?
        }
        ChunkSource::Reference { handle, .. } => {
            build_reference_chunk(&context, &mut chunk, handle, cancelled)?;
        }
    }

    for (path, count) in &chunk.missing_textures {
        tracing::warn!(texture = path, count, "missing texture fallback");
    }

    Some(chunk)
}

/// Adds one cell's terrain and enabled statics to a chunk.
fn build_cell_chunk(
    context: &StaticContext<'_>,
    chunk: &mut SceneChunk,
    handle: CellHandle,
    cancelled: &dyn Fn() -> bool,
) -> Option<()> {
    let cell = context.world.cell(handle)?;

    if let (Some(landscape), Some(grid)) = (context.world.landscape(handle), cell.grid()) {
        for mesh in terrain_meshes(landscape, grid.x, grid.y) {
            if cancelled() {
                return None;
            }

            add_terrain_mesh(context, chunk, mesh);
        }
    }

    let mut statics = Statics::default();

    for reference_handle in cell.references() {
        if cancelled() {
            return None;
        }

        if !context.world.reference_enabled(*reference_handle) {
            continue;
        }

        let Some(reference) = context.world.reference(*reference_handle) else {
            continue;
        };

        add_reference(context, reference, &mut statics);
    }

    append_statics(chunk, statics);

    Some(())
}

/// Adds one persistent reference outside the window cell lists to a chunk.
fn build_reference_chunk(
    context: &StaticContext<'_>,
    chunk: &mut SceneChunk,
    handle: ReferenceHandle,
    cancelled: &dyn Fn() -> bool,
) -> Option<()> {
    if cancelled() {
        return None;
    }

    let reference = context.world.reference(handle)?;
    let mut statics = Statics::default();
    add_reference(context, reference, &mut statics);
    append_statics(chunk, statics);

    Some(())
}

/// Appends one terrain mesh and its resolved texture to a chunk.
fn add_terrain_mesh(context: &StaticContext<'_>, chunk: &mut SceneChunk, mesh: crate::TerrainMesh) {
    let texture = mesh
        .base_texture
        .and_then(|texture| {
            terrain_texture(
                context.world,
                context.assets,
                texture,
                &mut chunk.missing_textures,
            )
        })
        .map(|dds| {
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

#[cfg(test)]
mod tests {
    use openfnv_core::Radians;
    use openfnv_data::{
        Cell as CellData, CellGrid, Named, Position, RecordKind, Reference as ReferenceData,
        Rotation, Transform, Worldspace,
    };
    use openfnv_world::World;

    use super::*;

    /// Builds two adjacent exterior cells in one worldspace.
    fn cell_world() -> (World, openfnv_world::FormHandle) {
        let mut world = World::new();
        let space = world
            .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
            .expect("space");
        world
            .set_worldspace(
                space,
                Worldspace {
                    named: Named::default(),
                    ..Worldspace::default()
                },
            )
            .expect("space data");

        for (raw, x) in [(0x900, 0), (0x901, 1)] {
            let form = world
                .add_form(FormId::from_raw(raw), RecordKind::Cell, 0)
                .expect("cell");
            world
                .add_cell(
                    form,
                    CellData {
                        grid: Some(CellGrid { x, y: 0 }),
                        ..CellData::default()
                    },
                    Some(space),
                )
                .expect("cell data");
        }

        (world, space)
    }

    /// Adds a persistent reference inside the cell window.
    fn add_persistent_reference(world: &mut World, space: openfnv_world::FormHandle) {
        let persistent_form = world
            .add_form(FormId::from_raw(0x902), RecordKind::Cell, 0)
            .expect("persistent");
        let persistent = world
            .add_cell(persistent_form, CellData::default(), Some(space))
            .expect("persistent cell");
        let stat = world
            .add_form(FormId::from_raw(0x801), RecordKind::Static, 0)
            .expect("stat");
        let ref_form = world
            .add_form(FormId::from_raw(0xa00), RecordKind::Reference, 0)
            .expect("ref");
        let reference = ReferenceData {
            base: FormId::from_raw(0x801),
            transform: Transform::new(
                Position::new(10.0, 10.0, 0.0),
                Rotation::new(Radians::ZERO, Radians::ZERO, Radians::ZERO),
            ),
            scale: 1.0,
            initially_disabled: false,
            enable_parent: None,
            teleport: None,
            editor_id: Some("Ref".to_string()),
        };
        world
            .place_reference(ref_form, stat, persistent, reference)
            .expect("persistent reference");
    }

    #[test]
    fn window_chunk_sources_keep_cell_and_persistent_order() {
        let (mut world, space) = cell_world();
        add_persistent_reference(&mut world, space);

        let sources = window_chunk_sources(&world, FormId::from_raw(0x900), 1).expect("sources");
        let keys: Vec<ChunkKey> = sources.iter().map(|source| source.key()).collect();

        assert_eq!(keys.len(), 3);
        assert_eq!(
            keys[0],
            ChunkKey::Cell {
                cell: FormId::from_raw(0x900)
            }
        );
        assert_eq!(
            keys[1],
            ChunkKey::Cell {
                cell: FormId::from_raw(0x901)
            }
        );
        assert_eq!(
            keys[2],
            ChunkKey::Reference {
                reference: FormId::from_raw(0xa00)
            }
        );
        assert!(world.cell_in_grid(space, 0, 0).is_some());
    }
}
