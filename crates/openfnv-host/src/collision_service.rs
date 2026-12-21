//! Background static-world preparation.

use std::ops::{Deref, DerefMut};
use std::sync::{Arc, PoisonError, RwLock};

use bevy::prelude::Resource;
use openfnv_assets::AssetSource;
use openfnv_core::{
    Acceleration, CancelToken, FormId, GameUnits, JobOutcome, JobPolicy, KeyedService, WindowError,
    WindowKey,
};
use openfnv_models::{ColliderShape, CollisionCache, CollisionWindowSnapshot, ModelCache};
use openfnv_physics::PhysicsWorld;
use openfnv_world::World;

/// Downward acceleration in game units per second squared.
const GRAVITY: Acceleration = Acceleration::new(0.0, 0.0, -800.0);

/// Owns the collision worker and the latest window request state.
#[derive(Resource)]
pub(crate) struct CollisionService {
    /// Shared keyed job state running the collision worker.
    service: KeyedService<PhysicsWorld, WindowError>,
}

#[bon::bon]
impl CollisionService {
    /// Starts the worker with shared world, archive source and model cache.
    #[builder(start_fn = builder, finish_fn = build)]
    pub(crate) fn spawn(
        assets: Arc<AssetSource>,
        models: Arc<ModelCache>,
        world: Arc<RwLock<World>>,

        #[builder(default = JobPolicy::default())] policy: JobPolicy,
    ) -> std::io::Result<Self> {
        let mut cache = CollisionCache::default();
        let service = KeyedService::builder()
            .thread_name("openfnv-collision")
            .policy(policy)
            .worker(move |key: &WindowKey, cancel: &CancelToken| {
                let snapshot = {
                    let world = world.read().unwrap_or_else(PoisonError::into_inner);

                    match snapshot_collision_window(&world, *key, cancel) {
                        Ok(snapshot) => snapshot,
                        Err(SnapshotError::Cancelled) => return JobOutcome::Cancelled,
                        Err(SnapshotError::MissingCell { cell }) => {
                            return JobOutcome::Failed {
                                error: WindowError::MissingCell { cell },
                            };
                        }
                    }
                };

                build_physics(&snapshot, &assets, &models, &mut cache, *key, cancel)
            })
            .build()?;

        Ok(Self { service })
    }
}

impl Deref for CollisionService {
    type Target = KeyedService<PhysicsWorld, WindowError>;

    fn deref(&self) -> &Self::Target {
        &self.service
    }
}

impl DerefMut for CollisionService {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.service
    }
}

/// Captured terrain and static model placements for one collision window.
struct CollisionSnapshot {
    /// Terrain height grids copied under the world lock.
    terrain: openfnv_game::TerrainWindowSnapshot,

    /// Static collision placements copied under the world lock.
    colliders: CollisionWindowSnapshot,
}

/// Physics world and terrain statistics built from one collision snapshot.
struct TerrainPhysics {
    /// Physics world created from the snapshot gravity and terrain.
    physics: PhysicsWorld,

    /// Terrain triangle counts returned while adding snapshot terrain.
    terrain: openfnv_game::TerrainAddStats,
}

/// Why a collision window snapshot could not be captured.
enum SnapshotError {
    /// The worker observed cancellation while copying world state.
    Cancelled,

    /// The requested centre cell is not loaded.
    MissingCell {
        /// FormID of the missing centre cell.
        cell: FormId,
    },
}

/// Copies the world inputs needed by a collision window under a short read lock.
fn snapshot_collision_window(
    world: &World,
    key: WindowKey,
    cancel: &CancelToken,
) -> Result<CollisionSnapshot, SnapshotError> {
    let Some(cell) = world.cell_by_id(key.cell) else {
        return Err(SnapshotError::MissingCell { cell: key.cell });
    };

    if cancel.is_cancelled() {
        return Err(SnapshotError::Cancelled);
    }

    let terrain = openfnv_game::TerrainWindowSnapshot::builder()
        .world(world)
        .cell(cell)
        .radius(key.radius())
        .build();
    let cancelled = || cancel.is_cancelled();
    let Some(colliders) = CollisionWindowSnapshot::builder()
        .world(world)
        .center(cell)
        .radius(key.radius())
        .cancelled(&cancelled)
        .build()
    else {
        return Err(SnapshotError::Cancelled);
    };

    Ok(CollisionSnapshot { terrain, colliders })
}

