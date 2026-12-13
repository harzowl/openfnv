//! Static collision hulls from a runtime cell.

use std::collections::HashMap;

use openfnv_assets::AssetSource;
use openfnv_data::RecordKind;
use openfnv_formats_nif::{CollisionShape, Nif};
use openfnv_world::{CellHandle, World};

use crate::{multiply, reference_transform};

/// Game units per Havok unit for collision dimensions and local offsets.
const HAVOK_SCALE: f32 = 7.0;

/// One world-space convex hull.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticHull {
    /// Hull vertices in game space.
    pub vertices: Vec<[f32; 3]>,
}

/// Local body transform and vertices, cached per model.
type LocalHulls = Vec<([[f32; 4]; 4], Vec<[f32; 3]>)>;

/// Builds world-space convex hulls for a cell's static references.
///
/// The first slice covers `STAT` and `MSTT` models. `SCOL` parts, body offsets
/// and the other shapes follow.
#[must_use]
pub fn static_hulls(world: &World, cell: CellHandle, assets: &AssetSource) -> Vec<StaticHull> {
    let mut result = Vec::new();
    let mut cache: HashMap<String, Option<LocalHulls>> = HashMap::new();
    let Some(cell) = world.cell(cell) else {
        return result;
    };

    for reference_handle in cell.references() {
        let Some(reference) = world.reference(*reference_handle) else {
            continue;
        };

        result.extend(hulls_for_reference(world, reference, assets, &mut cache));
    }

    result
}

/// Builds the world-space hulls of one static reference.
fn hulls_for_reference(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    cache: &mut HashMap<String, Option<LocalHulls>>,
) -> Vec<StaticHull> {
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
    let Some(hulls) = cache
        .entry(model.to_string())
        .or_insert_with(|| load_hulls(assets, model))
        .as_ref()
    else {
        return Vec::new();
    };
    let transform = reference_transform(reference.data());
    let mut result = Vec::new();

    for (local, vertices) in hulls {
        let world_matrix = multiply(&transform, local);

        result.push(StaticHull {
            vertices: vertices
                .iter()
                .map(|vertex| apply(&world_matrix, *vertex))
                .collect(),
        });
    }

    result
}

/// Loads the convex hulls of one model in NIF space.
fn load_hulls(assets: &AssetSource, model: &str) -> Option<LocalHulls> {
    let nif = Nif::from_bytes(assets.read_model(model)?).ok()?;

    Some(
        nif.collision_bodies()
            .ok()?
            .into_iter()
            .map(|body| {
                let vertices = match body.shape {
                    CollisionShape::ConvexHull { vertices } => vertices,
                }
                .into_iter()
                .map(|vertex| {
                    [
                        vertex[0] * HAVOK_SCALE,
                        vertex[1] * HAVOK_SCALE,
                        vertex[2] * HAVOK_SCALE,
                    ]
                })
                .collect();

                (body.transform, vertices)
            })
            .collect(),
    )
}

/// Applies a column-vector matrix to a point.
fn apply(matrix: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * point[0] + matrix[0][1] * point[1] + matrix[0][2] * point[2] + matrix[0][3],
        matrix[1][0] * point[0] + matrix[1][1] * point[1] + matrix[1][2] * point[2] + matrix[1][3],
        matrix[2][0] * point[0] + matrix[2][1] * point[1] + matrix[2][2] * point[2] + matrix[2][3],
    ]
}
