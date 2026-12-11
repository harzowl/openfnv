//! Ray tests shared by interaction and combat.

use bevy::prelude::{Component, GlobalTransform, Query, Vec3, With};
use openfnv_engine::{CharacterCollider, FirstPersonCamera};
use openfnv_formats::esm::ObjectBounds;

use crate::player::Player;

/// A reference's model-space interaction box.
#[derive(Debug, Clone, Copy, Component)]
pub(crate) struct InteractionBounds {
    /// Minimum corner in the reference's local Bevy space.
    pub(crate) min: Vec3,

    /// Maximum corner in the reference's local Bevy space.
    pub(crate) max: Vec3,
}

impl InteractionBounds {
    /// Converts `OBND` game-space bounds, rejecting degenerate boxes.
    pub(crate) fn from_object_bounds(bounds: ObjectBounds) -> Option<Self> {
        let size = bounds.size();

        if size.x <= 0.0 || size.y <= 0.0 || size.z <= 0.0 {
            return None;
        }

        Some(Self {
            min: Vec3::new(bounds.min.x, bounds.min.z, -bounds.max.y),
            max: Vec3::new(bounds.max.x, bounds.max.z, -bounds.min.y),
        })
    }
}

/// Returns the camera's world position and forward direction.
pub(crate) fn camera_ray(camera: &GlobalTransform) -> (Vec3, Vec3) {
    (camera.translation(), camera.rotation() * Vec3::NEG_Z)
}

/// Returns the view ray plus the player collider to skip in world casts.
pub(crate) fn view_ray(
    camera: &GlobalTransform,
    player: Option<&Player>,
) -> (Vec3, Vec3, Option<CharacterCollider>) {
    let (origin, direction) = camera_ray(camera);
    let exclude = player.map(|player| player.collider);

    (origin, direction, exclude)
}

/// Returns the current first-person view ray, or `None` without a camera.
pub(crate) fn first_person_view(
    cameras: &Query<&GlobalTransform, With<FirstPersonCamera>>,
    players: &Query<&Player>,
) -> Option<(Vec3, Vec3, Option<CharacterCollider>)> {
    let camera = cameras.single().ok()?;

    Some(view_ray(camera, players.single().ok()))
}

/// Returns the ray's entry distance into a transformed interaction box.
pub(crate) fn ray_bounds(
    origin: Vec3,
    direction: Vec3,
    max_distance: f32,
    transform: &GlobalTransform,
    bounds: &InteractionBounds,
    padding: f32,
) -> Option<f32> {
    let inverse = transform.affine().inverse();
    let local_origin = inverse.transform_point3(origin);
    let local_direction = inverse.transform_vector3(direction);
    let scale = transform.scale().abs().max_element().max(f32::EPSILON);
    let pad = Vec3::splat(padding / scale);
    let min = bounds.min - pad;
    let max = bounds.max + pad;

    ray_aabb(local_origin, local_direction, min, max, max_distance)
}

/// Returns the near hit distance of a ray against an axis-aligned box.
fn ray_aabb(origin: Vec3, direction: Vec3, min: Vec3, max: Vec3, max_distance: f32) -> Option<f32> {
    let mut near: f32 = 0.0;
    let mut far: f32 = max_distance;
    let origin = origin.to_array();
    let direction = direction.to_array();
    let min = min.to_array();
    let max = max.to_array();

    for axis in 0..3 {
        if direction[axis].abs() < f32::EPSILON {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }

            continue;
        }

        let inverse = 1.0 / direction[axis];
        let mut first = (min[axis] - origin[axis]) * inverse;
        let mut second = (max[axis] - origin[axis]) * inverse;

        if first > second {
            std::mem::swap(&mut first, &mut second);
        }

        near = near.max(first);
        far = far.min(second);

        if near > far {
            return None;
        }
    }

    Some(near)
}

/// Returns the near ray-sphere hit distance, when the ray hits the sphere.
pub(crate) fn ray_sphere(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let offset = center - origin;
    let projection = offset.dot(direction);

    if projection < 0.0 {
        return None;
    }

    let closest = offset.length_squared() - projection * projection;
    let radius_squared = radius * radius;

    if closest > radius_squared {
        return None;
    }

    let half_chord = (radius_squared - closest).sqrt();
    let near = projection - half_chord;

    Some(if near >= 0.0 {
        near
    } else {
        projection + half_chord
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_bounds_convert_to_bevy_axes() {
        let bounds = InteractionBounds::from_object_bounds(ObjectBounds {
            min: openfnv_formats::esm::Vector3 {
                x: -30.0,
                y: -70.0,
                z: 0.0,
            },
            max: openfnv_formats::esm::Vector3 {
                x: 30.0,
                y: 70.0,
                z: 100.0,
            },
        })
        .expect("non-degenerate bounds");

        assert_eq!(bounds.min, Vec3::new(-30.0, 0.0, -70.0));
        assert_eq!(bounds.max, Vec3::new(30.0, 100.0, 70.0));
    }

    #[test]
    fn ray_hits_the_box_at_its_face() {
        let bounds = InteractionBounds {
            min: Vec3::splat(-1.0),
            max: Vec3::splat(1.0),
        };
        let transform = GlobalTransform::from_translation(Vec3::ZERO);

        let hit = ray_bounds(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::NEG_Z,
            10.0,
            &transform,
            &bounds,
            0.0,
        );

        assert!(hit.is_some_and(|distance| (distance - 4.0).abs() < 0.01));
        assert!(
            ray_bounds(
                Vec3::new(5.0, 0.0, 5.0),
                Vec3::NEG_Z,
                10.0,
                &transform,
                &bounds,
                0.0,
            )
            .is_none()
        );
    }

    #[test]
    fn ray_hits_the_sphere_in_front() {
        let hit = ray_sphere(Vec3::ZERO, Vec3::NEG_Z, Vec3::new(0.0, 0.0, -100.0), 50.0);

        assert!(hit.is_some_and(|distance| (distance - 50.0).abs() < 0.01));
        assert!(ray_sphere(Vec3::ZERO, Vec3::Z, Vec3::new(0.0, 0.0, -100.0), 50.0).is_none());
    }
}
