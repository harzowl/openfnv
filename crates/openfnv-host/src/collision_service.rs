//! Background static-world preparation.

use std::ops::{Deref, DerefMut};
use std::sync::{Arc, PoisonError, RwLock};

use bevy::prelude::Resource;
use openfnv_assets::AssetSource;
use openfnv_core::{
    Acceleration, CancelToken, GameUnits, JobOutcome, JobPolicy, KeyedService, WindowError,
    WindowKey,
};
use openfnv_models::{ColliderShape, CollisionCache, ModelCache};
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
    #[builder]
    pub(crate) fn new(
        assets: Arc<AssetSource>,
        world: Arc<RwLock<World>>,
        models: Arc<ModelCache>,

        #[builder(default)] policy: JobPolicy,
    ) -> std::io::Result<Self> {
        let mut cache = CollisionCache::default();
        let service = KeyedService::builder()
            .thread_name("openfnv-collision")
            .policy(policy)
            .worker(move |key: &WindowKey, cancel: &CancelToken| {
                let world = world.read().unwrap_or_else(PoisonError::into_inner);

                build_physics(&world, &assets, &models, &mut cache, *key, cancel)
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

/// Builds terrain and static colliders for one cell window.
fn build_physics(
    world: &World,
    assets: &AssetSource,
    models: &ModelCache,
    cache: &mut CollisionCache,
    key: WindowKey,
    cancel: &CancelToken,
) -> JobOutcome<PhysicsWorld, WindowError> {
    let _span = tracing::trace_span!(
        "build_collision_world",
        cell = key.cell.raw(),
        radius = key.radius
    )
    .entered();
    let Some(cell) = world.cell_by_id(key.cell) else {
        return JobOutcome::Failed {
            error: WindowError::MissingCell { cell: key.cell },
        };
    };

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    let mut physics = PhysicsWorld::new(GRAVITY);
    openfnv_game::add_window_terrain(&mut physics, world, cell, key.radius);

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    let cancelled = || cancel.is_cancelled();
    let Some(colliders) =
        cache.colliders_in_window(world, cell, key.radius, assets, models, &cancelled)
    else {
        return JobOutcome::Cancelled;
    };

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    apply_colliders(&mut physics, colliders);

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    openfnv_models::trace_window_cache_metrics(assets, models, cache.metrics().into());

    tracing::info!(
        cell = key.cell.raw(),
        radius = key.radius,
        bodies = physics.body_count(),
        "collision prepared"
    );

    JobOutcome::Completed { value: physics }
}

/// Adds extracted static collider shapes to one physics world.
fn apply_colliders(physics: &mut PhysicsWorld, colliders: Vec<openfnv_models::StaticCollider>) {
    for collider in colliders {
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
}
