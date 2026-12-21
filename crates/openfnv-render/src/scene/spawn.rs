//! Spawning and budgeting prepared scene chunks and their assets.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_core::ByteRgba;

use crate::material::world::WorldMaterial;
use crate::scene::chunk::ChunkKey;
use crate::scene::fade::{AlphaFade, SceneFade};
use crate::scene::imposter::SceneImposter;
use crate::scene::worker::{PreparedChunk, PreparedMaterial, PreparedMesh};
use crate::terrain::material::{TerrainMaterial, TerrainUniform};

mod chunk_root;

pub(crate) use chunk_root::ChunkRoot;

/// One material asset owned by a spawned chunk.
pub(crate) enum SpawnedMaterial {
    /// A static or untextured world material.
    World {
        /// Material asset handle.
        handle: Handle<WorldMaterial>,
    },

    /// A blended terrain material.
    Terrain {
        /// Material asset handle.
        handle: Handle<TerrainMaterial>,
    },
}

/// Entities and assets owned by one spawned scene chunk.
pub(crate) struct SpawnedChunk {
    /// Stable chunk key used to match chunks across windows.
    pub(crate) key: ChunkKey,

    /// Parent used to hide the whole chunk at once.
    pub(crate) root: ChunkRoot,

    /// Mesh entities, children of the root.
    pub(crate) entities: Vec<Entity>,

    /// Mesh handles spawned for this chunk.
    pub(crate) meshes: Vec<Handle<Mesh>>,

    /// Material assets owned by this chunk.
    pub(crate) materials: Vec<SpawnedMaterial>,

    /// Decoded texture assets owned by this chunk.
    pub(crate) images: Vec<Handle<Image>>,

    /// Full-detail building/object handover fade.
    pub(crate) fade: AlphaFade,
}

/// Prepared chunk reference and next-mesh cursor for one spawning chunk.
pub(crate) struct ChunkSpawnCursor {
    /// Prepared chunk data shared with the worker cache.
    chunk: Arc<PreparedChunk>,

    /// Index of the next mesh to spawn.
    next_mesh: usize,
}

impl ChunkSpawnCursor {
    /// Starts a spawn cursor at the first mesh of one prepared chunk.
    fn new(chunk: Arc<PreparedChunk>) -> Self {
        Self {
            chunk,
            next_mesh: 0,
        }
    }

    /// Returns whether every prepared mesh has been spawned.
    fn is_complete(&self) -> bool {
        self.next_mesh >= self.chunk.meshes.len()
    }
}

/// One chunk currently being spawned under the main-thread budget.
pub(crate) struct SpawningChunk {
    /// Prepared chunk data and next-mesh cursor.
    pub(crate) cursor: ChunkSpawnCursor,

    /// Handles matching the chunk texture indices.
    pub(crate) images: Vec<Option<Handle<Image>>>,

    /// Entities and assets added so far.
    pub(crate) handles: SpawnedChunk,
}

/// One desired window being spawned incrementally.
pub(crate) struct SpawningWindow {
    /// Chunk keys that make up the desired window.
    pub(crate) desired_set: HashSet<ChunkKey>,

    /// Prepared chunks that still need to start spawning.
    pub(crate) pending: VecDeque<Arc<PreparedChunk>>,

    /// Chunk currently consuming the spawn budget.
    pub(crate) active: Option<SpawningChunk>,

    /// Completed hidden chunks waiting for the window switch.
    pub(crate) spawned: Vec<SpawnedChunk>,
}

/// Per-window material and fade tuning for scene spawning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneSpawnTuning {
    /// Whether alpha-tested materials use the MSAA coverage path.
    pub(crate) transparency_coverage: bool,

    /// Category multiplier for placed model fades.
    pub(crate) object_fade_multiplier: f32,
}

/// Shared per-window material and fade options for scene spawning.
#[derive(Clone, Copy)]
pub(crate) struct SpawnOptions {
    /// Material and fade tuning for spawned scene meshes.
    pub(crate) tuning: SceneSpawnTuning,

    /// Lighting inputs applied to new terrain materials.
    pub(crate) terrain_uniform: TerrainUniform,
}

/// Asset stores touched while spawning prepared scene meshes.
pub(crate) struct SpawnAssets<'a> {
    /// Mesh asset store.
    pub(crate) meshes: &'a mut Assets<Mesh>,

    /// World material asset store.
    pub(crate) materials: &'a mut Assets<WorldMaterial>,

    /// Terrain material asset store.
    pub(crate) terrain_materials: &'a mut Assets<TerrainMaterial>,

    /// Texture image asset store.
    pub(crate) images: &'a mut Assets<Image>,
}

