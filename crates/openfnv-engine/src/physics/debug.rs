//! Collider wireframes for the `F3` debug view.

use bevy::prelude::*;
use rapier3d::prelude::{Aabb, Pose, TypedShape};

use super::{CollisionLayer, GamePhysics};
use crate::render::DebugToggles;

/// Wireframe colour for static collider bounds.
const COLLIDER_GIZMO_COLOR: Color = Color::srgb(0.2, 1.0, 0.4);

/// Returns whether collider gizmos are enabled.
pub(super) fn collider_gizmos_enabled(toggles: Res<DebugToggles>) -> bool {
    toggles.collider_gizmos
}

/// Draws one oriented box per static-world collider.
///
/// The local AABB is transformed by the collider's world pose so the box
/// follows the object's rotation on every axis. The player layer is skipped.
pub(super) fn draw_collider_aabbs(physics: Res<GamePhysics>, mut gizmos: Gizmos) {
    for (_, collider) in physics.world.colliders.iter() {
        if collider.collision_groups().memberships != CollisionLayer::World.membership() {
            continue;
        }

        // The landscape is one cell-sized heightfield; its AABB is not an
        // object and would cover the whole debug view.
        if matches!(
            collider.shape().as_typed_shape(),
            TypedShape::HeightField(_)
        ) {
            continue;
        }

        let local = collider.shape().compute_aabb(&Pose::IDENTITY);
        let transform = oriented_box(local, collider.position());

        gizmos.cube(transform, COLLIDER_GIZMO_COLOR);
    }
}

fn oriented_box(local: Aabb, pose: &Pose) -> Transform {
    let half = (local.maxs - local.mins) * 0.5;
    let local_center = (local.mins + local.maxs) * 0.5;
    let center = pose.transform_point(local_center);
    let rotation = pose.rotation;

    Transform {
        translation: Vec3::new(center.x, center.y, center.z),
        rotation: Quat::from_xyzw(rotation.x, rotation.y, rotation.z, rotation.w),
        scale: Vec3::new(half.x * 2.0, half.y * 2.0, half.z * 2.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapier3d::prelude::{Rotation, Vector};

    #[test]
    fn oriented_box_follows_the_collider_rotation() {
        let local = Aabb {
            mins: Vector::new(0.0, 0.0, 0.0),
            maxs: Vector::new(2.0, 2.0, 2.0),
        };
        let quarter = std::f32::consts::FRAC_PI_4;
        let pose = Pose::from_parts(
            Vector::new(10.0, 20.0, 30.0),
            Rotation::from_xyzw(0.0, 0.0, quarter.sin(), quarter.cos()),
        );

        let transform = oriented_box(local, &pose);

        // The local centre (1, 1, 1) rotates 90 degrees about Z to (-1, 1, 1).
        assert!((transform.translation.x - 9.0).abs() < 1.0e-4);
        assert!((transform.translation.y - 21.0).abs() < 1.0e-4);
        assert!((transform.translation.z - 31.0).abs() < 1.0e-4);
        assert!((transform.scale - Vec3::splat(2.0)).length() < 1.0e-4);
        assert!((transform.rotation.z - quarter.sin()).abs() < 1.0e-4);
    }
}
