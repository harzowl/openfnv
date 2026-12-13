//! Static collision geometry from a runtime cell.

use std::collections::HashMap;

use openfnv_assets::AssetSource;
use openfnv_data::{RecordKind, StaticCollectionPart};
use openfnv_formats_nif::{BodyOffset, CollisionShape, Nif};
use openfnv_world::{CellHandle, World};

use crate::camera::{cross, normalize};
use crate::{multiply, placement_transform, reference_transform};

/// Game units per Havok unit for collision dimensions and local offsets.
const HAVOK_SCALE: f32 = 7.0;

/// World-space collision geometry for one static body.
#[derive(Debug, Clone, PartialEq)]
pub enum StaticCollider {
    /// A convex hull.
    Hull {
        /// Hull vertices in game space.
        vertices: Vec<[f32; 3]>,
    },

    /// A triangle mesh.
    Trimesh {
        /// Mesh vertices in game space.
        vertices: Vec<[f32; 3]>,

        /// Triangle indices.
        indices: Vec<[u32; 3]>,
    },
}

/// One collision shape in NIF space.
enum LocalShape {
    /// Convex hull vertices.
    Hull {
        /// Hull vertices.
        vertices: Vec<[f32; 3]>,
    },

    /// Mesh vertices and triangles.
    Mesh {
        /// Mesh vertices.
        vertices: Vec<[f32; 3]>,

        /// Triangle indices.
        indices: Vec<[u32; 3]>,
    },
}

/// Local body transform and shape, cached per model.
type LocalColliders = Vec<([[f32; 4]; 4], LocalShape)>;

/// Builds world-space collision geometry for a cell's static references.
///
/// The first slice covers `STAT` and `MSTT` models. `SCOL` parts, body offsets
/// and wrapper transforms follow.
#[must_use]
pub fn static_colliders(
    world: &World,
    cell: CellHandle,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    colliders_for_cells(world, &[cell], assets)
}

/// Builds world-space collision geometry for an exterior cell window.
#[must_use]
pub fn static_colliders_around(
    world: &World,
    cell: CellHandle,
    radius: i32,
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    colliders_for_cells(world, &world.cells_around(cell, radius), assets)
}

/// Builds the colliders of several cells with one model cache.
fn colliders_for_cells(
    world: &World,
    cells: &[CellHandle],
    assets: &AssetSource,
) -> Vec<StaticCollider> {
    let mut result = Vec::new();
    let mut cache: HashMap<String, Option<LocalColliders>> = HashMap::new();

    for handle in cells {
        let Some(cell) = world.cell(*handle) else {
            continue;
        };

        for reference_handle in cell.references() {
            let Some(reference) = world.reference(*reference_handle) else {
                continue;
            };

            result.extend(colliders_for_reference(
                world, reference, assets, &mut cache,
            ));
        }
    }

    result
}

/// Builds the world-space colliders of one static reference.
fn colliders_for_reference(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    cache: &mut HashMap<String, Option<LocalColliders>>,
) -> Vec<StaticCollider> {
    let Some(form) = world.form_data(reference.base()) else {
        return Vec::new();
    };

    match form.kind() {
        RecordKind::Static => reference_colliders(world, reference, assets, cache),
        RecordKind::StaticCollection => collection_colliders(reference, world, assets, cache),
        _ => Vec::new(),
    }
}

/// Builds the colliders of one static reference.
fn reference_colliders(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    models: &mut HashMap<String, Option<LocalColliders>>,
) -> Vec<StaticCollider> {
    let Some(colliders) = form_colliders(world, reference.base(), assets, models) else {
        return Vec::new();
    };
    let transform = reference_transform(reference.data());

    colliders
        .iter()
        .map(|(local, shape)| place_shape(shape, &multiply(&transform, local)))
        .collect()
}

/// Builds the colliders of every placement in a static collection.
fn collection_colliders(
    reference: &openfnv_world::Reference,
    world: &World,
    assets: &AssetSource,
    models: &mut HashMap<String, Option<LocalColliders>>,
) -> Vec<StaticCollider> {
    let Some(collection) = world.static_collection_data(reference.base()) else {
        return Vec::new();
    };
    let base = reference_transform(reference.data());
    let mut result = Vec::new();

    for part in &collection.parts {
        result.extend(part_colliders(part, &base, world, assets, models));
    }

    result
}

