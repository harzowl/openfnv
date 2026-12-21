//! Skeleton posing and CPU vertex skinning for placed actors.

use std::collections::HashMap;

use openfnv_core::{
    AxisAngle, Direction, Position, RotationMatrix, RotationRow, TransformMatrix, TransformRow,
};
use openfnv_formats_nif::{Mesh, SceneNode};

/// Named bone in a skeleton hierarchy.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BoneName {
    /// Bone node name in the skeleton hierarchy.
    name: String,
}

impl BoneName {
    /// Wraps a bone node name.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Returns the bone node name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

/// One bone rotation applied in model space around the bone's current pivot.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneRotation {
    /// Bone node name in the skeleton hierarchy.
    pub bone: BoneName,

    /// Axis-angle rotation in model space.
    pub rotation: AxisAngle,
}

/// Skinned vertex positions and normals for one actor mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkinnedVertices {
    /// Model-space positions after skinning.
    pub positions: Vec<Position>,

    /// Model-space unit normals after skinning.
    pub normals: Vec<Direction>,
}

#[bon::bon]
impl SkinnedVertices {
    /// Skins one mesh's vertices with posed model-space bone matrices.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn from_mesh(mesh: &Mesh, posed_nodes: &HashMap<String, TransformMatrix>) -> Self {
        let Some(skin) = mesh.skin.as_ref() else {
            return plain_world_vertices(mesh);
        };

        let mut positions = Vec::with_capacity(mesh.geometry.positions.len());
        let mut normals = Vec::with_capacity(mesh.geometry.positions.len());

        for (index, position) in mesh.geometry.positions.iter().enumerate() {
            let skinned = skin_vertex(mesh, skin, index, *position, posed_nodes);

            positions.push(skinned.position);
            normals.push(skinned.normal);
        }

        SkinnedVertices { positions, normals }
    }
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
    let hierarchy_indices = hierarchy_indices(hierarchy);

    for rotation in rotations {
        let Some(&bone_index) = hierarchy_indices.get(rotation.bone.as_str()) else {
            continue;
        };
        let Some(pivot) = rotation_pivot(
            rotation.bone.as_str(),
            bone_index,
            &posed,
            bind_nodes,
            hierarchy,
        ) else {
            continue;
        };

        let delta = rotation_about(
            rotation.rotation.axis,
            rotation.rotation.angle.value(),
            pivot,
        );

        for (name, world) in &mut posed {
            let Some(&node_index) = hierarchy_indices.get(name.as_str()) else {
                continue;
            };

            if is_descendant(hierarchy, node_index, bone_index) {
                *world = delta.multiply(world);
            }
        }
    }

    posed
}

/// Returns the current model-space pivot for one rotated bone.
fn rotation_pivot(
    bone: &str,
    bone_index: usize,
    posed: &HashMap<String, TransformMatrix>,
    bind_nodes: &HashMap<String, TransformMatrix>,
    hierarchy: &[SceneNode],
) -> Option<Position> {
    posed
        .get(bone)
        .or_else(|| bind_nodes.get(bone))
        .map(|matrix| matrix.transform_point(Position::ZERO))
        .or_else(|| {
            hierarchy
                .get(bone_index)
                .map(|node| node.world.transform_point(Position::ZERO))
        })
}

/// Skinned position and normal computed for one vertex.
struct SkinnedVertex {
    /// Model-space position after skinning.
    position: Position,

    /// Model-space unit normal after skinning.
    normal: Direction,
}

/// Influence weight applied to one skinned vertex contribution.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SkinInfluence {
    /// Positive influence weight.
    weight: f32,
}

impl SkinInfluence {
    /// Wraps one vertex influence weight.
    const fn new(weight: f32) -> Self {
        Self { weight }
    }

    /// Returns the numeric weight applied to the vertex contribution.
    const fn value(self) -> f32 {
        self.weight
    }
}

/// One bone's weighted contribution to a skinned vertex.
struct SkinContribution {
    /// Transformed vertex position and normal.
    vertex: SkinnedVertex,

    /// Influence weight applied to the vertex.
    influence: SkinInfluence,
}

