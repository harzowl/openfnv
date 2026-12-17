//! Background static-world preparation.

use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};

use openfnv_assets::AssetSource;
use openfnv_core::{Acceleration, FormId, GameUnits};
use openfnv_physics::PhysicsWorld;
use openfnv_render::{ColliderCache, ColliderShape, static_colliders_around_cached};
use openfnv_world::World;

/// Downward acceleration in game units per second squared.
const GRAVITY: Acceleration = Acceleration::new(0.0, 0.0, -800.0);

/// Bound on queued prepared worlds waiting for the main thread.
const RESPONSE_QUEUE: usize = 4;

/// One prepared physics world.
pub(crate) struct PreparedCollision {
    /// Cell at the centre of the built window.
    pub cell: FormId,

    /// Radius in cells around the centre.
    pub radius: i32,

    /// Sequence number of the request that produced this world.
    pub generation: u64,

    /// Prepared world, when the build succeeded.
    pub physics: Option<PhysicsWorld>,
}

/// One cell window key used to suppress duplicate requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CollisionKey {
    /// Cell at the centre of the window.
    cell: FormId,

    /// Radius in cells around the centre.
    radius: i32,
}

/// A request for one cell window.
struct CollisionRequest {
    /// Cell and radius of the requested window.
    key: CollisionKey,

    /// Sequence number the response must echo to stay current.
    generation: u64,
}

/// A completed world or a failed build.
struct CollisionResponse {
    /// Cell and radius of the built window.
    key: CollisionKey,

    /// Sequence number of the request that produced this response.
    generation: u64,

    /// Prepared world, when the build succeeded.
    physics: Option<PhysicsWorld>,
}

/// Owns the collision worker and the latest request state.
#[derive(bevy::prelude::Resource)]
pub(crate) struct CollisionService {
    /// Request sender.
    requests: SyncSender<CollisionRequest>,

    /// Receives worker responses; the matching sender lives in the request queue.
    responses: Mutex<Receiver<CollisionResponse>>,

    /// Last accepted request generation.
    accepted: u64,

    /// Cell and radius of the last accepted request.
    pending: Option<CollisionKey>,
}

impl CollisionService {
    /// Starts the worker with a shared world and archive source.
    pub(crate) fn new(assets: Arc<AssetSource>, world: Arc<World>) -> std::io::Result<Self> {
        let (responses, response_rx) = mpsc::sync_channel::<CollisionResponse>(RESPONSE_QUEUE);
        let (requests, request_rx) = mpsc::sync_channel::<CollisionRequest>(1);

        std::thread::Builder::new()
            .name("openfnv-collision".to_string())
            .spawn(move || collision_worker(world, assets, &request_rx, &responses))?;

        Ok(Self {
            pending: None,
            accepted: 0,
            responses: Mutex::new(response_rx),
            requests,
        })
    }

    /// Returns the generation of the latest accepted request.
    pub(crate) fn generation(&self) -> u64 {
        self.accepted
    }

    /// Requests one cell window unless it is already requested.
    ///
    /// Drops the request when the worker is busy; the next frame retries.
    pub(crate) fn request(&mut self, cell: FormId, radius: i32) {
        let key = CollisionKey { cell, radius };

        if self.pending == Some(key) {
            return;
        }

        let generation = self.accepted + 1;
        let request = CollisionRequest { key, generation };

        let sent = self.requests.try_send(request);

        if sent.is_ok() {
            self.accepted = generation;
            self.pending = Some(key);

            return;
        }

        if matches!(sent, Err(TrySendError::Disconnected(_))) {
            tracing::error!("collision worker stopped");
        }
    }

    /// Returns one completed response without blocking.
    pub(crate) fn poll(&self) -> Option<PreparedCollision> {
        let response = self.responses.lock().ok()?.try_recv().ok()?;

        Some(PreparedCollision {
            cell: response.key.cell,
            radius: response.key.radius,
            generation: response.generation,
            physics: response.physics,
        })
    }
}

/// Runs physics builds until the request channel closes.
fn collision_worker(
    world: Arc<World>,
    assets: Arc<AssetSource>,
    requests: &Receiver<CollisionRequest>,
    responses: &mpsc::SyncSender<CollisionResponse>,
) {
    let mut cache = ColliderCache::default();

    while let Ok(request) = requests.recv() {
        let cell = request.key.cell;
        let radius = request.key.radius;
        let physics = build_physics(&world, &assets, cell, radius, &mut cache);

        if let Some(physics) = &physics {
            tracing::info!(
                cell = cell.raw(),
                radius,
                bodies = physics.body_count(),
                "collision prepared"
            );
        } else {
            tracing::warn!(cell = cell.raw(), radius, "collision build failed");
        }

        let response = CollisionResponse {
            key: request.key,
            generation: request.generation,
            physics,
        };

        if responses.send(response).is_err() {
            break;
        }
    }
}

/// Builds terrain and static colliders for one cell window.
fn build_physics(
    world: &World,
    assets: &AssetSource,
    cell_id: FormId,
    radius: i32,
    cache: &mut ColliderCache,
) -> Option<PhysicsWorld> {
    let _span =
        tracing::trace_span!("build_collision_world", cell = cell_id.raw(), radius).entered();
    let cell = world.cell_by_id(cell_id)?;
    let mut physics = PhysicsWorld::new(GRAVITY);

    openfnv_game::add_window_terrain(&mut physics, world, cell, radius);

    for collider in static_colliders_around_cached(cache, world, cell, radius, assets) {
        match collider.shape {
            ColliderShape::Hull { vertices } => {
                let _ = physics.add_owned_static_convex_hull(collider.owner, &vertices);
            }
            ColliderShape::Trimesh { vertices, indices } => {
                let _ = physics.add_owned_static_trimesh(collider.owner, &vertices, &indices);
            }
            ColliderShape::Sphere { center, radius } => {
                let _ =
                    physics.add_owned_static_sphere(collider.owner, center, GameUnits::new(radius));
            }
            ColliderShape::Capsule {
                first,
                second,
                radius,
            } => {
                let _ = physics.add_owned_static_capsule(
                    collider.owner,
                    first,
                    second,
                    GameUnits::new(radius),
                );
            }
        }
    }

    Some(physics)
}
