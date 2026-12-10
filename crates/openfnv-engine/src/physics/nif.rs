//! NIF static collision to fixed Rapier bodies and colliders.

use bevy::prelude::*;
use openfnv_formats::nif::{
    CollisionBody, CollisionFilter, CollisionShape, Triangle, Vector3 as NifVector3,
};
use rapier3d::prelude::{
    ColliderBuilder, ColliderHandle, Pose, RigidBodyBuilder, Rotation, SharedShape, Vector,
};

use super::{CollisionLayer, GamePhysics};
use crate::convert::{to_bevy, to_bevy_transform};

/// Factor that turns a length or endpoint sum into a half length or midpoint.
const HALF: f32 = 0.5;

/// Game units per Havok unit for collision translation and shape sizes.
///
/// Render NIF geometry is authored in game units, but the Havok collision
/// body offsets and shape dimensions are in Havok units.
const HAVOK_SCALE: f32 = 7.0;

/// One flattened collider shape and its transform relative to its body.
struct ShapePart<'a> {
    /// Geometry in NIF space.
    shape: &'a CollisionShape,

    /// Part transform in Bevy space, including compound nesting.
    transform: Transform,

    /// Havok filter kept for later actor and trigger masks.
    filter: CollisionFilter,
}

/// A collider shape with an optional local offset used to orient it.
struct BuiltCollider {
    /// The Rapier collider before its final pose is applied.
    builder: ColliderBuilder,

    /// Offset from the part origin, used by segment-based cylinders.
    offset: Transform,
}

impl BuiltCollider {
    /// Wraps a shape that needs no extra local offset.
    fn plain(builder: ColliderBuilder) -> Self {
        Self {
            builder,
            offset: Transform::IDENTITY,
        }
    }
}

/// Inserts one NIF collision body and returns its collider handles.
pub(super) fn insert_body(
    physics: &mut GamePhysics,
    body: &CollisionBody,
    placement: Transform,
) -> Vec<ColliderHandle> {
    // The render conversion and this path share the same axis seam and
    // transform helper. The body keeps the converted rotation; Havok
    // translation and shape sizes are converted to game units here, and the
    // scale is baked into the geometry because Rapier bodies have no scale.
    let mut body_transform = to_bevy_transform(body.transform);
    body_transform.translation *= HAVOK_SCALE;

    let mut world = placement.mul_transform(body_transform);
    world.scale = placement.scale * HAVOK_SCALE;

    let mut parts = Vec::new();
    collect_parts(&body.shape, Transform::IDENTITY, body.filter, &mut parts);

    let builders: Vec<ColliderBuilder> = parts
        .into_iter()
        .filter_map(|part| collider_builder(part, body, world))
        .collect();

    if builders.is_empty() {
        return Vec::new();
    }

    let pose = Pose::from_parts(
        rapier_point(world.translation),
        rapier_rotation(world.rotation),
    );
    let body_handle = physics
        .world
        .bodies
        .insert(RigidBodyBuilder::fixed().pose(pose));
    let mut handles = Vec::with_capacity(builders.len());

    for builder in builders {
        let collider = physics.world.colliders.insert_with_parent(
            builder.build(),
            body_handle,
            &mut physics.world.bodies,
        );
        handles.push(collider);
    }

    handles
}

/// Flattens a shape tree into collider parts.
fn collect_parts<'a>(
    shape: &'a CollisionShape,
    transform: Transform,
    filter: CollisionFilter,
    parts: &mut Vec<ShapePart<'a>>,
) {
    let CollisionShape::Compound { parts: children } = shape else {
        parts.push(ShapePart {
            shape,
            transform,
            filter,
        });

        return;
    };

    for part in children {
        let local = transform.mul_transform(to_bevy_transform(part.transform));
        collect_parts(&part.shape, local, part.filter, parts);
    }
}

/// Builds one collider relative to its owning fixed body.
fn collider_builder(
    part: ShapePart<'_>,
    body: &CollisionBody,
    world: Transform,
) -> Option<ColliderBuilder> {
    let shape_scale = world.scale * part.transform.scale;
    let built = build_shape(part.shape, shape_scale)?;
    let local = Transform {
        translation: world.scale * part.transform.translation,
        rotation: part.transform.rotation,
        scale: Vec3::ONE,
    };
    let pose = local.mul_transform(built.offset);

    Some(
        built
            .builder
            .position(Pose::from_parts(
                rapier_point(pose.translation),
                rapier_rotation(pose.rotation),
            ))
            .collision_groups(CollisionLayer::World.interaction_groups())
            .friction(body.friction)
            .restitution(body.restitution)
            .user_data(u128::from(part.filter.raw())),
    )
}

/// Dispatches one shape to its Rapier builder.
fn build_shape(shape: &CollisionShape, scale: Vec3) -> Option<BuiltCollider> {
    match shape {
        CollisionShape::Trimesh {
            vertices,
            triangles,
        } => trimesh(vertices, triangles, scale),
        CollisionShape::ConvexHull { vertices } => convex_hull(vertices, scale),
        CollisionShape::Cuboid { half_extents } => cuboid(*half_extents, scale),
        CollisionShape::Sphere { radius } => sphere(*radius, scale),
        CollisionShape::Capsule {
            first,
            second,
            radius,
        } => capsule(*first, *second, *radius, scale),
        CollisionShape::Cylinder {
            first,
            second,
            radius,
        } => cylinder(*first, *second, *radius, scale),
        CollisionShape::Compound { .. } => None,
    }
}