/// Builds the colliders of one collection part placement.
fn part_colliders(
    part: &StaticCollectionPart,
    base: &[[f32; 4]; 4],
    world: &World,
    assets: &AssetSource,
    cache: &mut HashMap<String, Option<LocalColliders>>,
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
            result.push(place_shape(shape, &multiply(&transform, local)));
        }
    }

    result
}

/// Returns a static form's model path.
fn static_model(world: &World, form: openfnv_world::FormHandle) -> Option<&str> {
    world
        .static_data(form)
        .and_then(|stat| stat.model.as_deref())
}

/// Returns one static form's cached colliders.
fn form_colliders<'a>(
    world: &World,
    form: openfnv_world::FormHandle,
    assets: &AssetSource,
    cache: &'a mut HashMap<String, Option<LocalColliders>>,
) -> Option<&'a LocalColliders> {
    let model = static_model(world, form)?;

    model_colliders(model, assets, cache)
}

/// Returns one model's cached colliders.
fn model_colliders<'a>(
    model: &str,
    assets: &AssetSource,
    cache: &'a mut HashMap<String, Option<LocalColliders>>,
) -> Option<&'a LocalColliders> {
    cache
        .entry(model.to_string())
        .or_insert_with(|| load_colliders(assets, model))
        .as_ref()
}

/// Transforms one local shape into world space.
fn place_shape(shape: &LocalShape, world_matrix: &[[f32; 4]; 4]) -> StaticCollider {
    match shape {
        LocalShape::Hull { vertices } => StaticCollider::Hull {
            vertices: transform_vertices(vertices, world_matrix),
        },
        LocalShape::Mesh { vertices, indices } => StaticCollider::Trimesh {
            vertices: transform_vertices(vertices, world_matrix),
            indices: indices.clone(),
        },
    }
}

/// Applies a matrix to every vertex.
fn transform_vertices(vertices: &[[f32; 3]], matrix: &[[f32; 4]; 4]) -> Vec<[f32; 3]> {
    vertices
        .iter()
        .map(|vertex| apply(matrix, *vertex))
        .collect()
}

/// Loads the collision shapes of one model in NIF space.
fn load_colliders(assets: &AssetSource, model: &str) -> Option<LocalColliders> {
    let nif = Nif::from_bytes(assets.read_model(model)?).ok()?;

    Some(
        nif.collision_bodies()
            .ok()?
            .into_iter()
            .map(|body| {
                let shape = match body.shape {
                    CollisionShape::ConvexHull { vertices } => LocalShape::Hull {
                        vertices: scale(vertices),
                    },
                    CollisionShape::Trimesh {
                        vertices,
                        triangles,
                    } => LocalShape::Mesh {
                        vertices: scale(vertices),
                        indices: triangles,
                    },
                    CollisionShape::Cuboid { half_extents } => LocalShape::Hull {
                        vertices: scale(box_hull(half_extents)),
                    },
                    CollisionShape::Sphere { radius } => LocalShape::Hull {
                        vertices: scale(sphere_hull(radius)),
                    },
                    CollisionShape::Capsule {
                        first,
                        second,
                        radius,
                    } => LocalShape::Hull {
                        vertices: scale(capsule_hull(first, second, radius)),
                    },
                };

                let transform = match body.offset {
                    Some(offset) => multiply(&body.transform, &body_offset_matrix(offset)),
                    None => body.transform,
                };

                (transform, shape)
            })
            .collect(),
    )
}

/// Scales Havok vertices to game units.
fn scale(vertices: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    vertices
        .into_iter()
        .map(|vertex| {
            [
                vertex[0] * HAVOK_SCALE,
                vertex[1] * HAVOK_SCALE,
                vertex[2] * HAVOK_SCALE,
            ]
        })
        .collect()
}