/// Builds terrain and static colliders for one cell window after snapshotting.
fn build_physics(
    snapshot: &CollisionSnapshot,
    assets: &AssetSource,
    models: &ModelCache,
    cache: &mut CollisionCache,
    key: WindowKey,
    cancel: &CancelToken,
) -> JobOutcome<PhysicsWorld, WindowError> {
    let _span = tracing::trace_span!(
        "build_collision_world",
        cell = key.cell.raw(),
        radius = key.radius()
    )
    .entered();
    let Some(built) = terrain_physics(snapshot, cancel) else {
        return JobOutcome::Cancelled;
    };
    let mut physics = built.physics;
    let terrain = built.terrain;
    let cancelled = || cancel.is_cancelled();
    let Some(colliders) =
        cache.colliders_from_snapshot(&snapshot.colliders, assets, models, &cancelled)
    else {
        return JobOutcome::Cancelled;
    };

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    let collider_stats = apply_colliders(&mut physics, colliders);

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    models.trace_window_cache_metrics(assets, cache.metrics().into());
    report_collision_window(key, &physics, terrain, collider_stats);

    JobOutcome::Completed { value: physics }
}

/// Emits the collision preparation summary and any rejected-shape warning.
fn report_collision_window(
    key: WindowKey,
    physics: &PhysicsWorld,
    terrain: openfnv_game::TerrainAddStats,
    collider_stats: ColliderAddStats,
) {
    if terrain.rejected > 0 || collider_stats.rejected > 0 {
        tracing::warn!(
            cell = key.cell.raw(),
            radius = key.radius(),
            terrain_rejected = terrain.rejected,
            collider_rejected = collider_stats.rejected,
            "collision shapes rejected"
        );
    }

    tracing::info!(
        cell = key.cell.raw(),
        radius = key.radius(),
        bodies = physics.body_count(),
        terrain_rejected = terrain.rejected,
        collider_rejected = collider_stats.rejected,
        "collision prepared"
    );
}

/// Creates the physics world and adds snapshot terrain unless cancelled.
fn terrain_physics(snapshot: &CollisionSnapshot, cancel: &CancelToken) -> Option<TerrainPhysics> {
    if cancel.is_cancelled() {
        return None;
    }

    let mut physics = PhysicsWorld::new(GRAVITY);
    let terrain = openfnv_game::TerrainAddStats::add_to(&mut physics, &snapshot.terrain);

    if cancel.is_cancelled() {
        return None;
    }

    Some(TerrainPhysics { physics, terrain })
}

/// Counts from adding extracted static collider shapes to one physics world.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ColliderAddStats {
    /// Shapes accepted by Rapier.
    added: usize,

    /// Shapes Rapier rejected.
    rejected: usize,
}

/// Adds extracted static collider shapes to one physics world.
fn apply_colliders(
    physics: &mut PhysicsWorld,
    colliders: Vec<openfnv_models::StaticCollider>,
) -> ColliderAddStats {
    let mut stats = ColliderAddStats::default();

    for collider in colliders {
        let added = match collider.shape {
            ColliderShape::Hull { vertices } => {
                physics.add_owned_static_convex_hull(collider.owner, &vertices)
            }
            ColliderShape::Trimesh { vertices, indices } => {
                physics.add_owned_static_trimesh(collider.owner, &vertices, &indices)
            }
            ColliderShape::Sphere { center, radius } => physics.add_owned_static_sphere(
                collider.owner,
                center,
                GameUnits::new(radius.value()),
            ),
            ColliderShape::Capsule {
                first,
                second,
                radius,
            } => physics.add_owned_static_capsule(
                collider.owner,
                first,
                second,
                GameUnits::new(radius.value()),
            ),
        };

        if added.is_some() {
            stats.added += 1;
        } else {
            stats.rejected += 1;
        }
    }

    stats
}
