//! Static collision geometry from a runtime cell.

use std::collections::HashMap;

use openfnv_assets::AssetSource;
use openfnv_data::RecordKind;
use openfnv_formats_nif::{CollisionShape, Nif};
use openfnv_world::{CellHandle, World};

use crate::{multiply, reference_transform};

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
    let mut result = Vec::new();
    let mut cache: HashMap<String, Option<LocalColliders>> = HashMap::new();
    let Some(cell) = world.cell(cell) else {
        return result;
    };

    for reference_handle in cell.references() {
        let Some(reference) = world.reference(*reference_handle) else {
            continue;
        };

        result.extend(colliders_for_reference(
            world, reference, assets, &mut cache,
        ));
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

    if form.kind() != RecordKind::Static {
        return Vec::new();
    }

    let Some(model) = world
        .static_data(reference.base())
        .and_then(|stat| stat.model.as_deref())
    else {
        return Vec::new();
    };
    let Some(colliders) = cache
        .entry(model.to_string())
        .or_insert_with(|| load_colliders(assets, model))
        .as_ref()
    else {
        return Vec::new();
    };
    let transform = reference_transform(reference.data());
    let mut result = Vec::new();

    for (local, shape) in colliders {
        let world_matrix = multiply(&transform, local);

        result.push(place_shape(shape, &world_matrix));
    }

    result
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
                };

                (body.transform, shape)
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

/// Applies a column-vector matrix to a point.
fn apply(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * point[0] + matrix[0][1] * point[1] + matrix[0][2] * point[2] + matrix[0][3],
        matrix[1][0] * point[0] + matrix[1][1] * point[1] + matrix[1][2] * point[2] + matrix[1][3],
        matrix[2][0] * point[0] + matrix[2][1] * point[1] + matrix[2][2] * point[2] + matrix[2][3],
    ]
}
