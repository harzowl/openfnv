//! Skeleton posing and CPU vertex skinning for placed actors.

use std::collections::HashMap;

use openfnv_core::{
    Direction, Position, RotationMatrix, RotationRow, TransformMatrix, TransformRow,
};
use openfnv_formats_nif::{Mesh, SceneNode};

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
    let Some(skin) = mesh.skin.as_ref() else {
        return plain_world_vertices(mesh, source_positions);
    };
    let mut positions = Vec::with_capacity(source_positions.len());
    let mut normals = Vec::with_capacity(source_positions.len());

    for (index, position) in source_positions.iter().enumerate() {
        let (skinned_position, skinned_normal) =
            skin_vertex(mesh, skin, index, *position, posed_nodes);

        positions.push(skinned_position);
        normals.push(skinned_normal);
    }

    SkinnedVertices { positions, normals }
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
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> (Position, Direction) {
    let weights = skin.weights.get(index).map(Vec::as_slice).unwrap_or(&[]);
    let mut position_sum = Position::ZERO;
    let mut normal_sum = Direction::new(0.0, 0.0, 0.0);
    let mut total = 0.0f32;

    for weight in weights {
        let Some(entry) = skin_contribution(mesh, skin, index, position, posed_nodes, weight)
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
        mesh.geometry
            .normals
            .get(index)
            .map_or(Direction::new(0.0, 1.0, 0.0), |value| {
                mesh.world.transform_direction(*value).normalized()
            }),
    )
}

/// Computes one bone weight's contribution to a vertex.
fn skin_contribution(
    mesh: &Mesh,
    skin: &openfnv_formats_nif::MeshSkin,
    index: usize,
    position: Position,
    posed_nodes: &HashMap<String, TransformMatrix>,
    weight: &openfnv_formats_nif::SkinWeight,
) -> Option<SkinContribution> {
    let bone = skin.bones.get(usize::from(weight.bone))?;
    let name = bone.name.as_deref()?;
    let bone_world = posed_nodes.get(name)?;
    let matrix = bone_world.multiply(&bone.inverse_bind);
    let normal = mesh
        .geometry
        .normals
        .get(index)
        .map_or(Direction::new(0.0, 1.0, 0.0), |value| {
            matrix.transform_direction(*value).normalized()
        });

    Some(SkinContribution {
        position: matrix.transform_point(position),
        normal,
        weight: weight.weight,
    })
}

/// Builds model-space vertices for an unskinned mesh using its scene transform.
fn plain_world_vertices(mesh: &Mesh, source_positions: &[Position]) -> SkinnedVertices {
    SkinnedVertices {
        positions: source_positions
            .iter()
            .map(|position| mesh.world.transform_point(*position))
            .collect(),
        normals: mesh
            .geometry
            .normals
            .iter()
            .map(|normal| mesh.world.transform_direction(*normal).normalized())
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

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_core::TransformRow;
    use openfnv_formats_nif::{GeometryData, Material, MeshSkin, SceneNode, SkinBone, SkinWeight};

    fn translation(x: f32, y: f32, z: f32) -> TransformMatrix {
        TransformMatrix::new(
            TransformRow::new(1.0, 0.0, 0.0, x),
            TransformRow::new(0.0, 1.0, 0.0, y),
            TransformRow::new(0.0, 0.0, 1.0, z),
            TransformRow::new(0.0, 0.0, 0.0, 1.0),
        )
    }

    fn node(name: &str, parent: Option<usize>, world: TransformMatrix) -> SceneNode {
        SceneNode {
            name: Some(name.to_string()),
            parent,
            local: TransformMatrix::IDENTITY,
            world,
        }
    }

    #[test]
    fn bone_rotation_moves_descendants_around_the_bone_pivot() {
        let hierarchy = vec![
            node("Bip01", None, TransformMatrix::IDENTITY),
            node("UpperArm", Some(0), translation(1.0, 0.0, 0.0)),
            node("Hand", Some(1), translation(2.0, 0.0, 0.0)),
            node("Other", Some(0), translation(0.0, 3.0, 0.0)),
        ];
        let bind_nodes = hierarchy
            .iter()
            .filter_map(|item| item.name.clone().map(|name| (name, item.world)))
            .collect();
        let rotations = [BoneRotation {
            bone: "UpperArm".to_string(),
            axis: Direction::new(0.0, 0.0, 1.0),
            angle: std::f32::consts::FRAC_PI_2,
        }];
        let posed = pose_part_nodes(&bind_nodes, &hierarchy, &rotations);
        let hand = posed
            .get("Hand")
            .expect("hand")
            .transform_point(Position::ZERO);
        let other = posed
            .get("Other")
            .expect("other")
            .transform_point(Position::ZERO);

        assert!((hand.x - 1.0).abs() < 1e-5, "{hand:?}");
        assert!((hand.y - 1.0).abs() < 1e-5, "{hand:?}");
        assert!(hand.z.abs() < 1e-5, "{hand:?}");
        assert!((other.y - 3.0).abs() < 1e-5, "{other:?}");
    }

    #[test]
    fn skinning_applies_pose_and_falls_back_for_unskinned_meshes() {
        let skin = MeshSkin {
            bones: vec![SkinBone {
                name: Some("UpperArm".to_string()),
                inverse_bind: TransformMatrix::IDENTITY,
            }],
            weights: vec![vec![SkinWeight {
                bone: 0,
                weight: 1.0,
            }]],
        };
        let mesh = Mesh {
            name: Some("Arm".to_string()),
            world: TransformMatrix::IDENTITY,
            geometry: GeometryData {
                positions: vec![Position::new(1.0, 0.0, 0.0)],
                normals: vec![Direction::new(1.0, 0.0, 0.0)],
                ..GeometryData::default()
            },
            material: Material::default(),
            segments: Vec::new(),
            skin: Some(skin),
        };
        let posed = HashMap::from([("UpperArm".to_string(), translation(0.0, 0.0, 5.0))]);
        let skinned = skin_mesh_vertices(&mesh, &posed);

        assert_eq!(skinned.positions[0], Position::new(1.0, 0.0, 5.0));
        assert_eq!(skinned.normals[0], Direction::new(1.0, 0.0, 0.0));

        let unskinned = Mesh {
            skin: None,
            world: translation(0.0, 2.0, 0.0),
            ..mesh
        };
        let plain = skin_mesh_vertices(&unskinned, &posed);

        assert_eq!(plain.positions[0], Position::new(1.0, 2.0, 0.0));
    }
}
