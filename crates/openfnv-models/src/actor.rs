//! Skeleton posing and CPU vertex skinning for placed actors.

use std::collections::HashMap;

use openfnv_core::{
    Direction, Position, RotationMatrix, RotationRow, TransformMatrix, TransformRow,
};
use openfnv_formats_nif::{Mesh, SceneNode};

#[cfg(test)]
mod tests;

/// One bone rotation applied in model space around the bone's current pivot.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneRotation {
    /// Bone node name in the skeleton hierarchy.
    pub bone: String,

    /// Unit rotation axis in model space.
    pub axis: Direction,

    /// Rotation angle in radians.
    pub angle: f32,
}

/// Skinned vertex positions and normals for one actor mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkinnedVertices {
    /// Model-space positions after skinning.
    pub positions: Vec<Position>,

    /// Model-space unit normals after skinning.
    pub normals: Vec<Direction>,
}

/// Poses a part model's bind nodes with model-space bone rotations.
///
/// Each rotation pivots around the current translation of that bone in the
/// part and transforms the bone and every descendant listed by the canonical
/// hierarchy. Nodes absent from the part are left unchanged.
#[must_use]
pub fn pose_part_nodes(
    bind_nodes: &HashMap<String, TransformMatrix>,
    hierarchy: &[SceneNode],
    rotations: &[BoneRotation],
) -> HashMap<String, TransformMatrix> {
    let mut posed = bind_nodes.clone();

    rotate_posed_nodes(hierarchy, &mut posed, rotations);

    posed
}

/// Applies model-space bone rotations to an already posed node map.
///
/// Pivots are taken from the posed matrix of the rotated bone, falling back
/// to its canonical bind-pose hierarchy position. Only nodes present in
/// `posed` are transformed.
pub fn rotate_posed_nodes(
    hierarchy: &[SceneNode],
    posed: &mut HashMap<String, TransformMatrix>,
    rotations: &[BoneRotation],
) {
    let hierarchy_indices = hierarchy_indices(hierarchy);

    for rotation in rotations {
        let Some(&bone_index) = hierarchy_indices.get(rotation.bone.as_str()) else {
            continue;
        };
        let pivot = posed
            .get(&rotation.bone)
            .map(|matrix| matrix.transform_point(Position::ZERO))
            .or_else(|| {
                hierarchy
                    .get(bone_index)
                    .map(|node| node.world.transform_point(Position::ZERO))
            });

        let Some(pivot) = pivot else {
            continue;
        };

        let delta = rotation_about(rotation.axis, rotation.angle, pivot);
        let descendants: Vec<String> = posed
            .keys()
            .filter(|name| {
                hierarchy_indices
                    .get(name.as_str())
                    .is_some_and(|&node| is_descendant(hierarchy, node, bone_index))
            })
            .cloned()
            .collect();

        for name in descendants {
            if let Some(world) = posed.get_mut(&name) {
                *world = delta.multiply(world);
            }
        }
    }
}

/// Poses a scene hierarchy from map of animated node-local transforms.
///
/// Names present in `locals` replace the node's bind-pose local transform.
/// The returned map contains model-space matrices keyed by node name.
#[must_use]
pub fn pose_hierarchy_locals(
    hierarchy: &[SceneNode],
    locals: &HashMap<String, TransformMatrix>,
) -> HashMap<String, TransformMatrix> {
    let mut worlds: Vec<TransformMatrix> = Vec::with_capacity(hierarchy.len());
    let mut posed = HashMap::new();

    for node in hierarchy {
        let local = node
            .name
            .as_ref()
            .and_then(|name| locals.get(name))
            .copied()
            .unwrap_or(node.local);
        let world = node
            .parent
            .and_then(|parent| worlds.get(parent).copied())
            .map_or(local, |parent| parent.multiply(&local));

        worlds.push(world);

        if let Some(name) = &node.name {
            posed.entry(name.clone()).or_insert(world);
        }
    }

    posed
}

