//! Spawning and budgeting prepared scene chunks and their assets.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use bevy::prelude::*;

use crate::material::world::WorldMaterial;
use crate::scene::chunk::ChunkKey;
use crate::scene::fade::SceneFade;
use crate::scene::worker::PreparedChunk;

/// Entities and assets owned by one spawned scene chunk.
pub(crate) struct SpawnedChunk {
    /// Stable chunk key used to match chunks across windows.
    pub(crate) key: ChunkKey,

    /// Parent used to hide the whole chunk at once.
    pub(crate) root: Entity,

    /// Mesh entities, children of the root.
    pub(crate) entities: Vec<Entity>,

    /// Mesh handles spawned for this chunk.
    pub(crate) meshes: Vec<Handle<Mesh>>,

    /// Material assets owned by this chunk.
    pub(crate) materials: Vec<Handle<WorldMaterial>>,

    /// Decoded texture assets owned by this chunk.
    pub(crate) images: Vec<Handle<Image>>,
}

/// One chunk currently being spawned under the main-thread budget.
pub(crate) struct SpawningChunk {
    /// Prepared chunk data shared with the worker cache.
    pub(crate) chunk: Arc<PreparedChunk>,

    /// Handles matching the chunk texture indices.
    pub(crate) images: Vec<Option<Handle<Image>>>,

    /// Index of the next mesh to spawn.
    pub(crate) next_mesh: usize,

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

/// Shared per-window material and fade options for scene spawning.
#[derive(Clone, Copy)]
pub(crate) struct SpawnOptions {
    /// Whether alpha-tested materials use the MSAA coverage path.
    pub(crate) transparency_coverage: bool,

    /// Category multiplier for placed model fades.
    pub(crate) object_fade_multiplier: f32,
}

/// Consumes the frame's mesh budget across entering chunks.
pub(crate) fn spawn_budget(
    commands: &mut Commands,
    spawning: &mut SpawningWindow,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    images: &mut Assets<Image>,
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

            spawning.active = Some(start_chunk(commands, chunk, images));
        }

        let Some(active) = spawning.active.as_mut() else {
            break;
        };
        spawn_prepared_meshes(commands, active, meshes, materials, &mut remaining, options);

        if active.next_mesh >= active.chunk.meshes.len() {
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

    SpawningChunk {
        handles: SpawnedChunk {
            key: chunk.key,
            root,
            entities: Vec::new(),
            meshes: Vec::new(),
            materials: Vec::new(),
            images: image_handles,
        },
        images: mapped,
        next_mesh: 0,
        chunk,
    }
}

/// Spawns prepared meshes for the active chunk up to the remaining budget.
fn spawn_prepared_meshes(
    commands: &mut Commands,
    spawning: &mut SpawningChunk,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    remaining: &mut usize,
    options: SpawnOptions,
) {
    while *remaining > 0 {
        let Some(prepared) = spawning.chunk.meshes.get(spawning.next_mesh) else {
            break;
        };
        spawning.next_mesh += 1;
        *remaining -= 1;

        let mesh = meshes.add(prepared.mesh.clone());
        let mut material = prepared.material.clone();
        let texture = prepared
            .texture
            .and_then(|index| spawning.images.get(index)?.clone());
        material.base_mut().base_color_texture = texture.clone();

        if texture.is_some() {
            material.set_base_color(Color::WHITE);
        } else if let Some(color) = prepared.fallback_color {
            material.set_base_color(Color::srgba_u8(
                color.red,
                color.green,
                color.blue,
                color.alpha,
            ));
        }

        material.set_coverage_enabled(options.transparency_coverage);

        let material = materials.add(material);
        let mut entity = commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            ChildOf(spawning.handles.root),
        ));

        if let Some(fade) = prepared.fade {
            entity.insert((
                SceneFade::new(fade, options.object_fade_multiplier),
                Visibility::Hidden,
            ));
        }

        let entity = entity.id();
        spawning.handles.entities.push(entity);
        spawning.handles.meshes.push(mesh);
        spawning.handles.materials.push(material);
    }
}
