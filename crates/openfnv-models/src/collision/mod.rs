//! Static collision geometry from a runtime cell.

mod cache;
pub(crate) mod shapes;

pub use cache::{CollisionCache, CollisionCacheMetrics, MAX_CACHED_COLLIDER_CHUNKS};

use std::sync::Arc;

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position, TransformMatrix, Triangle};
use openfnv_data::{RecordKind, StaticCollectionPart};
use openfnv_world::{CellHandle, World};

use crate::cache::{Model, ModelCache};
use crate::collision::shapes::{LocalShape, transform_vertices};
use crate::transform::{multiply, placement_transform, reference_transform};

/// World-space collision geometry for one placed reference.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticCollider {
    /// FormID of the placed reference that owns this collider.
    pub owner: FormId,

    /// World-space shape placed from the reference's model.
    pub shape: ColliderShape,
}

/// One world-space collision shape.
#[derive(Debug, Clone, PartialEq)]
pub enum ColliderShape {
    /// Convex hull built from the collider vertices.
    Hull {
        /// Hull vertices in game space.
        vertices: Vec<Position>,
    },

    /// A triangle mesh.
    Trimesh {
        /// Mesh vertices in game space.
        vertices: Vec<Position>,

        /// Triangle indices into `vertices`.
        indices: Vec<Triangle>,
    },

    /// An analytic sphere.
    Sphere {
        /// Sphere centre in game space.
        center: Position,

        /// Sphere radius in game units.
        radius: f32,
    },

    /// An analytic capsule segment.
    Capsule {
        /// First segment endpoint in game space.
        first: Position,

        /// Second segment endpoint in game space.
        second: Position,

        /// Capsule radius in game units.
        radius: f32,
    },
}

/// Builds world-space collision geometry for a cell's static references.
///
/// Covers `STAT` and `MSTT` models plus `SCOL` parts with their body offsets
/// and wrapper transforms.
#[must_use]
pub fn static_colliders(
    world: &World,
    cell: CellHandle,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    static_colliders_around(world, cell, 0, assets)
}

/// Builds world-space collision geometry for an exterior cell window.
///
/// `radius` counts cells outward from `cell`, so zero is the cell alone.
#[must_use]
pub fn static_colliders_around(
    world: &World,
    cell: CellHandle,
    radius: i32,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    let models = ModelCache::default();
    let mut cache = CollisionCache::default();

    cache
        .colliders_in_window(world, cell, radius, assets, &models, &|| false)
        .unwrap_or_default()
}

/// Builds world-space collision geometry for a window, reusing parsed models.
///
/// The cache is shared with scene extraction, so a model already parsed for
/// rendering does not reopen or reparse the NIF for collision.
#[must_use]
pub fn static_colliders_around_cached(
    cache: &ModelCache,
    world: &World,
    cell: CellHandle,
    radius: i32,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    static_colliders_around_cancellable(cache, world, cell, radius, assets, || false)
        .unwrap_or_default()
}

/// Builds a window's colliders, stopping when `cancelled` becomes true.
///
/// Returns `None` when cancellation was observed before the build completed,
/// so a superseded streaming request does not finish or report stale output.
#[must_use]
pub fn static_colliders_around_cancellable(
    cache: &ModelCache,
    world: &World,
    cell: CellHandle,
    radius: i32,
    assets: &AssetSource,
    cancelled: impl Fn() -> bool,
) -> Option<Vec<StaticCollider>> {
    let mut chunks = CollisionCache::default();

    chunks.colliders_in_window(world, cell, radius, assets, cache, &cancelled)
}

/// Builds the world-space colliders of one static reference.
///
/// Other record kinds and references without a model contribute nothing.
pub fn colliders_for_reference(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    cache: &ModelCache,
) -> Vec<StaticCollider> {
    let Some(form) = world.form_data(reference.base()) else {
        return Vec::new();
    };
    let Some(owner) = world.form_data(reference.form()).map(|value| value.id()) else {
        return Vec::new();
    };

    match form.kind() {
        RecordKind::Static | RecordKind::Door => {
            reference_colliders(owner, world, reference, assets, cache)
        }
        RecordKind::StaticCollection => {
            collection_colliders(owner, reference, world, assets, cache)
        }
        _ => Vec::new(),
    }
}

