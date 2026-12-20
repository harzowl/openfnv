//! Decoded opening trigger volumes and capsule containment checks.

use openfnv_core::{Extents, FormId, Offset, Position};
use openfnv_data::{PrimitiveKind, Rotation, Transform};

use super::super::Session;

/// World-space trigger primitive used for player containment checks.
#[derive(Debug, Clone, Copy)]
struct TriggerVolume {
    /// Reference centre position in world space.
    position: Position,

    /// Reference orientation in radians.
    rotation: Rotation,

    /// Half extents in the reference's local space.
    half_extents: Extents,

    /// Whether the primitive is a sphere of radius `half_extents.x`.
    sphere: bool,
}

impl TriggerVolume {
    /// Returns whether a player capsule segment from feet upward intersects this volume.
    fn contains_capsule(&self, feet: Position, height: f32) -> bool {
        let rotation = self.rotation.matrix().transpose();
        let start = rotation.apply_offset(self.position.offset_to(feet));
        let top = Position::new(feet.x, feet.y, feet.z + height);
        let end = rotation.apply_offset(self.position.offset_to(top));

        if self.sphere {
            return sphere_contains_segment(start, end, self.half_extents.x);
        }

        let mut range = (0.0f32, 1.0f32);

        for (from, to, extent) in [
            (start.x, end.x, self.half_extents.x),
            (start.y, end.y, self.half_extents.y),
            (start.z, end.z, self.half_extents.z),
        ] {
            if !clip_segment_axis(from, to, extent, &mut range) {
                return false;
            }
        }

        true
    }
}

/// Returns whether a segment in local space passes within a sphere radius.
fn sphere_contains_segment(start: Offset, end: Offset, radius: f32) -> bool {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let dz = end.z - start.z;
    let length_sq = dx * dx + dy * dy + dz * dz;
    let t = if length_sq > f32::EPSILON {
        (-(start.x * dx + start.y * dy + start.z * dz) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = Offset::new(start.x + dx * t, start.y + dy * t, start.z + dz * t);

    closest.x * closest.x + closest.y * closest.y + closest.z * closest.z <= radius * radius
}

/// Clips one segment parameter range against a symmetric box axis.
fn clip_segment_axis(start: f32, end: f32, extent: f32, range: &mut (f32, f32)) -> bool {
    let delta = end - start;

    if delta.abs() < 1e-6 {
        return start.abs() <= extent;
    }

    let first = (-extent - start) / delta;
    let second = (extent - start) / delta;
    let (low, high) = if first <= second {
        (first, second)
    } else {
        (second, first)
    };

    range.0 = range.0.max(low);
    range.1 = range.1.min(high);

    range.0 <= range.1
}

/// Scales each axis of an extent triple.
fn scale_extents(extents: Extents, scale: f32) -> Extents {
    Extents::new(extents.x * scale, extents.y * scale, extents.z * scale)
}

impl Session {
    /// Returns a reference's effective transform from script overrides or records.
    pub(super) fn effective_reference_transform(&self, reference: FormId) -> Option<Transform> {
        if let Some(transform) = self.script.reference_transform_override(reference) {
            return Some(transform);
        }

        self.with_world(|world| world.reference_transform(reference))
    }

    /// Checks whether the player capsule lies inside a decoded trigger volume.
    pub(super) fn trigger_contains(&self, trigger: FormId, player: Position) -> bool {
        let height = self.character.config().actor_height();

        self.trigger_contains_capsule(trigger, player, height)
    }

    /// Checks whether a capsule at a feet position intersects a decoded trigger volume.
    pub(super) fn trigger_contains_capsule(
        &self,
        trigger: FormId,
        feet: Position,
        height: f32,
    ) -> bool {
        let Some(transform) = self.effective_reference_transform(trigger) else {
            return false;
        };
        let scale = self
            .with_world(|world| world.reference_base_scale(trigger))
            .unwrap_or(1.0);
        let primitive = self.with_world(|world| world.reference_primitive(trigger));

        if let Some(primitive) = primitive {
            let extents = scale_extents(primitive.half_extents, scale);

            match primitive.kind {
                PrimitiveKind::Box | PrimitiveKind::PortalBox => {
                    return TriggerVolume {
                        position: transform.position,
                        rotation: transform.rotation,
                        half_extents: extents,
                        sphere: false,
                    }
                    .contains_capsule(feet, height);
                }
                PrimitiveKind::Sphere => {
                    return TriggerVolume {
                        position: transform.position,
                        rotation: transform.rotation,
                        half_extents: extents,
                        sphere: true,
                    }
                    .contains_capsule(feet, height);
                }
                PrimitiveKind::None | PrimitiveKind::Unknown => {}
            }
        }

        let Some(bounds) = self.with_world(|world| world.reference_base_bounds(trigger)) else {
            return false;
        };
        let center = transform.rotation.matrix().apply_position(bounds.center());
        let position = Position::new(
            transform.position.x + center.x * scale,
            transform.position.y + center.y * scale,
            transform.position.z + center.z * scale,
        );

        TriggerVolume {
            position,
            rotation: transform.rotation,
            half_extents: scale_extents(bounds.half_extents(), scale),
            sphere: false,
        }
        .contains_capsule(feet, height)
    }
}
