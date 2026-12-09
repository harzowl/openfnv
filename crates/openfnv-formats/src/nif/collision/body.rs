//! Rigid-body parsing and static-world admission.

use super::filter::{CollisionFilter, is_world_layer};
use super::prelude::*;
use super::shape;
use super::shape::open_or_skip;
use super::transform::{read_rotation, read_vector4};
use super::types::{CollisionBody, CollisionMotion, CollisionWarning, SkipReason};

/// Bytes in `bhkWorldObjectCInfo`.
const WORLD_OBJECT_INFO_BYTES: usize = 16;
/// Bytes in `bhkEntityCInfo`.
const ENTITY_INFO_BYTES: usize = 4;
/// First unused word in the Havok 5.5/6.6 rigid-body creation info.
const CREATION_UNUSED_01_BYTES: usize = 4;
/// Second unused word in the creation info.
const CREATION_UNUSED_02_BYTES: usize = 4;
/// Collision response, padding, and contact callback delay.
const CREATION_RESPONSE_BYTES: usize = 4;
/// Word before the body translation.
const CREATION_PRE_TRANSLATION_BYTES: usize = 4;
/// Size of a vector4.
const VECTOR4_BYTES: usize = 16;
/// Linear and angular velocity are stored as two vector4 values.
const VELOCITY_VECTORS: usize = 2;
/// Size of a Havok 4x3 inertia tensor.
const INERTIA_TENSOR_BYTES: usize = 48;
/// Size of the center-of-mass vector4.
const CENTER_BYTES: usize = 16;
/// Trailing unused bytes in the creation info.
const CREATION_TRAILING_BYTES: usize = 12;
/// Size of one constraint reference.
const CONSTRAINT_REFERENCE_BYTES: usize = 4;
/// Body mass treated as zero.
const ZERO_MASS_TOLERANCE: f32 = f32::EPSILON;

/// Parses one rigid body under a collision object.
pub(crate) fn parse(
    table: &BlockTable,
    scene: &NifScene,
    collision_object: BlockId,
    target: Option<BlockId>,
    body: BlockId,
    warnings: &mut Vec<CollisionWarning>,
) -> Result<Option<CollisionBody>> {
    let Some(is_offset_body) = body_variant(table, body, warnings) else {
        return Ok(None);
    };
    let Some(mut cursor) = open_or_skip(table, warnings, body) else {
        return Ok(None);
    };
    let info = read_info(&mut cursor)?;

    if !admit(body, &info, warnings) {
        return Ok(None);
    }

    let Some(shape_reference) = shape::shape_reference(table, warnings, body, info.shape) else {
        return Ok(None);
    };
    let Some(shape) = shape::parse(table, warnings, shape_reference)? else {
        return Ok(None);
    };

    let node_transform = target
        .map(|target| scene_transform(scene, target))
        .unwrap_or(Transform::IDENTITY);
    // Only bhkRigidBodyT enables its stored translation and rotation. A plain
    // bhkRigidBody carries the same fields, but using them would transform twice.
    let body_local = if is_offset_body {
        Transform {
            translation: info.translation,
            rotation: info.rotation,
            scale: 1.0,
        }
    } else {
        Transform::IDENTITY
    };

    Ok(Some(CollisionBody {
        collision_object,
        body,
        target,
        transform: Transform::compose(node_transform, body_local),
        shape: shape.shape,
        filter: info.world_filter,
        motion: info.motion,
        mass: info.mass,
        friction: info.friction,
        restitution: info.restitution,
    }))
}

/// Resolves whether a body applies its stored local offset.
fn body_variant(
    table: &BlockTable,
    body: BlockId,
    warnings: &mut Vec<CollisionWarning>,
) -> Option<bool> {
    let Some(type_name) = table.type_name(body) else {
        skip(warnings, body, SkipReason::MissingReference);
        return None;
    };

    match type_name {
        "bhkRigidBody" => Some(false),
        "bhkRigidBodyT" => Some(true),
        name if name.ends_with("Phantom") => {
            skip(warnings, body, SkipReason::Phantom);
            None
        }
        _ => {
            skip(warnings, body, SkipReason::Unsupported);
            None
        }
    }
}