/// Combines the model's body transforms with the reference's world pose.
fn reference_colliders(
    owner: FormId,
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    cache: &ModelCache,
) -> Vec<StaticCollider> {
    with_model_colliders(world, reference.base(), assets, cache, |colliders| {
        let transform = reference_transform(reference.data());

        colliders
            .iter()
            .map(|(local, shape)| place_shape(owner, shape, &multiply(&transform, local)))
            .collect()
    })
    .unwrap_or_default()
}

/// Places every part of a static collection under the collection reference.
fn collection_colliders(
    owner: FormId,
    reference: &openfnv_world::Reference,
    world: &World,
    assets: &AssetSource,
    cache: &ModelCache,
) -> Vec<StaticCollider> {
    let Some(collection) = world.static_collection_data(reference.base()) else {
        return Vec::new();
    };
    let base = reference_transform(reference.data());
    let mut result = Vec::new();

    for part in &collection.parts {
        result.extend(part_colliders(owner, part, &base, world, assets, cache));
    }

    result
}

/// Places each part placement under a transform shared by the part's colliders.
fn part_colliders(
    owner: FormId,
    part: &StaticCollectionPart,
    base: &TransformMatrix,
    world: &World,
    assets: &AssetSource,
    cache: &ModelCache,
) -> Vec<StaticCollider> {
    let Some(form) = world.form(part.base) else {
        return Vec::new();
    };

    with_model_colliders(world, form, assets, cache, |colliders| {
        let mut result = Vec::new();

        for placement in &part.placements {
            let transform = multiply(base, &placement_transform(placement));

            for (local, shape) in colliders {
                result.push(place_shape(owner, shape, &multiply(&transform, local)));
            }
        }

        result
    })
    .unwrap_or_default()
}

/// Returns a static form's model path, or `None` when it has no static component.
fn static_model(world: &World, form: openfnv_world::FormHandle) -> Option<&str> {
    world
        .static_data(form)
        .and_then(|stat| stat.model.as_deref())
}

/// Resolves a static form's model path and returns the shared parsed model.
fn form_model(
    world: &World,
    form: openfnv_world::FormHandle,
    assets: &AssetSource,
    cache: &ModelCache,
) -> Option<Arc<Model>> {
    let model = static_model(world, form)?;

    cache.model(assets, model)
}

/// Runs a callback over one form's cached collision shapes.
fn with_model_colliders<R>(
    world: &World,
    form: openfnv_world::FormHandle,
    assets: &AssetSource,
    cache: &ModelCache,
    apply: impl FnOnce(&shapes::LocalColliders) -> R,
) -> Option<R> {
    let model = form_model(world, form, assets, cache)?;
    let colliders = model.colliders()?;

    Some(apply(colliders))
}

/// Transforms one local shape into world space under its owning reference.
pub(crate) fn place_shape(
    owner: FormId,
    shape: &LocalShape,
    world_matrix: &TransformMatrix,
) -> StaticCollider {
    let shape = match shape {
        LocalShape::Hull { vertices } => ColliderShape::Hull {
            vertices: transform_vertices(vertices, world_matrix),
        },
        LocalShape::Mesh { vertices, indices } => ColliderShape::Trimesh {
            vertices: transform_vertices(vertices, world_matrix),
            indices: indices.clone(),
        },
        LocalShape::Sphere { center, radius } => ColliderShape::Sphere {
            center: world_matrix.transform_point(*center),
            radius: radius * matrix_scale(world_matrix),
        },
        LocalShape::Capsule {
            first,
            second,
            radius,
        } => ColliderShape::Capsule {
            first: world_matrix.transform_point(*first),
            second: world_matrix.transform_point(*second),
            radius: radius * matrix_scale(world_matrix),
        },
    };

    StaticCollider { owner, shape }
}

/// Returns the uniform scale component of a world matrix.
fn matrix_scale(matrix: &TransformMatrix) -> f32 {
    let column = |x: f32, y: f32, z: f32| (x * x + y * y + z * z).sqrt();
    let x = column(matrix.first_row.x, matrix.second_row.x, matrix.third_row.x);
    let y = column(matrix.first_row.y, matrix.second_row.y, matrix.third_row.y);
    let z = column(matrix.first_row.z, matrix.second_row.z, matrix.third_row.z);

    (x * y * z).cbrt()
}