/// Builds a triangle-soup collider.
fn trimesh(vertices: &[NifVector3], triangles: &[Triangle], scale: Vec3) -> Option<BuiltCollider> {
    if vertices.is_empty() || triangles.is_empty() {
        return None;
    }

    let points: Vec<Vector> = vertices
        .iter()
        .map(|vertex| rapier_vector(*vertex, scale))
        .collect();
    let indices: Vec<[u32; 3]> = triangles
        .iter()
        .map(|triangle| [triangle.a, triangle.b, triangle.c])
        .collect();

    if indices
        .iter()
        .flatten()
        .any(|index| *index as usize >= points.len())
    {
        warn!("collision trimesh skipped: triangle index out of range");

        return None;
    }

    match ColliderBuilder::trimesh(points, indices) {
        Ok(builder) => Some(BuiltCollider::plain(builder)),
        Err(error) => {
            warn!(%error, "collision trimesh skipped");

            None
        }
    }
}

/// Builds a convex-hull collider.
fn convex_hull(vertices: &[NifVector3], scale: Vec3) -> Option<BuiltCollider> {
    let points: Vec<Vector> = vertices
        .iter()
        .map(|vertex| rapier_vector(*vertex, scale))
        .collect();

    match ColliderBuilder::convex_hull(&points) {
        Some(builder) => Some(BuiltCollider::plain(builder)),
        None => {
            warn!("collision convex hull skipped: vertices are degenerate");

            None
        }
    }
}

/// Builds a box collider from half extents.
fn cuboid(half_extents: NifVector3, scale: Vec3) -> Option<BuiltCollider> {
    let extents = rapier_vector(half_extents, scale).abs();

    if extents.min_element() <= 0.0 {
        return None;
    }

    Some(BuiltCollider::plain(ColliderBuilder::cuboid(
        extents.x, extents.y, extents.z,
    )))
}

/// Builds a sphere collider.
fn sphere(radius: f32, scale: Vec3) -> Option<BuiltCollider> {
    let radius = radius * scale.x;

    if radius <= 0.0 {
        return None;
    }

    Some(BuiltCollider::plain(ColliderBuilder::ball(radius)))
}

/// Builds a capsule from its two axis endpoints.
fn capsule(
    first: NifVector3,
    second: NifVector3,
    radius: f32,
    scale: Vec3,
) -> Option<BuiltCollider> {
    let radius = radius * scale.x;

    if radius <= 0.0 {
        return None;
    }

    let start = rapier_vector(first, scale);
    let end = rapier_vector(second, scale);

    Some(BuiltCollider::plain(
        ColliderBuilder::capsule_from_endpoints(start, end, radius),
    ))
}

/// Builds a Y-aligned cylinder and orients it along the two axis endpoints.
fn cylinder(
    first: NifVector3,
    second: NifVector3,
    radius: f32,
    scale: Vec3,
) -> Option<BuiltCollider> {
    let start = rapier_vector(first, scale);
    let end = rapier_vector(second, scale);
    let axis = end - start;
    let length = axis.length();
    let radius = radius * scale.x;

    if length <= f32::EPSILON || radius <= 0.0 {
        return None;
    }

    let direction = Vec3::new(axis.x, axis.y, axis.z) / length;
    let rotation = Quat::from_rotation_arc(Vec3::Y, direction);
    let centre = (start + end) * HALF;
    let shape = SharedShape::cylinder(length * HALF, radius);
    let offset = Transform {
        translation: Vec3::new(centre.x, centre.y, centre.z),
        rotation,
        scale: Vec3::ONE,
    };

    Some(BuiltCollider {
        builder: ColliderBuilder::new(shape),
        offset,
    })
}

/// Converts a NIF point through the shared axis seam and applies uniform scale.
fn rapier_vector(value: NifVector3, scale: Vec3) -> Vector {
    let value = to_bevy(value) * scale;

    Vector::new(value.x, value.y, value.z)
}

/// Converts a Bevy point into Rapier's vector type.
fn rapier_point(value: Vec3) -> Vector {
    Vector::new(value.x, value.y, value.z)
}

/// Converts a Bevy rotation into Rapier's rotation type.
fn rapier_rotation(value: Quat) -> Rotation {
    Rotation::from_xyzw(value.x, value.y, value.z, value.w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::PhysicsConfig;
    use openfnv_formats::nif::{BlockId, CollisionMotion, NifCollision, Transform as NifTransform};

    #[test]
    fn havok_units_are_scaled_to_game_units() {
        let body = CollisionBody {
            collision_object: BlockId::from_raw(0),
            body: BlockId::from_raw(1),
            target: None,
            transform: NifTransform {
                translation: NifVector3::new(0.0, 0.0, 1.0),
                ..NifTransform::IDENTITY
            },
            shape: CollisionShape::Cuboid {
                half_extents: NifVector3::new(1.0, 1.0, 1.0),
            },
            filter: CollisionFilter::from_raw(1),
            motion: CollisionMotion::Fixed,
            mass: 0.0,
            friction: 0.5,
            restitution: 0.1,
        };
        let collision = NifCollision {
            bodies: vec![body],
            warnings: Vec::new(),
        };
        let mut physics = GamePhysics::new(&PhysicsConfig::default());
        let handles = physics.add_nif_collision(&collision, Transform::IDENTITY);

        assert_eq!(handles.len(), 1);

        let collider = physics.world.colliders.get(handles[0]).expect("collider");
        let aabb = collider.compute_aabb();
        let extent = aabb.maxs - aabb.mins;
        let centre = (aabb.mins + aabb.maxs) * 0.5;

        assert!((extent.x - 14.0).abs() < 1.0e-3);
        assert!((extent.y - 14.0).abs() < 1.0e-3);
        assert!((extent.z - 14.0).abs() < 1.0e-3);
        assert!((centre.y - 7.0).abs() < 1.0e-3);
    }
}