/// Applies the static-world admission rules.
fn admit(body: BlockId, info: &RigidBodyInfo, warnings: &mut Vec<CollisionWarning>) -> bool {
    if info.world_filter.raw() != info.created_filter.raw() {
        warnings.push(CollisionWarning::FilterMismatch {
            body,
            world: info.world_filter,
            created: info.created_filter,
        });
    }

    if info.world_filter.no_collision() {
        skip(warnings, body, SkipReason::NoCollision);
        return false;
    }

    if !info.motion.is_static() && info.mass.abs() > ZERO_MASS_TOLERANCE {
        skip(warnings, body, SkipReason::Dynamic);
        return false;
    }

    if !is_world_layer(info.world_filter.layer()) {
        skip(warnings, body, SkipReason::NonWorldLayer);
        return false;
    }

    true
}

/// Fields read from the rigid-body creation info.
struct RigidBodyInfo {
    shape: Option<BlockId>,
    world_filter: CollisionFilter,
    created_filter: CollisionFilter,
    translation: Vector3,
    rotation: Matrix3,
    mass: f32,
    friction: f32,
    restitution: f32,
    motion: CollisionMotion,
}

/// Reads the world-object and creation-info fields of a rigid body.
///
/// Fallout 3 and New Vegas use the Havok 5.5/6.6 creation-info layout.
fn read_info(cursor: &mut Cursor<'_>) -> Result<RigidBodyInfo> {
    let shape = cursor.read_ref()?;
    let world_filter = CollisionFilter::from_raw(cursor.read_u32()?);
    cursor.skip(WORLD_OBJECT_INFO_BYTES)?;
    cursor.skip(ENTITY_INFO_BYTES)?;
    cursor.skip(CREATION_UNUSED_01_BYTES)?;

    let created_filter = CollisionFilter::from_raw(cursor.read_u32()?);
    cursor.skip(CREATION_UNUSED_02_BYTES)?;
    cursor.skip(CREATION_RESPONSE_BYTES)?;
    cursor.skip(CREATION_PRE_TRANSLATION_BYTES)?;
    let translation = read_vector4(cursor)?;
    let rotation = read_rotation(cursor)?;
    cursor.skip(VECTOR4_BYTES * VELOCITY_VECTORS)?;
    cursor.skip(INERTIA_TENSOR_BYTES)?;
    cursor.skip(CENTER_BYTES)?;

    let mass = cursor.read_f32()?;
    let _linear_damping = cursor.read_f32()?;
    let _angular_damping = cursor.read_f32()?;
    let friction = cursor.read_f32()?;
    let restitution = cursor.read_f32()?;
    let _max_linear_velocity = cursor.read_f32()?;
    let _max_angular_velocity = cursor.read_f32()?;
    let _penetration_depth = cursor.read_f32()?;
    let motion = CollisionMotion::from_raw(cursor.read_u8()?);
    let _deactivator = cursor.read_u8()?;
    let _solver_deactivation = cursor.read_u8()?;
    let _quality = cursor.read_u8()?;
    cursor.skip(CREATION_TRAILING_BYTES)?;

    let constraint_count = cursor.read_u32()? as usize;
    cursor.skip(constraint_count * CONSTRAINT_REFERENCE_BYTES)?;
    let _body_flags = cursor.read_u32()?;

    Ok(RigidBodyInfo {
        shape,
        world_filter,
        created_filter,
        translation,
        rotation,
        mass,
        friction,
        restitution,
        motion,
    })
}

/// Returns a target object's world transform.
fn scene_transform(scene: &NifScene, target: BlockId) -> Transform {
    scene
        .nodes
        .get(&target)
        .map(|node| node.world_transform)
        .or_else(|| scene.shapes.get(&target).map(|shape| shape.world_transform))
        .unwrap_or(Transform::IDENTITY)
}

/// Records a skipped body.
fn skip(warnings: &mut Vec<CollisionWarning>, body: BlockId, reason: SkipReason) {
    warnings.push(CollisionWarning::SkippedBody { body, reason });
}
