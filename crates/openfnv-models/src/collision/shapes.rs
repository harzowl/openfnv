//! Local collision shapes extracted from one parsed NIF.

use openfnv_core::{Extents, Offset, Position, TransformMatrix, TransformRow, Triangle};
use openfnv_formats_nif::{BodyOffset, CollisionShape, Nif, Radius};

/// Game units per Havok unit for collision dimensions and local offsets.
const HAVOK_SCALE: f32 = 7.0;

/// One collision shape in NIF space, after the Havok scale.
#[derive(Debug, Clone, PartialEq)]
pub enum LocalShape {
    /// A hull that Rapier builds as a convex shape.
    Hull {
        /// Points of the hull in NIF space.
        vertices: Vec<Position>,
    },

    /// A mesh that Rapier builds as a triangle mesh.
    Mesh {
        /// Points of the mesh in NIF space.
        vertices: Vec<Position>,

        /// Triangle indices into `vertices`.
        indices: Vec<Triangle>,
    },

    /// An analytic sphere in NIF space.
    Sphere {
        /// Sphere centre in NIF space.
        center: Position,

        /// Sphere radius in game units after Havok scaling.
        radius: Radius,
    },

    /// An analytic capsule segment in NIF space.
    Capsule {
        /// First segment endpoint in NIF space.
        first: Position,

        /// Second segment endpoint in NIF space.
        second: Position,

        /// Capsule radius in game units after Havok scaling.
        radius: Radius,
    },
}

/// One local collision shape paired with its body-local transform.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalCollider {
    /// Body-local transform applied to the shape in NIF space.
    pub transform: TransformMatrix,

    /// Collision shape expressed in NIF space before `transform`.
    pub shape: LocalShape,
}

/// Local body transforms and shapes, cached per parsed model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalColliders {
    /// Colliders in NIF traversal order.
    colliders: Vec<LocalCollider>,
}

impl LocalColliders {
    /// Extracts the collision shapes of one parsed NIF in NIF space.
    ///
    /// Boxes become convex hulls; spheres and capsules keep their analytic
    /// primitives their Havok shapes represent. Returns `None` when collision
    /// traversal fails so a bad model does not fail the whole scene.
    pub(crate) fn from_nif(nif: &Nif) -> Option<Self> {
        let colliders = nif
            .collision_bodies()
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
                        center: Position::ZERO,
                        radius: radius.scaled(HAVOK_SCALE),
                    },
                    CollisionShape::Capsule {
                        first,
                        second,
                        radius,
                    } => LocalShape::Capsule {
                        first: scale_vertex(first),
                        second: scale_vertex(second),
                        radius: radius.scaled(HAVOK_SCALE),
                    },
                };

                let transform = match body.offset {
                    Some(offset) => body.transform.multiply(&body_offset_matrix(offset)),
                    None => body.transform,
                };

                LocalCollider { transform, shape }
            })
            .collect();

        Some(Self { colliders })
    }

    /// Returns the colliders in NIF traversal order.
    pub fn as_slice(&self) -> &[LocalCollider] {
        &self.colliders
    }
}

/// Scales one Havok-space point to game units.
fn scale_vertex(vertex: Position) -> Position {
    vertex.scaled(HAVOK_SCALE)
}

/// Scales Havok vertices to game units.
fn scale(vertices: Vec<Position>) -> Vec<Position> {
    vertices.into_iter().map(scale_vertex).collect()
}

/// Builds a body-local matrix from a quaternion and a translation in Havok units.
fn body_offset_matrix(offset: BodyOffset) -> TransformMatrix {
    let x = offset.rotation.x;
    let y = offset.rotation.y;
    let z = offset.rotation.z;
    let w = offset.rotation.w;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;
    let translation: Offset = offset.translation.scaled(HAVOK_SCALE);

    TransformMatrix::from_rows(
        TransformRow::new(
            1.0 - 2.0 * (yy + zz),
            2.0 * (xy - wz),
            2.0 * (xz + wy),
            translation.x,
        ),
        TransformRow::new(
            2.0 * (xy + wz),
            1.0 - 2.0 * (xx + zz),
            2.0 * (yz - wx),
            translation.y,
        ),
        TransformRow::new(
            2.0 * (xz - wy),
            2.0 * (yz + wx),
            1.0 - 2.0 * (xx + yy),
            translation.z,
        ),
    )
}

/// Builds the eight corners of a box.
fn box_hull(half_extents: Extents) -> Vec<Position> {
    let mut vertices = Vec::with_capacity(8);

    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                vertices.push(Position::new(
                    half_extents.x * sx,
                    half_extents.y * sy,
                    half_extents.z * sz,
                ));
            }
        }
    }

    vertices
}

#[cfg(test)]
mod tests;
