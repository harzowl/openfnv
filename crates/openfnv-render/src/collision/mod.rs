//! Static collision geometry from a runtime cell.

pub(crate) mod shapes;

use std::collections::{HashMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position, TransformMatrix, Triangle};
use openfnv_data::{RecordKind, StaticCollectionPart};
use openfnv_world::{CellHandle, World};

use crate::collision::shapes::{LocalColliders, LocalShape, load_colliders, transform_vertices};
use crate::{multiply, placement_transform, reference_transform};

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

/// Parsed collision models kept across cell rebuilds.
#[derive(Default, bevy::prelude::Resource)]
pub struct ColliderCache {
    /// Model path to parsed colliders; a failed parse is cached as `None`.
    models: HashMap<String, Option<LocalColliders>>,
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
    let mut cache = ColliderCache::default();

    colliders_for_window(&mut cache, world, cell, 0, assets)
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
    let mut cache = ColliderCache::default();

    colliders_for_window(&mut cache, world, cell, radius, assets)
}

/// Builds world-space collision geometry for a window, reusing parsed models.
#[must_use]
pub fn static_colliders_around_cached(
    cache: &mut ColliderCache,
    world: &World,
    cell: CellHandle,
    radius: i32,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    colliders_for_window(cache, world, cell, radius, assets)
}

/// Builds the colliders of one cell window with one model cache.
///
/// Enabled persistent references live outside their cells' reference lists, so
/// they are added from the position-filtered window like the render scene.
fn colliders_for_window(
    cache: &mut ColliderCache,
    world: &World,
    center: CellHandle,
    radius: i32,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    let span = tracing::trace_span!(
        "build_static_colliders",
        cells = tracing::field::Empty,
        references = tracing::field::Empty,
        colliders = tracing::field::Empty
    );
    let _enter = span.enter();
    let cells = world.cells_around(center, radius);
    span.record("cells", cells.len());

    let mut result = Vec::new();
    let mut in_cells = HashSet::new();
    let mut references = 0usize;

    for handle in cells {
        let Some(cell) = world.cell(handle) else {
            continue;
        };

        for reference_handle in cell.references() {
            in_cells.insert(*reference_handle);

            if !world.reference_enabled(*reference_handle) {
                continue;
            }

            references += 1;

            let Some(reference) = world.reference(*reference_handle) else {
                continue;
            };

            result.extend(colliders_for_reference(world, reference, assets, cache));
        }
    }

    references +=
        add_persistent_colliders(&mut result, world, center, radius, &in_cells, assets, cache);

    span.record("references", references);
    span.record("colliders", result.len());

    result
}

/// Adds enabled persistent references that are not part of a cell reference list.
fn add_persistent_colliders(
    result: &mut Vec<StaticCollider>,
    world: &World,
    center: CellHandle,
    radius: i32,
    in_cells: &HashSet<openfnv_world::ReferenceHandle>,
    assets: &AssetSource,
    cache: &mut ColliderCache,
) -> usize {
    let mut references = 0usize;

    for reference_handle in world.references_in_window(center, radius) {
        if in_cells.contains(&reference_handle) {
            continue;
        }

        let Some(reference) = world.reference(reference_handle) else {
            continue;
        };

        references += 1;
        result.extend(colliders_for_reference(world, reference, assets, cache));
    }

    references
}

/// Builds the world-space colliders of one static reference.
///
/// Other record kinds and references without a model contribute nothing.
pub(crate) fn colliders_for_reference(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    cache: &mut ColliderCache,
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
    cache: &mut ColliderCache,
) -> Vec<StaticCollider> {
    let Some(colliders) = form_colliders(world, reference.base(), assets, cache) else {
        return Vec::new();
    };
    let transform = reference_transform(reference.data());

    colliders
        .iter()
        .map(|(local, shape)| place_shape(owner, shape, &multiply(&transform, local)))
        .collect()
}

/// Places every part of a static collection under the collection reference.
fn collection_colliders(
    owner: FormId,
    reference: &openfnv_world::Reference,
    world: &World,
    assets: &AssetSource,
    cache: &mut ColliderCache,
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
    cache: &mut ColliderCache,
) -> Vec<StaticCollider> {
    let Some(form) = world.form(part.base) else {
        return Vec::new();
    };
    let Some(colliders) = form_colliders(world, form, assets, cache) else {
        return Vec::new();
    };
    let mut result = Vec::new();

    for placement in &part.placements {
        let transform = multiply(base, &placement_transform(placement));

        for (local, shape) in colliders {
            result.push(place_shape(owner, shape, &multiply(&transform, local)));
        }
    }

    result
}

/// Returns a static form's model path, or `None` when it has no static component.
fn static_model(world: &World, form: openfnv_world::FormHandle) -> Option<&str> {
    world
        .static_data(form)
        .and_then(|stat| stat.model.as_deref())
}

/// Resolves a static form's model path and returns that model's cached colliders.
fn form_colliders<'a>(
    world: &World,
    form: openfnv_world::FormHandle,
    assets: &AssetSource,
    cache: &'a mut ColliderCache,
) -> Option<&'a LocalColliders> {
    let model = static_model(world, form)?;

    model_colliders(model, assets, cache)
}

/// Returns a model's colliders, parsing and scaling it on first use.
fn model_colliders<'a>(
    model: &str,
    assets: &AssetSource,
    cache: &'a mut ColliderCache,
) -> Option<&'a LocalColliders> {
    cache
        .models
        .entry(model.to_string())
        .or_insert_with(|| load_colliders(assets, model))
        .as_ref()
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