/// Builds a body-local offset matrix.
fn body_offset_matrix(offset: BodyOffset) -> [[f32; 4]; 4] {
    let [x, y, z, w] = offset.rotation;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    [
        [
            1.0 - 2.0 * (yy + zz),
            2.0 * (xy - wz),
            2.0 * (xz + wy),
            offset.translation[0] * HAVOK_SCALE,
        ],
        [
            2.0 * (xy + wz),
            1.0 - 2.0 * (xx + zz),
            2.0 * (yz - wx),
            offset.translation[1] * HAVOK_SCALE,
        ],
        [
            2.0 * (xz - wy),
            2.0 * (yz + wx),
            1.0 - 2.0 * (xx + yy),
            offset.translation[2] * HAVOK_SCALE,
        ],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Builds the eight corners of a box.
fn box_hull(half_extents: [f32; 3]) -> Vec<[f32; 3]> {
    let [x, y, z] = half_extents;
    let mut vertices = Vec::with_capacity(8);

    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                vertices.push([x * sx, y * sy, z * sz]);
            }
        }
    }

    vertices
}

/// Builds a sampled sphere hull.
fn sphere_hull(radius: f32) -> Vec<[f32; 3]> {
    let diagonal = radius / 3.0f32.sqrt();
    let mut vertices = vec![
        [radius, 0.0, 0.0],
        [-radius, 0.0, 0.0],
        [0.0, radius, 0.0],
        [0.0, -radius, 0.0],
        [0.0, 0.0, radius],
        [0.0, 0.0, -radius],
    ];

    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                vertices.push([diagonal * sx, diagonal * sy, diagonal * sz]);
            }
        }
    }

    vertices
}

/// Builds a sampled capsule hull.
fn capsule_hull(first: [f32; 3], second: [f32; 3], radius: f32) -> Vec<[f32; 3]> {
    let axis = normalize([
        second[0] - first[0],
        second[1] - first[1],
        second[2] - first[2],
    ]);
    let helper = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let right = normalize(cross(axis, helper));
    let up = cross(axis, right);
    let mut vertices = Vec::with_capacity(18);

    for endpoint in [first, second] {
        for step in 0..8 {
            let angle = step as f32 * std::f32::consts::TAU / 8.0;
            let (sine, cosine) = angle.sin_cos();

            vertices.push([
                endpoint[0] + (right[0] * cosine + up[0] * sine) * radius,
                endpoint[1] + (right[1] * cosine + up[1] * sine) * radius,
                endpoint[2] + (right[2] * cosine + up[2] * sine) * radius,
            ]);
        }
    }

    vertices.push([
        first[0] - axis[0] * radius,
        first[1] - axis[1] * radius,
        first[2] - axis[2] * radius,
    ]);
    vertices.push([
        second[0] + axis[0] * radius,
        second[1] + axis[1] * radius,
        second[2] + axis[2] * radius,
    ]);

    vertices
}

/// Applies a column-vector matrix to a point.
fn apply(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * point[0] + matrix[0][1] * point[1] + matrix[0][2] * point[2] + matrix[0][3],
        matrix[1][0] * point[0] + matrix[1][1] * point[1] + matrix[1][2] * point[2] + matrix[1][3],
        matrix[2][0] * point[0] + matrix[2][1] * point[1] + matrix[2][2] * point[2] + matrix[2][3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_offset_rotates_and_scales_its_translation() {
        let half = std::f32::consts::FRAC_PI_4;
        let offset = BodyOffset {
            translation: [1.0, 0.0, 0.0],
            rotation: [0.0, 0.0, half.sin(), half.cos()],
        };
        let matrix = body_offset_matrix(offset);

        assert!((matrix[0][3] - 7.0).abs() < 1e-6);

        let rotated = apply(&matrix, [1.0, 0.0, 0.0]);
        assert!((rotated[0] - 7.0).abs() < 1e-6, "{rotated:?}");
        assert!((rotated[1] - 1.0).abs() < 1e-6, "{rotated:?}");
    }

    #[test]
    fn primitive_hulls_have_sample_points() {
        assert_eq!(box_hull([1.0; 3]).len(), 8);
        assert!(sphere_hull(1.0).len() >= 6);
        assert!(capsule_hull([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5).len() >= 10);
    }
}
