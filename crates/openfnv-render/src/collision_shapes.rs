//! Local collision shapes and their model cache.

use openfnv_assets::AssetSource;
use openfnv_formats_nif::{BodyOffset, CollisionShape, Nif};

use crate::math::{cross, normalize};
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
/// Boxes, spheres and capsules become sampled convex hulls.
///
/// Assumption to compare with retail: sampled hulls approximate analytic
/// sphere and capsule primitives; check resting and sliding contact behavior
/// against the retail physics path.
// TODO(#366): compare sampled hull contact behavior against retail.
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

/// Builds a sphere approximation from six axis points and eight diagonal points.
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

/// Builds a capsule approximation with a ring at each endpoint and an apex beyond each.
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
pub(crate) fn apply(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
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
