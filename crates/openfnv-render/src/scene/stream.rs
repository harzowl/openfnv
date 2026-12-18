//! Budgeted incremental scene streaming.
//!
//! The worker prepares reusable cell and persistent-reference chunks off the
//! main thread. A new window keeps unchanged chunks visible and spawns only
//! the entering chunks under the per-frame budget. The previous chunks stay
//! visible until every entering chunk is complete, then leaving chunks are
//! hidden and released under the retire budget.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bevy::prelude::*;

use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::chunk::ChunkKey;
use crate::scene::fade::update_scene_fades;
use crate::scene::spawn::{SpawnOptions, SpawnedChunk, SpawningWindow, spawn_budget};
use crate::scene::worker::{PreparedChunk, SceneService, start_session_worker};
use crate::settings::RenderSettings;

/// Meshes spawned per frame for a chunk replacement.
///
/// Command flush scales with queued spawns, so this stays small. Raise it only
/// with a trace that shows the flush is not stalling the frame.
const SPAWN_PER_FRAME: usize = 8;

/// Meshes spawned per frame for the first scene, so startup is not blank.
const INITIAL_SPAWN_PER_FRAME: usize = 64;

/// Assets retired per frame.
const RETIRE_PER_FRAME: usize = 4;

/// Maximum hidden chunks allowed to wait for budgeted retirement.
const MAX_RETIRING_CHUNKS: usize = 64;

/// The scene streaming plugin.
pub(crate) struct SceneStreamPlugin;

impl Plugin for SceneStreamPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneStream>()
            .add_systems(Startup, start_session_worker::<SceneService>)
            .add_systems(
                PostUpdate,
                (
                    request_scene,
                    poll_scene,
                    spawn_chunk_stream::<SceneStream>,
                    retire_chunk_stream::<SceneStream>,
                    update_scene_fades,
                )
                    .chain(),
            );
    }
}

/// Resource owning one budgeted chunk stream.
pub(crate) trait ChunkStreamResource:
    Resource<Mutability = bevy::ecs::component::Mutable>
{
    /// Returns the underlying chunk stream.
    fn chunks_mut(&mut self) -> &mut ChunkStream;
}

/// Applies a few prepared meshes and textures for entering chunks.
pub(crate) fn spawn_chunk_stream<R: ChunkStreamResource>(
    mut commands: Commands,
    settings: Res<RenderSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut stream: ResMut<R>,
) {
    stream.chunks_mut().spawn(
        &mut commands,
        SpawnOptions {
            transparency_coverage: settings.transparency_coverage(),
            object_fade_multiplier: settings.lod().object_fade_multiplier,
        },
        &mut meshes,
        &mut materials,
        &mut images,
    );
}

/// Releases hidden chunks a few assets at a time.
pub(crate) fn retire_chunk_stream<R: ChunkStreamResource>(
    mut commands: Commands,
    mut stream: ResMut<R>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    stream
        .chunks_mut()
        .retire(&mut commands, &mut materials, &mut images, &mut meshes);
}

/// Visible and in-flight chunks for one streamed scene window.
#[derive(Default)]
pub(crate) struct ChunkStream {
    /// Visible chunks keyed by their stable chunk key.
    current: HashMap<ChunkKey, SpawnedChunk>,

    /// Desired window being spawned incrementally.
    spawning: Option<SpawningWindow>,

    /// Chunks hidden and waiting for budgeted release.
    retiring: Vec<SpawnedChunk>,
}

impl ChunkStream {
    /// Replaces any spawning window with a newly prepared window.
    ///
    /// Returns the desired chunk count and the number of entering chunks.
    pub(crate) fn start_window(
        &mut self,
        commands: &mut Commands,
        chunks: Vec<Arc<PreparedChunk>>,
    ) -> (usize, usize) {
        if let Some(spawning) = self.spawning.take() {
            abandon_spawning(commands, spawning, &mut self.retiring);
        }

        let desired_set: HashSet<ChunkKey> = chunks.iter().map(|chunk| chunk.key).collect();
        let entering = chunks
            .iter()
            .filter(|chunk| !self.current.contains_key(&chunk.key))
            .count();
        let pending: VecDeque<Arc<PreparedChunk>> = chunks
            .into_iter()
            .filter(|chunk| !self.current.contains_key(&chunk.key))
            .collect();
        let desired = desired_set.len();
        self.spawning = Some(SpawningWindow {
            desired_set,
            pending,
            active: None,
            spawned: Vec::new(),
        });

        (desired, entering)
    }

    /// Applies a few prepared meshes and textures for entering chunks.
    pub(crate) fn spawn(
        &mut self,
        commands: &mut Commands,
        options: SpawnOptions,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
    ) {
        let budget = if self.current.is_empty() {
            INITIAL_SPAWN_PER_FRAME
        } else {
            SPAWN_PER_FRAME
        };
        let finished = {
            let Some(spawning) = self.spawning.as_mut() else {
                return;
            };
            spawn_budget(
                commands, spawning, meshes, materials, images, budget, options,
            );

            spawning.pending.is_empty() && spawning.active.is_none()
        };

        if !finished {
            return;
        }

        let Some(done) = self.spawning.take() else {
            return;
        };
        apply_window(commands, done, &mut self.current, &mut self.retiring);
    }

