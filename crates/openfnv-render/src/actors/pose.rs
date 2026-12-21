//! Procedural actor poses and per-frame skinned mesh updates.

use bevy::prelude::*;
use openfnv_core::{AxisAngle, Direction, Position, Radians, TransformMatrix};
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_models::{ActorPartKind, BoneName, BoneRotation, SkinnedVertices, pose_part_nodes};

use super::{ActorInstance, ActorPart, SpeechFace};
use crate::math::normalize;
use crate::scene::assets::{to_bevy, to_bevy_direction};

/// Provisional arm-lowering angle for the idle stance.
///
/// TODO(#527): replace procedural idle and talk poses with shipped idle clips
/// once the animation runtime lands.
const IDLE_ARM_ANGLE: f32 = 1.18;

/// Provisional downward translation of lower jaw parts per mouth-open unit.
// TODO(#529): replace this stand-in jaw drop with `.tri` phoneme morphs.
const JAW_OPEN_UNITS: f32 = 1.4;

impl ActorInstance {
    /// Updates every mesh of this actor to its current idle or talking pose.
    pub(super) fn update_pose(&self, speech: &SpeechFace, time: f32, meshes: &mut Assets<Mesh>) {
        let talking = speech.speaker == Some(self.reference);
        let mouth_open = if talking {
            speech.mouth_open.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let rotations = actor_rotations(talking, time, self.phase.value());
        let head_bone = head_bone_world(self, &rotations);

        for part in &self.parts {
            update_part(
                self,
                part,
                &rotations,
                head_bone.as_ref(),
                mouth_open,
                meshes,
            );
        }
    }
}

/// Returns procedural idle and talking rotations for one actor.
fn actor_rotations(talking: bool, time: f32, phase: f32) -> Vec<BoneRotation> {
    let breath = (time * 1.15 + phase).sin() * 0.012;
    let sway = (time * 0.55 + phase * 0.5).sin() * if talking { 0.035 } else { 0.018 };
    let nod = if talking {
        (time * 3.1 + phase).sin() * 0.055 + 0.02
    } else {
        (time * 0.9 + phase).sin() * 0.018
    };
    let mut rotations = vec![
        rotation("Bip01 L UpperArm", Direction::up(), -IDLE_ARM_ANGLE),
        rotation("Bip01 R UpperArm", Direction::up(), IDLE_ARM_ANGLE),
        rotation("Bip01 Spine", Direction::new(1.0, 0.0, 0.0), breath),
        rotation("Bip01 Neck1", Direction::z_axis(), sway * 0.5),
        rotation("Bip01 Head", Direction::new(1.0, 0.0, 0.0), nod),
        rotation("Bip01 Head", Direction::z_axis(), sway),
    ];

    if talking {
        rotations.push(rotation(
            "Bip01 Spine1",
            Direction::up(),
            (time * 2.0 + phase).sin() * 0.02,
        ));
    }

    rotations
}

/// Builds one bone rotation from a model-space rotation axis.
fn rotation(bone: &str, axis: Direction, angle: f32) -> BoneRotation {
    BoneRotation {
        bone: BoneName::new(bone),
        rotation: AxisAngle::new(axis, Radians::new(angle)),
    }
}

/// Computes the posed world matrix of the actor's head bone.
fn head_bone_world(actor: &ActorInstance, rotations: &[BoneRotation]) -> Option<TransformMatrix> {
    let head = actor
        .parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Head)?;
    let posed = pose_part_nodes(head.source.model.bind_nodes(), &actor.hierarchy, rotations);

    posed.get("Bip01 Head").copied()
}

/// Updates one actor part's vertices and normals.
fn update_part(
    actor: &ActorInstance,
    part: &ActorPart,
    rotations: &[BoneRotation],
    head_bone: Option<&TransformMatrix>,
    mouth_open: f32,
    meshes: &mut Assets<Mesh>,
) {
    let Some(model) = part.source.model.scene() else {
        return;
    };
    let Some(source) = model.meshes.get(part.source.mesh_index) else {
        return;
    };
    let Some(mut mesh) = meshes.get_mut(&part.mesh_handle) else {
        return;
    };
    let posed = if part.kind == ActorPartKind::Face || part.kind == ActorPartKind::Hair {
        attachment_vertices(
            actor,
            source,
            head_bone,
            part.source.lower_jaw && mouth_open > 0.0,
            mouth_open,
        )
    } else {
        skinned_part_vertices(actor, part, source, rotations)
    };

    write_mesh_attributes(&mut mesh, &posed.positions, &posed.normals);
}

/// World-space position and normal buffers for one posed actor part.
struct PosedVertices {
    /// Transformed vertex positions in world space.
    positions: Vec<Position>,

    /// Transformed unit vertex normals matching `positions` by index.
    normals: Vec<Direction>,
}

/// Produces model-to-world vertices for one skinned or unskinned body part.
fn skinned_part_vertices(
    actor: &ActorInstance,
    part: &ActorPart,
    source: &NifMesh,
    rotations: &[BoneRotation],
) -> PosedVertices {
    let posed = pose_part_nodes(part.source.model.bind_nodes(), &actor.hierarchy, rotations);
    let skinned = SkinnedVertices::builder()
        .mesh(source)
        .posed_nodes(&posed)
        .build();
    let positions = skinned
        .positions
        .iter()
        .map(|position| actor.transform.transform_point(*position))
        .collect();
    let normals = skinned
        .normals
        .iter()
        .map(|normal| normalize(actor.transform.transform_direction(*normal)))
        .collect();

    PosedVertices { positions, normals }
}

/// Produces world vertices for a face or hair part attached to the head bone.
fn attachment_vertices(
    actor: &ActorInstance,
    source: &NifMesh,
    head_bone: Option<&TransformMatrix>,
    lower_jaw: bool,
    mouth_open: f32,
) -> PosedVertices {
    let attach = head_bone.map_or(source.world, |bone| bone.multiply(&source.world));
    let jaw_drop = if lower_jaw {
        mouth_open * JAW_OPEN_UNITS
    } else {
        0.0
    };
    let positions = source
        .geometry
        .positions
        .iter()
        .map(|position| {
            let local = attach.transform_point(*position);
            let dropped = Position::new(local.x, local.y, local.z - jaw_drop);

            actor.transform.transform_point(dropped)
        })
        .collect();
    let normals = source
        .geometry
        .normals
        .iter()
        .map(|normal| {
            normalize(
                actor
                    .transform
                    .transform_direction(attach.transform_direction(*normal)),
            )
        })
        .collect();

    PosedVertices { positions, normals }
}

/// Replaces a Bevy mesh's position and normal attributes.
fn write_mesh_attributes(mesh: &mut Mesh, positions: &[Position], normals: &[Direction]) {
    let position_data: Vec<[f32; 3]> = positions
        .iter()
        .map(|position| {
            let value = to_bevy(*position);

            [value.x, value.y, value.z]
        })
        .collect();
    let normal_data: Vec<[f32; 3]> = normals
        .iter()
        .map(|normal| {
            let value = to_bevy_direction(*normal);

            [value.x, value.y, value.z]
        })
        .collect();

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, position_data);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normal_data);
}