/// Spawn visibility role for one world-material mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorldMeshRole {
    /// Whether the mesh is a region imposter starting hidden.
    imposter: bool,
}

/// World material inputs captured before spawning a prepared mesh.
struct WorldMeshSpawn<'a> {
    /// Static or untextured world material.
    material: &'a WorldMaterial,

    /// Texture index into the chunk image list.
    texture: Option<usize>,

    /// Solid fallback colour when a named texture does not resolve.
    fallback_color: Option<ByteRgba>,

    /// Imposter visibility role for the mesh.
    role: WorldMeshRole,
}

/// Consumes the frame's mesh budget across entering chunks.
pub(crate) fn spawn_budget(
    commands: &mut Commands,
    spawning: &mut SpawningWindow,
    mut assets: SpawnAssets<'_>,
    budget: usize,
    options: SpawnOptions,
) {
    let _span = tracing::trace_span!("spawn_scene").entered();
    let mut remaining = budget;

    loop {
        if spawning.active.is_none() {
            let Some(chunk) = spawning.pending.pop_front() else {
                break;
            };

            spawning.active = Some(start_chunk(commands, chunk, &mut *assets.images));
        }

        let Some(active) = spawning.active.as_mut() else {
            break;
        };

        spawn_prepared_meshes(commands, active, &mut assets, &mut remaining, options);

        if active.cursor.is_complete() {
            finish_chunk(spawning);
        } else if remaining == 0 {
            break;
        }
    }
}

/// Moves a fully spawned active chunk into the hidden completion list.
fn finish_chunk(spawning: &mut SpawningWindow) {
    if let Some(done) = spawning.active.take() {
        spawning.spawned.push(done.handles);
    }
}

/// Starts one hidden chunk root and uploads its shared texture images.
fn start_chunk(
    commands: &mut Commands,
    chunk: Arc<PreparedChunk>,
    images: &mut Assets<Image>,
) -> SpawningChunk {
    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Hidden))
        .id();
    let mut image_handles = Vec::new();
    let mapped = chunk
        .images
        .iter()
        .map(|image| {
            image.as_ref().map(|image| {
                let handle = images.add(image.clone());
                image_handles.push(handle.clone());

                handle
            })
        })
        .collect();

    let key = chunk.key;

    SpawningChunk {
        handles: SpawnedChunk {
            key,
            root: ChunkRoot::new(root),
            entities: Vec::new(),
            meshes: Vec::new(),
            materials: Vec::new(),
            images: image_handles,
            fade: AlphaFade::hidden(),
        },
        images: mapped,
        cursor: ChunkSpawnCursor::new(chunk),
    }
}

/// Spawns prepared meshes for the active chunk up to the remaining budget.
fn spawn_prepared_meshes(
    commands: &mut Commands,
    spawning: &mut SpawningChunk,
    assets: &mut SpawnAssets<'_>,
    remaining: &mut usize,
    options: SpawnOptions,
) {
    while *remaining > 0 {
        let chunk = Arc::clone(&spawning.cursor.chunk);
        let Some(prepared) = chunk.meshes.get(spawning.cursor.next_mesh) else {
            break;
        };
        spawning.cursor.next_mesh += 1;
        *remaining -= 1;

        let mesh = assets.meshes.add(prepared.mesh.clone());
        spawn_prepared_mesh(commands, spawning, prepared, mesh, assets, options);
    }
}

/// Spawns one prepared mesh and records its fade or imposter state.
fn spawn_prepared_mesh(
    commands: &mut Commands,
    spawning: &mut SpawningChunk,
    prepared: &PreparedMesh,
    mesh: Handle<Mesh>,
    assets: &mut SpawnAssets<'_>,
    options: SpawnOptions,
) {
    let root = spawning.handles.root.entity();
    let spawned = spawn_prepared_material(
        commands,
        root,
        &spawning.images,
        mesh.clone(),
        prepared,
        assets,
        options,
    );

    finish_spawned_mesh(
        commands,
        spawning,
        prepared,
        spawned.entity.entity(),
        mesh,
        spawned.material,
        options,
    );
}