    /// Releases hidden chunks a few assets at a time.
    pub(crate) fn retire(
        &mut self,
        commands: &mut Commands,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
        meshes: &mut Assets<Mesh>,
    ) {
        let _span = tracing::trace_span!("retire_scene").entered();

        while self.retiring.len() > MAX_RETIRING_CHUNKS {
            let excess = self.retiring.remove(0);
            release_chunk_now(commands, &excess, meshes, materials, images);
        }

        let Some(batch) = self.retiring.first_mut() else {
            return;
        };
        let mut retired = 0;

        while retired < RETIRE_PER_FRAME {
            if let Some(entity) = batch.entities.pop() {
                commands.entity(entity).despawn();
                retired += 1;
            } else {
                break;
            }
        }

        if batch.entities.is_empty() {
            for handle in batch.meshes.drain(..).take(RETIRE_PER_FRAME) {
                meshes.remove(handle.id());
            }

            for handle in batch.materials.drain(..).take(RETIRE_PER_FRAME) {
                materials.remove(handle.id());
            }

            for handle in batch.images.drain(..).take(RETIRE_PER_FRAME) {
                images.remove(handle.id());
            }
        }

        if batch.entities.is_empty()
            && batch.meshes.is_empty()
            && batch.materials.is_empty()
            && batch.images.is_empty()
        {
            commands.entity(batch.root).despawn();
            self.retiring.remove(0);
        }
    }
}

/// Scene streaming state.
#[derive(Resource, Default)]
struct SceneStream {
    /// Visible and in-flight chunks for the active cell window.
    chunks: ChunkStream,
}

impl ChunkStreamResource for SceneStream {
    fn chunks_mut(&mut self) -> &mut ChunkStream {
        &mut self.chunks
    }
}

/// Requests the cell window under the player.
fn request_scene(
    host: Option<Res<SessionHost>>,
    settings: Option<Res<RenderSettings>>,
    service: Option<ResMut<SceneService>>,
) {
    if let (Some(host), Some(settings), Some(mut service)) = (host, settings, service)
        && let Some(cell) = host.pose().map(|pose| pose.cell)
        && let Some(session) = host.session.as_ref()
        && !session.cell_window_pending()
    {
        service.request_revision(
            cell,
            settings.cell_radius(),
            session.cell_payload_revision(),
        );
    }
}

/// Starts a prepared window when its request is still current.
fn poll_scene(
    mut commands: Commands,
    service: Option<ResMut<SceneService>>,
    mut stream: ResMut<SceneStream>,
) {
    let Some(mut service) = service else {
        return;
    };
    let generation = service.generation();

    while let Some(response) = service.poll() {
        if response.generation != generation {
            continue;
        }

        let window = match response.result {
            Ok(window) => window,
            Err(error) => {
                tracing::warn!(
                    cell = response.cell.raw(),
                    radius = response.radius,
                    %error,
                    "scene build failed"
                );
                continue;
            }
        };

        let (chunks, entering) = stream.chunks.start_window(&mut commands, window.chunks);
        tracing::debug!(
            cell = response.cell.raw(),
            radius = response.radius,
            chunks,
            entering,
            "scene streaming started"
        );
    }
}

/// Switches to a completed window, hiding leaving chunks and showing entering ones.
fn apply_window(
    commands: &mut Commands,
    done: SpawningWindow,
    current: &mut HashMap<ChunkKey, SpawnedChunk>,
    retiring: &mut Vec<SpawnedChunk>,
) {
    let leaving: Vec<ChunkKey> = current
        .keys()
        .copied()
        .filter(|key| !done.desired_set.contains(key))
        .collect();

    for key in leaving {
        if let Some(chunk) = current.remove(&key) {
            retire(commands, chunk, retiring);
        }
    }

    for chunk in done.spawned {
        commands.entity(chunk.root).insert(Visibility::Visible);
        current.insert(chunk.key, chunk);
    }
}

/// Releases one excess hidden chunk immediately to keep the retire queue bounded.
fn release_chunk_now(
    commands: &mut Commands,
    chunk: &SpawnedChunk,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    images: &mut Assets<Image>,
) {
    for entity in &chunk.entities {
        commands.entity(*entity).despawn();
    }

    commands.entity(chunk.root).despawn();

    for handle in &chunk.meshes {
        meshes.remove(handle.id());
    }

    for handle in &chunk.materials {
        materials.remove(handle.id());
    }

    for handle in &chunk.images {
        images.remove(handle.id());
    }
}

/// Releases a cancelled spawning window without switching the visible scene.
fn abandon_spawning(
    commands: &mut Commands,
    spawning: SpawningWindow,
    retiring: &mut Vec<SpawnedChunk>,
) {
    if let Some(active) = spawning.active {
        retire(commands, active.handles, retiring);
    }

    for chunk in spawning.spawned {
        retire(commands, chunk, retiring);
    }
}

/// Hides a chunk immediately and queues its assets for budgeted release.
fn retire(commands: &mut Commands, chunk: SpawnedChunk, retiring: &mut Vec<SpawnedChunk>) {
    commands.entity(chunk.root).insert(Visibility::Hidden);
    retiring.push(chunk);
}
