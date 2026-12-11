//! Visual bounds for interaction anchors.

use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use openfnv_engine::{ConvertedEntity, ConvertedNif};

use crate::raycast::InteractionBounds;

/// Returns the union of a converted NIF's mesh bounds in its local frame.
pub(super) fn converted_bounds(nif: &ConvertedNif) -> Option<InteractionBounds> {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut found = false;

    for root in &nif.roots {
        walk(root, Transform::IDENTITY, &mut min, &mut max, &mut found);
    }

    found.then_some(InteractionBounds { min, max })
}

/// Walks one converted entity and unions its mesh bounds.
fn walk(
    entity: &ConvertedEntity,
    parent: Transform,
    min: &mut Vec3,
    max: &mut Vec3,
    found: &mut bool,
) {
    let transform = parent.mul_transform(entity.transform);

    if let Some(mesh) = &entity.mesh {
        union_mesh_bounds(&transform, mesh.bounds, min, max, found);
    }

    for child in &entity.children {
        walk(child, transform, min, max, found);
    }
}

/// Unions one mesh's eight transformed corners.
fn union_mesh_bounds(
    transform: &Transform,
    bounds: Aabb3d,
    min: &mut Vec3,
    max: &mut Vec3,
    found: &mut bool,
) {
    let lower = Vec3::from(bounds.min);
    let upper = Vec3::from(bounds.max);

    for x in [lower.x, upper.x] {
        for y in [lower.y, upper.y] {
            for z in [lower.z, upper.z] {
                let point = transform.transform_point(Vec3::new(x, y, z));
                *min = min.min(point);
                *max = max.max(point);
                *found = true;
            }
        }
    }
}

/// Unions one model's local bounds into the accumulated reference bounds.
pub(super) fn merge_bounds(
    current: Option<InteractionBounds>,
    next: InteractionBounds,
) -> InteractionBounds {
    match current {
        Some(current) => InteractionBounds {
            min: current.min.min(next.min),
            max: current.max.max(next.max),
        },
        None => next,
    }
}