/// Skins one vertex and its normal with the influencing bones.
fn skin_vertex(
    mesh: &Mesh,
    skin: &openfnv_formats_nif::MeshSkin,
    index: usize,
    position: Position,
    posed_nodes: &HashMap<String, TransformMatrix>,
) -> SkinnedVertex {
    let weights = skin.weights.get(index).map(Vec::as_slice).unwrap_or(&[]);
    let mut position_sum = Position::ZERO;
    let mut normal_sum = Direction::from_xy(0.0, 0.0);
    let mut total = 0.0f32;

    for weight in weights {
        let Some(entry) = skin_contribution(mesh, skin, index, position, posed_nodes, weight)
        else {
            continue;
        };

        let weight = entry.influence.value();

        position_sum.x += entry.vertex.position.x * weight;
        position_sum.y += entry.vertex.position.y * weight;
        position_sum.z += entry.vertex.position.z * weight;
        normal_sum.x += entry.vertex.normal.x * weight;
        normal_sum.y += entry.vertex.normal.y * weight;
        normal_sum.z += entry.vertex.normal.z * weight;
        total += weight;
    }

    if total > 0.0 {
        return blended_vertex(position_sum, normal_sum, total);
    }

    unskinned_vertex(mesh, index, position)
}

/// Normalizes accumulated weighted skinning sums into one posed vertex.
fn blended_vertex(position_sum: Position, normal_sum: Direction, total: f32) -> SkinnedVertex {
    let inverse = 1.0 / total;

    SkinnedVertex {
        position: Position::new(
            position_sum.x * inverse,
            position_sum.y * inverse,
            position_sum.z * inverse,
        ),
        normal: Direction::new(
            normal_sum.x * inverse,
            normal_sum.y * inverse,
            normal_sum.z * inverse,
        )
        .normalized(),
    }
}

/// Transforms one vertex with the mesh scene transform when no skin weights apply.
fn unskinned_vertex(mesh: &Mesh, index: usize, position: Position) -> SkinnedVertex {
    SkinnedVertex {
        position: mesh.world.transform_point(position),
        normal: mesh
            .geometry
            .normals
            .get(index)
            .map_or(Direction::y_axis(), |value| {
                mesh.world.transform_direction(*value).normalized()
            }),
    }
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
        .map_or(Direction::y_axis(), |value| {
            matrix.transform_direction(*value).normalized()
        });

    Some(SkinContribution {
        vertex: SkinnedVertex {
            position: matrix.transform_point(position),
            normal,
        },
        influence: SkinInfluence::new(weight.weight),
    })
}

/// Builds model-space vertices for an unskinned mesh using its scene transform.
fn plain_world_vertices(mesh: &Mesh) -> SkinnedVertices {
    SkinnedVertices {
        positions: mesh
            .geometry
            .positions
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

    TransformMatrix::from_rows(
        row(rotation.first_row, pivot.x - rotated_pivot.x),
        row(rotation.second_row, pivot.y - rotated_pivot.y),
        row(rotation.third_row, pivot.z - rotated_pivot.z),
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
    use openfnv_core::{Radians, TransformRow};
    use openfnv_formats_nif::{GeometryData, Material, MeshSkin, SceneNode, SkinBone, SkinWeight};

    fn translation(x: f32, y: f32, z: f32) -> TransformMatrix {
        TransformMatrix::from_rows(
            TransformRow::x_row(1.0, x),
            TransformRow::y_row(1.0, y),
            TransformRow::z_row(1.0, z),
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
            bone: BoneName::new("UpperArm"),
            rotation: AxisAngle::new(
                Direction::z_axis(),
                Radians::new(std::f32::consts::FRAC_PI_2),
            ),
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
                positions: vec![Position::from_xz(1.0, 0.0)],
                normals: vec![Direction::from_xy(1.0, 0.0)],
                ..GeometryData::default()
            },
            material: Material::default(),
            segments: Vec::new(),
            skin: Some(skin),
        };
        let posed = HashMap::from([("UpperArm".to_string(), translation(0.0, 0.0, 5.0))]);
        let skinned = SkinnedVertices::builder()
            .mesh(&mesh)
            .posed_nodes(&posed)
            .build();

        assert_eq!(skinned.positions[0], Position::from_xz(1.0, 5.0));
        assert_eq!(skinned.normals[0], Direction::from_xy(1.0, 0.0));

        let unskinned = Mesh {
            skin: None,
            world: translation(0.0, 2.0, 0.0),
            ..mesh
        };
        let plain = SkinnedVertices::builder()
            .mesh(&unskinned)
            .posed_nodes(&posed)
            .build();

        assert_eq!(plain.positions[0], Position::from_xy(1.0, 2.0));
    }
}