/// Skins one mesh's vertices with posed model-space bone matrices.
#[must_use]
pub fn skin_mesh_vertices(
    mesh: &Mesh,
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> SkinnedVertices {
    skin_mesh_positions(mesh, &mesh.geometry.positions, posed_nodes)
}

/// Skins supplied model-space vertex positions with posed bone matrices.
///
/// The positions slice must match the mesh vertex count; callers use this to
/// apply facial morph deltas before skinning.
#[must_use]
pub fn skin_mesh_positions(
    mesh: &Mesh,
    source_positions: &[Position],
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> SkinnedVertices {
    skin_mesh_positions_and_normals(mesh, source_positions, &mesh.geometry.normals, posed_nodes)
}

/// Skins supplied model-space positions and normals with posed bone matrices.
///
/// Facial morphs recompute normals from the morphed topology before this call.
#[must_use]
pub fn skin_mesh_positions_and_normals(
    mesh: &Mesh,
    source_positions: &[Position],
    source_normals: &[Direction],
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> SkinnedVertices {
    let Some(skin) = mesh.skin.as_ref() else {
        return plain_world_vertices(mesh, source_positions, source_normals);
    };
    let mut positions = Vec::with_capacity(source_positions.len());
    let mut normals = Vec::with_capacity(source_positions.len());

    for (index, position) in source_positions.iter().enumerate() {
        let source_normal = source_normal(mesh, source_normals, index);
        let (skinned_position, skinned_normal) =
            skin_vertex(mesh, skin, index, *position, source_normal, posed_nodes);

        positions.push(skinned_position);
        normals.push(skinned_normal);
    }

    SkinnedVertices { positions, normals }
}

/// Returns the supplied source normal or the authored mesh normal fallback.
fn source_normal(mesh: &Mesh, source_normals: &[Direction], index: usize) -> Direction {
    source_normals
        .get(index)
        .copied()
        .or_else(|| mesh.geometry.normals.get(index).copied())
        .unwrap_or(Direction::new(0.0, 1.0, 0.0))
}

/// One bone's weighted contribution to a skinned vertex.
struct SkinContribution {
    /// Transformed position.
    position: Position,

    /// Transformed unit normal.
    normal: Direction,

    /// Positive influence weight.
    weight: f32,
}

/// Skins one vertex and its normal with the influencing bones.
fn skin_vertex(
    mesh: &Mesh,
    skin: &openfnv_formats_nif::MeshSkin,
    index: usize,
    position: Position,
    source_normal: Direction,
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> (Position, Direction) {
    let weights = skin.weights.get(index).map(Vec::as_slice).unwrap_or(&[]);
    let mut position_sum = Position::ZERO;
    let mut normal_sum = Direction::new(0.0, 0.0, 0.0);
    let mut total = 0.0f32;

    for weight in weights {
        let Some(entry) = skin_contribution(skin, position, source_normal, posed_nodes, weight)
        else {
            continue;
        };

        position_sum.x += entry.position.x * entry.weight;
        position_sum.y += entry.position.y * entry.weight;
        position_sum.z += entry.position.z * entry.weight;
        normal_sum.x += entry.normal.x * entry.weight;
        normal_sum.y += entry.normal.y * entry.weight;
        normal_sum.z += entry.normal.z * entry.weight;
        total += entry.weight;
    }

    if total > 0.0 {
        let inverse = 1.0 / total;

        return (
            Position::new(
                position_sum.x * inverse,
                position_sum.y * inverse,
                position_sum.z * inverse,
            ),
            Direction::new(
                normal_sum.x * inverse,
                normal_sum.y * inverse,
                normal_sum.z * inverse,
            )
            .normalized(),
        );
    }

    (
        mesh.world.transform_point(position),
        mesh.world.transform_direction(source_normal).normalized(),
    )
}

/// Computes one bone weight's contribution to a vertex.
fn skin_contribution(
    skin: &openfnv_formats_nif::MeshSkin,
    position: Position,
    source_normal: Direction,
    posed_nodes: &HashMap<String, TransformMatrix>,
    weight: &openfnv_formats_nif::SkinWeight,
) -> Option<SkinContribution> {
    let bone = skin.bones.get(usize::from(weight.bone))?;
    let name = bone.name.as_deref()?;
    let bone_world = posed_nodes.get(name)?;
    let matrix = bone_world.multiply(&bone.inverse_bind);
    let normal = matrix.transform_direction(source_normal).normalized();

    Some(SkinContribution {
        position: matrix.transform_point(position),
        normal,
        weight: weight.weight,
    })
}

/// Builds model-space vertices for an unskinned mesh using its scene transform.
fn plain_world_vertices(
    mesh: &Mesh,
    source_positions: &[Position],
    source_normals: &[Direction],
) -> SkinnedVertices {
    SkinnedVertices {
        positions: source_positions
            .iter()
            .map(|position| mesh.world.transform_point(*position))
            .collect(),
        normals: (0..source_positions.len())
            .map(|index| {
                mesh.world
                    .transform_direction(source_normal(mesh, source_normals, index))
                    .normalized()
            })
            .collect(),
    }
}

/// Builds one model-space rotation about a pivot point.
fn rotation_about(axis: Direction, angle: f32, pivot: Position) -> TransformMatrix {
    let rotation = axis_angle_matrix(axis, angle);
    let rotated_pivot = rotation.apply_position(pivot);
    let row = |values: RotationRow, translation: f32| {
        TransformRow::new(values.x, values.y, values.z, translation)
    };

    TransformMatrix::new(
        row(rotation.first_row, pivot.x - rotated_pivot.x),
        row(rotation.second_row, pivot.y - rotated_pivot.y),
        row(rotation.third_row, pivot.z - rotated_pivot.z),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    )
}

/// Builds a 3x3 rotation matrix for a unit axis and angle.
fn axis_angle_matrix(axis: Direction, angle: f32) -> RotationMatrix {
    let length = (axis.x * axis.x + axis.y * axis.y + axis.z * axis.z).sqrt();

    if length <= f32::EPSILON {
        return RotationMatrix::IDENTITY;
    }

    let (x, y, z) = (axis.x / length, axis.y / length, axis.z / length);
    let (sine, cosine) = angle.sin_cos();
    let one_minus = 1.0 - cosine;

    RotationMatrix::new(
        RotationRow::new(
            cosine + x * x * one_minus,
            x * y * one_minus - z * sine,
            x * z * one_minus + y * sine,
        ),
        RotationRow::new(
            y * x * one_minus + z * sine,
            cosine + y * y * one_minus,
            y * z * one_minus - x * sine,
        ),
        RotationRow::new(
            z * x * one_minus - y * sine,
            z * y * one_minus + x * sine,
            cosine + z * z * one_minus,
        ),
    )
}

/// Maps unique node names to their hierarchy indices.
fn hierarchy_indices(hierarchy: &[SceneNode]) -> HashMap<&str, usize> {
    let mut indices = HashMap::new();

    for (index, node) in hierarchy.iter().enumerate() {
        if let Some(name) = node.name.as_deref() {
            indices.entry(name).or_insert(index);
        }
    }

    indices
}

/// Returns whether `node` is `ancestor` or one of its descendants.
fn is_descendant(hierarchy: &[SceneNode], node: usize, ancestor: usize) -> bool {
    let mut current = Some(node);

    while let Some(index) = current {
        if index == ancestor {
            return true;
        }

        current = hierarchy.get(index).and_then(|item| item.parent);
    }

    false
}
