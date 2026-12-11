//! Ray tests shared by interaction and combat.

use bevy::prelude::{GlobalTransform, Vec3};

/// Returns the camera's world position and forward direction.
pub(crate) fn camera_ray(camera: &GlobalTransform) -> (Vec3, Vec3) {
    (camera.translation(), camera.rotation() * Vec3::NEG_Z)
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
    fn ray_hits_the_sphere_in_front() {
        let hit = ray_sphere(Vec3::ZERO, Vec3::NEG_Z, Vec3::new(0.0, 0.0, -100.0), 50.0);

        assert!(hit.is_some_and(|distance| (distance - 50.0).abs() < 0.01));
        assert!(ray_sphere(Vec3::ZERO, Vec3::Z, Vec3::new(0.0, 0.0, -100.0), 50.0).is_none());
    }
}
