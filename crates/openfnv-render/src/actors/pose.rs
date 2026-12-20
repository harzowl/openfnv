//! Procedural actor poses and per-frame skinned mesh updates.

use std::collections::HashMap;

use bevy::prelude::*;
use openfnv_core::{Direction, Position, Seconds, TransformMatrix};
use openfnv_formats_nif::{Mesh as NifMesh, SceneNode};
use openfnv_game::LipWeights;
use openfnv_models::{ActorPartKind, BoneRotation, pose_part_nodes, rotate_posed_nodes};

use super::rig;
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

/// Updates every mesh of one actor to its current idle or talking pose.
pub(super) fn update_actor(
    actor: &ActorInstance,
    speech: &SpeechFace,
    time: f32,
    meshes: &mut Assets<Mesh>,
) {
    let talking = speech.speaker == Some(actor.reference);
    let mouth_open = if talking {
        speech.mouth_open.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let rotations = actor_rotations(talking, time, actor.phase);
    let weights = if talking {
        speech.weights
    } else {
        LipWeights::default()
    };
    let hierarchy_pose = animated_hierarchy(actor, talking, mouth_open, time);
    let bones = pose_skeleton_bones(&actor.hierarchy, &rotations, hierarchy_pose.as_ref());
    let head_bone = bones
        .get("Bip01 Head")
        .copied()
        .or_else(|| head_bone_world(actor, &rotations));

    for part in &actor.parts {
        let context = PartPose {
            actor,
            part,
            rotations: &rotations,
            hierarchy_pose: hierarchy_pose.as_ref(),
            bones: &bones,
            head_bone: head_bone.as_ref(),
            mouth_open,
            weights: &weights,
        };

        update_part(&context, meshes);
    }
}

/// Render pose inputs for one actor mesh part.
struct PartPose<'a> {
    /// Actor owning this mesh part.
    actor: &'a ActorInstance,

    /// Mesh part being updated.
    part: &'a ActorPart,

    /// Procedural fallback rotations.
    rotations: &'a [BoneRotation],

    /// Sampled skeleton matrices when a clip is active.
    hierarchy_pose: Option<&'a HashMap<String, TransformMatrix>>,

    /// Posed skeleton bone matrices for the current frame.
    bones: &'a HashMap<String, TransformMatrix>,

    /// Posed head bone matrix for attached face parts.
    head_bone: Option<&'a TransformMatrix>,

    /// Mouth-open scalar for fallback jaw drop and talking motion.
    mouth_open: f32,

    /// Sampled phoneme weights driving facial morphs.
    weights: &'a LipWeights,
}

/// Samples the actor's active clip and layers dialogue head motion over it.
fn animated_hierarchy(
    actor: &ActorInstance,
    talking: bool,
    mouth_open: f32,
    time: f32,
) -> Option<HashMap<String, TransformMatrix>> {
    let sequence = actor.animation_sequence.as_ref()?;
    let elapsed = Seconds::new((time - actor.animation_start).max(0.0));
    let sampled = if sequence.cycles() && actor.animation_looping {
        sequence.sample_loop(elapsed)
    } else {
        sequence.sample_clamped(elapsed)
    };
    let mut posed = rig::hierarchy_pose(&actor.hierarchy, &sampled);

    if talking {
        rotate_posed_nodes(
            &actor.hierarchy,
            &mut posed,
            &talking_rotations(time, actor.phase, mouth_open),
        );
    }

    Some(posed)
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
        rotation("Bip01 L UpperArm", (0.0, 1.0, 0.0), -IDLE_ARM_ANGLE),
        rotation("Bip01 R UpperArm", (0.0, 1.0, 0.0), IDLE_ARM_ANGLE),
        rotation("Bip01 Spine", (1.0, 0.0, 0.0), breath),
        rotation("Bip01 Neck1", (0.0, 0.0, 1.0), sway * 0.5),
        rotation("Bip01 Head", (1.0, 0.0, 0.0), nod),
        rotation("Bip01 Head", (0.0, 0.0, 1.0), sway),
    ];

    if talking {
        rotations.push(rotation(
            "Bip01 Spine1",
            (0.0, 1.0, 0.0),
            (time * 2.0 + phase).sin() * 0.02,
        ));
    }

    rotations
}