/// Spawns one prepared mesh with its world or terrain material.
fn spawn_prepared_material(
    commands: &mut Commands,
    root: Entity,
    images: &[Option<Handle<Image>>],
    mesh: Handle<Mesh>,
    prepared: &PreparedMesh,
    assets: &mut SpawnAssets<'_>,
    options: SpawnOptions,
) -> SpawnedMesh {
    match &prepared.material {
        PreparedMaterial::World {
            material,
            texture,
            fallback_color,
        } => spawn_world_mesh(
            commands,
            root,
            images,
            mesh,
            WorldMeshSpawn {
                material: material.as_ref(),
                texture: *texture,
                fallback_color: *fallback_color,
                role: WorldMeshRole {
                    imposter: prepared.imposter.is_some(),
                },
            },
            assets.materials,
            options.tuning,
        ),
        PreparedMaterial::Terrain { layers } => spawn_terrain_mesh(
            commands,
            root,
            images,
            mesh,
            layers,
            assets.terrain_materials,
            options.terrain_uniform,
        ),
    }
}

/// Records one spawned mesh and applies any model fade or imposter data.
fn finish_spawned_mesh(
    commands: &mut Commands,
    spawning: &mut SpawningChunk,
    prepared: &PreparedMesh,
    entity: Entity,
    mesh: Handle<Mesh>,
    material: SpawnedMaterial,
    options: SpawnOptions,
) {
    if let Some(reference) = prepared.imposter {
        commands
            .entity(entity)
            .insert((SceneImposter::new(reference), Visibility::Hidden));
    } else if let Some(fade) = prepared.fade {
        commands.entity(entity).insert((
            SceneFade::new(fade, options.tuning.object_fade_multiplier),
            Visibility::Hidden,
        ));
    }

    spawning.handles.entities.push(entity);
    spawning.handles.meshes.push(mesh);
    spawning.handles.materials.push(material);
}

/// Child mesh entity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SpawnedEntity {
    /// Child mesh entity handle.
    entity: Entity,
}

impl SpawnedEntity {
    /// Wraps one spawned mesh entity.
    const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the wrapped mesh entity handle.
    const fn entity(self) -> Entity {
        self.entity
    }
}

/// Spawned mesh entity paired with its owned material asset.
struct SpawnedMesh {
    /// Child mesh entity parented under the chunk root.
    entity: SpawnedEntity,

    /// World or terrain material handle owned by the spawned mesh.
    material: SpawnedMaterial,
}

/// Spawns one world-material mesh entity and its material asset.
fn spawn_world_mesh(
    commands: &mut Commands,
    root: Entity,
    images: &[Option<Handle<Image>>],
    mesh: Handle<Mesh>,
    spawn: WorldMeshSpawn<'_>,
    materials: &mut Assets<WorldMaterial>,
    tuning: SceneSpawnTuning,
) -> SpawnedMesh {
    let mut material = spawn.material.clone();
    let texture = spawn.texture.and_then(|index| images.get(index)?.clone());
    material.base_mut().base_color_texture = texture.clone();

    if texture.is_some() {
        material.set_base_color(Color::WHITE);
    } else if let Some(color) = spawn.fallback_color {
        material.set_base_color(Color::srgba_u8(
            color.red,
            color.green,
            color.blue,
            color.alpha,
        ));
    }

    material.set_coverage_enabled(tuning.transparency_coverage);
    material.set_chunk_fade_alpha(0.0);

    if spawn.role.imposter {
        material.set_fade_alpha(0.0);
    }

    let handle = materials.add(material);
    let entity = spawn_chunk_entity(commands, root, mesh, handle.clone());

    SpawnedMesh {
        entity: SpawnedEntity::new(entity),
        material: SpawnedMaterial::World { handle },
    }
}

/// Spawns one terrain-material mesh entity and its material asset.
fn spawn_terrain_mesh(
    commands: &mut Commands,
    root: Entity,
    images: &[Option<Handle<Image>>],
    mesh: Handle<Mesh>,
    layers: &[Option<usize>],
    materials: &mut Assets<TerrainMaterial>,
    uniform: TerrainUniform,
) -> SpawnedMesh {
    let handles: Vec<Option<Handle<Image>>> = layers
        .iter()
        .map(|index| index.and_then(|index| images.get(index)?.clone()))
        .collect();
    let handle = materials.add(TerrainMaterial::with_uniform(&handles, uniform));
    let entity = spawn_chunk_entity(commands, root, mesh, handle.clone());

    SpawnedMesh {
        entity: SpawnedEntity::new(entity),
        material: SpawnedMaterial::Terrain { handle },
    }
}

/// Spawns one child mesh entity under a hidden chunk root.
fn spawn_chunk_entity<M: bevy::pbr::Material>(
    commands: &mut Commands,
    root: Entity,
    mesh: Handle<Mesh>,
    material: Handle<M>,
) -> Entity {
    let components = (
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::IDENTITY,
        ChildOf(root),
    );

    commands.spawn(components).id()
}
