//! Collider AABB gizmos for the `F3` debug view.

use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;

use super::GamePhysics;
use crate::render::DebugToggles;

/// Wireframe colour for static collider bounds.
const COLLIDER_GIZMO_COLOR: Color = Color::srgb(0.2, 1.0, 0.4);

/// Returns whether collider gizmos are enabled.
pub(super) fn collider_gizmos_enabled(toggles: Res<DebugToggles>) -> bool {
    toggles.collider_gizmos
}

/// Draws one AABB per collider in world space.
pub(super) fn draw_collider_aabbs(physics: Res<GamePhysics>, mut gizmos: Gizmos) {
    for (_, collider) in physics.world.colliders.iter() {
        let bounds = collider.compute_aabb();
        let aabb = Aabb3d::from_min_max(
            Vec3A::new(bounds.mins.x, bounds.mins.y, bounds.mins.z),
            Vec3A::new(bounds.maxs.x, bounds.maxs.y, bounds.maxs.z),
        );

        gizmos.aabb_3d(aabb, Transform::IDENTITY, COLLIDER_GIZMO_COLOR);
    }
}