/// Returns subtle head and torso motion layered over an animated speaker.
fn talking_rotations(time: f32, phase: f32, mouth_open: f32) -> Vec<BoneRotation> {
    let sway = (time * 2.6 + phase * 0.5).sin() * 0.035;
    let nod = (time * 3.1 + phase).sin() * 0.055 + mouth_open * 0.025;
    let lean = (time * 1.9 + phase).sin() * 0.012;

    vec![
        rotation("Bip01 Spine1", (0.0, 1.0, 0.0), lean),
        rotation("Bip01 Neck1", (0.0, 0.0, 1.0), sway * 0.5),
        rotation("Bip01 Head", (1.0, 0.0, 0.0), nod),
        rotation("Bip01 Head", (0.0, 0.0, 1.0), sway),
    ]
}

/// Builds one bone rotation from a raw model-space axis triple.
fn rotation(bone: &str, axis: (f32, f32, f32), angle: f32) -> BoneRotation {
    BoneRotation {
        bone: bone.to_string(),
        axis: Direction::new(axis.0, axis.1, axis.2),
        angle,
    }
}

/// Poses the actor skeleton hierarchy or returns the sampled animation pose.
fn pose_skeleton_bones(
    hierarchy: &[SceneNode],
    rotations: &[BoneRotation],
    hierarchy_pose: Option<&HashMap<String, TransformMatrix>>,
) -> HashMap<String, TransformMatrix> {
    if let Some(pose) = hierarchy_pose {
        return pose.clone();
    }

    let mut posed: HashMap<String, TransformMatrix> = hierarchy
        .iter()
        .filter_map(|node| node.name.as_ref().map(|name| (name.clone(), node.world)))
        .collect();

    rotate_posed_nodes(hierarchy, &mut posed, rotations);

    posed
}

/// Computes the posed world matrix of the actor's head bone.
fn head_bone_world(actor: &ActorInstance, rotations: &[BoneRotation]) -> Option<TransformMatrix> {
    let head = actor
        .parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Head)?;
    let posed = pose_part_nodes(head.model.bind_nodes(), &actor.hierarchy, rotations);

    posed.get("Bip01 Head").copied()
}

/// Updates one actor part's vertices and normals.
fn update_part(context: &PartPose<'_>, meshes: &mut Assets<Mesh>) {
    let part = context.part;
    let Some(model) = part.model.scene() else {
        return;
    };
    let Some(source) = model.meshes.get(part.mesh_index) else {
        return;
    };
    let Some(mut mesh) = meshes.get_mut(&part.mesh_handle) else {
        return;
    };
    let morphed = part
        .morphs
        .as_ref()
        .and_then(|morphs| morphs.morphed_mesh(source, context.weights));
    let (source_positions, source_normals) = morphed.as_ref().map_or(
        (
            source.geometry.positions.as_slice(),
            source.geometry.normals.as_slice(),
        ),
        |morphed| (morphed.positions.as_slice(), morphed.normals.as_slice()),
    );
    let jaw_drop = part.lower_jaw && morphed.is_none();
    let equipment_bone = equipment_attachment_bone(
        part.kind,
        part.bone.as_deref(),
        context.bones,
        context.head_bone,
    );
    let attached =
        matches!(part.kind, ActorPartKind::Face | ActorPartKind::Hair) || equipment_bone.is_some();
    let attachment_bone = if matches!(part.kind, ActorPartKind::Face | ActorPartKind::Hair) {
        context.head_bone
    } else {
        equipment_bone
    };
    let (positions, normals) = if attached {
        attachment_vertices(
            context.actor,
            source,
            source_positions,
            source_normals,
            attachment_bone,
            jaw_drop && context.mouth_open > 0.0,
            context.mouth_open,
        )
    } else {
        skinned_part_vertices(
            context.actor,
            part,
            source,
            source_positions,
            source_normals,
            context.rotations,
            context.hierarchy_pose,
        )
    };
    write_mesh_attributes(&mut mesh, &positions, &normals);
}

/// Resolves the skeleton bone matrix used by a bone-attached equipment part.
fn equipment_attachment_bone<'a>(
    kind: ActorPartKind,
    bone: Option<&str>,
    bones: &'a HashMap<String, TransformMatrix>,
    head_bone: Option<&'a TransformMatrix>,
) -> Option<&'a TransformMatrix> {
    match kind {
        ActorPartKind::Equipment => bone.and_then(|bone| bones.get(bone)),
        ActorPartKind::Weapon => bone
            .and_then(|bone| bones.get(bone))
            .or_else(|| bones.get("Bip01 R Hand"))
            .or(head_bone),
        _ => None,
    }
}

