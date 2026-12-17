//! Budgeted scene streaming.
//!
//! The worker prepares a whole cell window off the main thread. The main
//! thread applies images, meshes, materials and entities a few at a time, and
//! retires the previous window a few assets at a time. The old window stays
//! visible until the new one finishes spawning, then its root is hidden and
//! released under the retire budget.

use bevy::prelude::*;

use crate::GameAssets;
use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::worker::{PreparedScene, SceneService};
use crate::settings::RenderSettings;

/// Meshes spawned per frame.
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

/// Entities and assets owned by one scene window.
struct SceneHandles {
    /// Parent used to hide the whole window at once.
    root: Entity,

    /// Mesh entities, children of the root.
    entities: Vec<Entity>,

    /// Mesh handles spawned for the current scene; cleared on rebuild.
    meshes: Vec<Handle<Mesh>>,

    /// Material assets.
    materials: Vec<Handle<WorldMaterial>>,

    /// Decoded texture assets.
    images: Vec<Handle<Image>>,
}

/// One scene being spawned.
struct Spawning {
    /// Prepared scene data.
    scene: PreparedScene,

    /// Handles matching the scene texture indices.
    images: Vec<Option<Handle<Image>>>,

    /// Assets and entities added so far.
    handles: SceneHandles,

    /// Whether the texture list has been applied.
    images_ready: bool,
}

/// Scene streaming state.
#[derive(Resource, Default)]
struct SceneStream {
    /// Visible scene.
    current: Option<SceneHandles>,

    /// Scene being spawned.
    spawning: Option<Spawning>,

    /// Scenes hidden and waiting for budgeted release.
    retiring: Vec<SceneHandles>,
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

    match SceneService::new(session.world_handle(), assets.source_handle()) {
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

/// Starts a prepared scene when its request is still current.
fn poll_scene(
    mut commands: Commands,
    service: Option<ResMut<SceneService>>,
    mut stream: ResMut<SceneStream>,
) {
    let Some(service) = service else {
        return;
    };

    while let Some(response) = service.poll() {
        let (cell, generation, scene) = response.into_parts();

        if generation != service.generation() {
            continue;
        }

        let Some(scene) = scene else {
            continue;
        };

        if let Some(spawning) = stream.spawning.take() {
            retire(&mut commands, spawning.handles, &mut stream.retiring);
        }

        let root = commands
            .spawn((Transform::IDENTITY, Visibility::Visible))
            .id();
        let handles = SceneHandles {
            root,
            entities: Vec::new(),
            meshes: Vec::new(),
            materials: Vec::new(),
            images: Vec::new(),
        };
        tracing::debug!(
            cell = cell.raw(),
            meshes = scene.meshes.len(),
            "scene streaming started"
        );
        stream.spawning = Some(Spawning {
            scene,
            images: Vec::new(),
            handles,
            images_ready: false,
        });
    }
}

/// Applies a few prepared meshes and textures.
fn spawn_scene(
    mut commands: Commands,
    settings: Res<RenderSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut stream: ResMut<SceneStream>,
) {
    let budget = if stream.current.is_none() {
        INITIAL_SPAWN_PER_FRAME
    } else {
        SPAWN_PER_FRAME
    };
    let Some(spawning) = stream.spawning.as_mut() else {
        return;
    };
    let _span = tracing::trace_span!("spawn_scene").entered();

    if !spawning.images_ready {
        apply_images(spawning, &mut images);
    }

    spawn_prepared_meshes(
        &mut commands,
        spawning,
        &mut meshes,
        &mut materials,
        budget,
        settings.transparency_coverage(),
    );

    let finished = spawning.scene.meshes.is_empty();

    if finished {
        let Some(done) = stream.spawning.take() else {
            return;
        };
        commands
            .entity(done.handles.root)
            .insert(Visibility::Visible);

        if let Some(old) = stream.current.replace(done.handles) {
            retire(&mut commands, old, &mut stream.retiring);
        }
    }
}

/// Spawns up to `budget` prepared meshes under the scene root.
fn spawn_prepared_meshes(
    commands: &mut Commands,
    spawning: &mut Spawning,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    budget: usize,
    transparency_coverage: bool,
) {
    for _ in 0..budget {
        let Some(prepared) = spawning.scene.meshes.pop_front() else {
            break;
        };
        let mesh = meshes.add(prepared.mesh);
        let mut material = prepared.material;
        let texture = prepared
            .texture
            .and_then(|index| spawning.images.get(index)?.clone());
        material.base_mut().base_color_texture = texture.clone();

        if texture.is_some() {
            material.base_mut().base_color = Color::WHITE;
        } else if let Some(color) = prepared.fallback_color {
            material.base_mut().base_color =
                Color::srgba_u8(color.red, color.green, color.blue, color.alpha);
        }

        material.set_coverage_enabled(transparency_coverage);

        let material = materials.add(material);
        let entity = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
                ChildOf(spawning.handles.root),
            ))
            .id();
        spawning.handles.entities.push(entity);
        spawning.handles.meshes.push(mesh);
        spawning.handles.materials.push(material);
    }
}

/// Releases a hidden scene a few assets at a time.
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

/// Applies a scene's decoded textures and records their handles.
fn apply_images(spawning: &mut Spawning, images: &mut Assets<Image>) {
    let prepared = std::mem::take(&mut spawning.scene.images);

    spawning.images = prepared
        .into_iter()
        .map(|image| {
            image.map(|image| {
                let handle = images.add(image);
                spawning.handles.images.push(handle.clone());
                handle
            })
        })
        .collect();
    spawning.images_ready = true;
}

/// Hides a scene immediately and queues its assets for budgeted release.
fn retire(commands: &mut Commands, handles: SceneHandles, retiring: &mut Vec<SceneHandles>) {
    commands.entity(handles.root).insert(Visibility::Hidden);
    retiring.push(handles);
}
