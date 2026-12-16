//! Local collision shapes and their model cache.

use openfnv_assets::AssetSource;
use openfnv_formats_nif::{BodyOffset, CollisionShape, Nif};

use crate::transform::multiply;

/// Game units per Havok unit for collision dimensions and local offsets.
const HAVOK_SCALE: f32 = 7.0;

/// One collision shape in NIF space, after the Havok scale.
pub(crate) enum LocalShape {
    /// A hull that Rapier builds as a convex shape.
    Hull {
        /// Points of the hull in NIF space.
        vertices: Vec<[f32; 3]>,
    },

    /// A mesh that Rapier builds as a triangle mesh.
    Mesh {
        /// Points of the mesh in NIF space.
        vertices: Vec<[f32; 3]>,

        /// Triangle indices into `vertices`.
        indices: Vec<[u32; 3]>,
    },

    /// An analytic sphere in NIF space.
    Sphere {
        /// Sphere centre in NIF space.
        center: [f32; 3],

        /// Sphere radius in game units after Havok scaling.
        radius: f32,
    },

    /// An analytic capsule segment in NIF space.
    Capsule {
        /// First segment endpoint in NIF space.
        first: [f32; 3],

        /// Second segment endpoint in NIF space.
        second: [f32; 3],

        /// Capsule radius in game units after Havok scaling.
        radius: f32,
    },
}

/// Local body transform and shape, cached per model.
pub(crate) type LocalColliders = Vec<([[f32; 4]; 4], LocalShape)>;

/// Applies a matrix to every vertex, returning a new list.
pub(crate) fn transform_vertices(vertices: &[[f32; 3]], matrix: &[[f32; 4]; 4]) -> Vec<[f32; 3]> {
    vertices
        .iter()
        .map(|vertex| apply(matrix, *vertex))
        .collect()
}

/// Loads the collision shapes of one model in NIF space.
///
/// Boxes become convex hulls; spheres and capsules keep their analytic
/// primitives their Havok shapes represent.
pub(crate) fn load_colliders(assets: &AssetSource, model: &str) -> Option<LocalColliders> {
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
                    CollisionShape::Sphere { radius } => LocalShape::Sphere {
                        center: [0.0; 3],
                        radius: radius * HAVOK_SCALE,
                    },
                    CollisionShape::Capsule {
                        first,
                        second,
                        radius,
                    } => LocalShape::Capsule {
                        first: scale_vertex(first),
                        second: scale_vertex(second),
                        radius: radius * HAVOK_SCALE,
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

/// Scales one Havok-space point to game units.
fn scale_vertex(vertex: [f32; 3]) -> [f32; 3] {
    [
        vertex[0] * HAVOK_SCALE,
        vertex[1] * HAVOK_SCALE,
        vertex[2] * HAVOK_SCALE,
    ]
}

/// Scales Havok vertices to game units.
fn scale(vertices: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    vertices.into_iter().map(scale_vertex).collect()
}

/// Builds a body-local matrix from a quaternion and a translation in Havok units.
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

/// Applies a column-vector matrix to a point.
pub(crate) fn apply(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * point[0] + matrix[0][1] * point[1] + matrix[0][2] * point[2] + matrix[0][3],
        matrix[1][0] * point[0] + matrix[1][1] * point[1] + matrix[1][2] * point[2] + matrix[1][3],
        matrix[2][0] * point[0] + matrix[2][1] * point[1] + matrix[2][2] * point[2] + matrix[2][3],
    ]
}

#[cfg(test)]
mod tests;
