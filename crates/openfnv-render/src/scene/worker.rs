//! Background scene preparation.
//!
//! NIF parsing, DDS decoding, mesh conversion and material preparation run on
//! one worker thread. The main thread only applies prepared assets and spawns
//! entities under its per-frame budget.

use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{ByteRgba, FormId};
use openfnv_world::World;

use crate::material::world::WorldMaterial;
use crate::scene::assets::{image_from_dds, material_from_scene, mesh_from_scene};
use crate::scene::world::{SceneCache, WorldScene};

/// One mesh prepared for the main thread.
pub(crate) struct PreparedMesh {
    /// Bevy mesh data.
    pub mesh: Mesh,

    /// Material with no texture handle yet.
    pub material: WorldMaterial,

    /// Texture index into the prepared image list.
    pub texture: Option<usize>,

    /// Solid fallback colour when a named texture does not resolve.
    pub fallback_color: Option<ByteRgba>,
}

/// One scene prepared off the main thread.
pub(crate) struct PreparedScene {
    /// Meshes in extraction order.
    pub meshes: VecDeque<PreparedMesh>,

    /// Decoded textures in first-use order.
    pub images: Vec<Option<Image>>,
}

/// One cell window key used to suppress duplicate requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SceneKey {
    /// Cell at the centre of the window.
    cell: FormId,

    /// Radius in cells around the centre.
    radius: i32,
}

/// Bound on queued completed scenes waiting for the main thread.
const RESPONSE_QUEUE: usize = 4;

/// A request for one cell window.
struct SceneRequest {
    /// Cell and radius of the requested window.
    key: SceneKey,

    /// Sequence number the response must echo to stay current.
    generation: u64,
}

/// A completed scene or a failed build.
pub(crate) struct SceneResponse {
    /// Cell at the centre of the built window.
    cell: FormId,

    /// Sequence number of the request that produced this response.
    generation: u64,

    /// Prepared scene, when the build succeeded.
    scene: Option<PreparedScene>,
}

/// Owns the scene worker and the latest request state.
#[derive(Resource)]
pub(crate) struct SceneService {
    /// Request sender.
    requests: SyncSender<SceneRequest>,

    /// Receives worker responses paired with the request queue.
    responses: Mutex<Receiver<SceneResponse>>,

    /// Last accepted request generation.
    generation: u64,

    /// Cell and radius of the last accepted request.
    requested: Option<SceneKey>,
}

impl SceneService {
    /// Starts the worker with a shared world and archive source.
    pub(crate) fn new(world: Arc<World>, assets: Arc<AssetSource>) -> std::io::Result<Self> {
        let (requests, request_rx) = mpsc::sync_channel(1);
        let (response_tx, responses) = mpsc::sync_channel(RESPONSE_QUEUE);

        std::thread::Builder::new()
            .name("openfnv-scene".to_string())
            .spawn(move || scene_worker(world, assets, &request_rx, &response_tx))?;

        Ok(Self {
            requests,
            responses: Mutex::new(responses),
            generation: 0,
            requested: None,
        })
    }

    /// Returns the generation of the latest accepted request.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Requests one cell window unless it is already requested.
    ///
    /// The channel holds one pending request. When the worker is busy and a
    /// second request is already queued, this returns without changing
    /// `requested`, so the next frame retries.
    pub(crate) fn request(&mut self, cell: FormId, radius: i32) {
        let key = SceneKey { cell, radius };

        if self.requested == Some(key) {
            return;
        }

        let generation = self.generation + 1;
        let request = SceneRequest { key, generation };

        match self.requests.try_send(request) {
            Ok(()) => {
                self.generation = generation;
                self.requested = Some(key);
            }
            Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => {
                tracing::error!("scene worker stopped");
            }
        }
    }

    /// Returns one completed response without blocking.
    pub(crate) fn poll(&self) -> Option<SceneResponse> {
        self.responses.lock().ok()?.try_recv().ok()
    }
}

/// Runs scene builds until the request channel closes.
fn scene_worker(
    world: Arc<World>,
    assets: Arc<AssetSource>,
    requests: &Receiver<SceneRequest>,
    responses: &mpsc::SyncSender<SceneResponse>,
) {
    let mut cache = SceneCache::default();

    while let Ok(request) = requests.recv() {
        let cell = request.key.cell;
        let radius = request.key.radius;
        let scene = WorldScene::build(&world, cell, &assets, &mut cache, radius);
        let scene = scene.map(prepare);

        if let Some(scene) = &scene {
            tracing::info!(
                cell = cell.raw(),
                radius,
                meshes = scene.meshes.len(),
                images = scene.images.len(),
                "scene prepared"
            );
        } else {
            tracing::warn!(cell = cell.raw(), radius, "scene build failed");
        }

        let response = SceneResponse {
            cell,
            generation: request.generation,
            scene,
        };

        if responses.send(response).is_err() {
            break;
        }
    }
}

/// Converts one extracted scene into Bevy assets.
fn prepare(scene: WorldScene) -> PreparedScene {
    let _span = tracing::trace_span!("prepare_scene_assets").entered();
    let images = scene.textures.iter().map(image_from_dds).collect();
    let mut meshes = VecDeque::with_capacity(scene.meshes.len());

    for scene_mesh in &scene.meshes {
        let Some(mesh) = mesh_from_scene(scene_mesh) else {
            continue;
        };

        meshes.push_back(PreparedMesh {
            mesh,
            material: material_from_scene(scene_mesh, &[]),
            texture: scene_mesh.texture,
            fallback_color: scene_mesh
                .material
                .has_texture_path()
                .then_some(scene_mesh.material.missing_texture_color),
        });
    }

    PreparedScene { meshes, images }
}

impl SceneResponse {
    /// Splits the response for the stream state.
    pub(crate) fn into_parts(self) -> (FormId, u64, Option<PreparedScene>) {
        (self.cell, self.generation, self.scene)
    }
}
