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

use crate::GameAssets;
use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::chunk::ChunkKey;
use crate::scene::spawn::{SpawnedChunk, SpawningWindow, spawn_budget};
use crate::scene::worker::{PreparedChunk, SceneService};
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

/// The scene streaming plugin.
pub(crate) struct SceneStreamPlugin;

impl Plugin for SceneStreamPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneStream>()
            .add_systems(Startup, start_worker)
            .add_systems(
                PostUpdate,
                (request_scene, poll_scene, spawn_scene, retire_scene).chain(),
            );
    }
}

/// Scene streaming state.
#[derive(Resource, Default)]
struct SceneStream {
    /// Visible chunks keyed by their stable chunk key.
    current: HashMap<ChunkKey, SpawnedChunk>,

    /// Desired window being spawned incrementally.
    spawning: Option<SpawningWindow>,

    /// Chunks hidden and waiting for budgeted release.
    retiring: Vec<SpawnedChunk>,
}

/// Starts the background scene worker.
fn start_worker(
    mut commands: Commands,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
) {
    let (Some(host), Some(assets)) = (host, assets) else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };

    match SceneService::new(
        session.world_handle(),
        assets.source_handle(),
        assets.model_cache_handle(),
    ) {
        Ok(service) => {
            commands.insert_resource(service);
            tracing::info!("scene worker started");
        }
        Err(error) => tracing::error!(%error, "scene worker failed to start"),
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
    {
        service.request(cell, settings.cell_radius());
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

        if let Some(spawning) = stream.spawning.take() {
            abandon_spawning(&mut commands, spawning, &mut stream.retiring);
        }

        let desired_set: HashSet<ChunkKey> = window.chunks.iter().map(|chunk| chunk.key).collect();
        let pending: VecDeque<Arc<PreparedChunk>> = window
            .chunks
            .into_iter()
            .filter(|chunk| !stream.current.contains_key(&chunk.key))
            .collect();
        tracing::debug!(
            cell = response.cell.raw(),
            radius = response.radius,
            chunks = desired_set.len(),
            entering = pending.len(),
            "scene streaming started"
        );
        stream.spawning = Some(SpawningWindow {
            desired_set,
            pending,
            active: None,
            spawned: Vec::new(),
        });
    }
}

/// Applies a few prepared meshes and textures for entering chunks.
fn spawn_scene(
    mut commands: Commands,
    settings: Res<RenderSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut stream: ResMut<SceneStream>,
) {
    let budget = if stream.current.is_empty() {
        INITIAL_SPAWN_PER_FRAME
    } else {
        SPAWN_PER_FRAME
    };
    let transparency_coverage = settings.transparency_coverage();
    let finished = {
        let Some(spawning) = stream.spawning.as_mut() else {
            return;
        };
        spawn_budget(
            &mut commands,
            spawning,
            &mut meshes,
            &mut materials,
            &mut images,
            budget,
            transparency_coverage,
        );

        spawning.pending.is_empty() && spawning.active.is_none()
    };

    if !finished {
        return;
    }

    let Some(done) = stream.spawning.take() else {
        return;
    };
    let SceneStream {
        current, retiring, ..
    } = &mut *stream;
    apply_window(&mut commands, done, current, retiring);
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

/// Releases hidden chunks a few assets at a time.
fn retire_scene(
    mut commands: Commands,
    mut stream: ResMut<SceneStream>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(batch) = stream.retiring.first_mut() else {
        return;
    };
    let _span = tracing::trace_span!("retire_scene").entered();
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
        stream.retiring.remove(0);
    }
}

/// Hides a chunk immediately and queues its assets for budgeted release.
fn retire(commands: &mut Commands, chunk: SpawnedChunk, retiring: &mut Vec<SpawnedChunk>) {
    commands.entity(chunk.root).insert(Visibility::Hidden);
    retiring.push(chunk);
}