/// Produces model-to-world vertices for one skinned or unskinned body part.
fn skinned_part_vertices(
    actor: &ActorInstance,
    part: &ActorPart,
    source: &NifMesh,
    source_positions: &[Position],
    source_normals: &[Direction],
    rotations: &[BoneRotation],
    hierarchy_pose: Option<&HashMap<String, TransformMatrix>>,
) -> (Vec<Position>, Vec<Direction>) {
    let posed = match hierarchy_pose {
        Some(pose) => rig::posed_bind_nodes(&part.model, Some(pose)),
        None => pose_part_nodes(part.model.bind_nodes(), &actor.hierarchy, rotations),
    };
    let skinned =
        rig::skinned_vertices_with_normals(source, source_positions, source_normals, &posed);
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

    (positions, normals)
}

/// Produces world vertices for a face or hair part attached to the head bone.
fn attachment_vertices(
    actor: &ActorInstance,
    source: &NifMesh,
    source_positions: &[Position],
    source_normals: &[Direction],
    head_bone: Option<&TransformMatrix>,
    lower_jaw: bool,
    mouth_open: f32,
) -> (Vec<Position>, Vec<Direction>) {
    let attach = head_bone.map_or(source.world, |bone| bone.multiply(&source.world));
    let jaw_drop = if lower_jaw {
        mouth_open * JAW_OPEN_UNITS
    } else {
        0.0
    };
    let positions = source_positions
        .iter()
        .map(|position| {
            let local = attach.transform_point(*position);
            let dropped = Position::new(local.x, local.y, local.z - jaw_drop);

            actor.transform.transform_point(dropped)
        })
        .collect();
    let normals = source_normals
        .iter()
        .map(|normal| {
            normalize(
                actor
                    .transform
                    .transform_direction(attach.transform_direction(*normal)),
            )
        })
        .collect();

    (positions, normals)
}

/// Replaces a Bevy mesh's position and normal attributes.
fn write_mesh_attributes(mesh: &mut Mesh, positions: &[Position], normals: &[Direction]) {
    let position_data: Vec<[f32; 3]> = positions
        .iter()
        .map(|position| to_bevy(*position))
        .collect();
    let normal_data: Vec<[f32; 3]> = normals
        .iter()
        .map(|normal| to_bevy_direction(*normal))
        .collect();

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, position_data);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normal_data);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translate_matrix(x: f32, y: f32, z: f32) -> TransformMatrix {
        let mut matrix = TransformMatrix::IDENTITY;

        matrix.first_row.w = x;
        matrix.second_row.w = y;
        matrix.third_row.w = z;

        matrix
    }

    #[test]
    fn weapon_bone_follows_hand_rotations() {
        let hand_world = translate_matrix(10.0, 0.0, 0.0);
        let weapon_world = translate_matrix(15.0, 0.0, 0.0);
        let hierarchy = vec![
            SceneNode {
                name: Some("Bip01 R Hand".to_string()),
                parent: None,
                local: hand_world,
                world: hand_world,
            },
            SceneNode {
                name: Some("Weapon".to_string()),
                parent: Some(0),
                local: translate_matrix(5.0, 0.0, 0.0),
                world: weapon_world,
            },
        ];
        let rotation = BoneRotation {
            bone: "Bip01 R Hand".to_string(),
            axis: Direction::new(0.0, 0.0, 1.0),
            angle: std::f32::consts::FRAC_PI_2,
        };
        let bones = pose_skeleton_bones(&hierarchy, &[rotation], None);
        let point = bones
            .get("Weapon")
            .expect("weapon bone")
            .transform_point(Position::ZERO);

        assert!((point.x - 10.0).abs() < 1e-4, "{point:?}");
        assert!((point.y - 5.0).abs() < 1e-4, "{point:?}");
    }

    #[test]
    fn equipment_attachment_uses_named_bone_then_hand_fallback() {
        let weapon = translate_matrix(15.0, 0.0, 0.0);
        let hand = translate_matrix(10.0, 0.0, 0.0);
        let head = translate_matrix(0.0, 0.0, 112.0);
        let bones = HashMap::from([
            ("Weapon".to_string(), weapon),
            ("Bip01 R Hand".to_string(), hand),
            ("Bip01 Head".to_string(), head),
        ]);

        assert_eq!(
            equipment_attachment_bone(ActorPartKind::Weapon, Some("Weapon"), &bones, Some(&head)),
            Some(&weapon)
        );
        assert_eq!(
            equipment_attachment_bone(ActorPartKind::Weapon, Some("Missing"), &bones, Some(&head)),
            Some(&hand)
        );
        assert_eq!(
            equipment_attachment_bone(ActorPartKind::Equipment, None, &bones, Some(&head)),
            None
        );
    }
}
