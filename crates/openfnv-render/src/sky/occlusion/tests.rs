use bevy::prelude::{Mat4, Transform, Vec3};

use super::SUN_QUERY_SLOT;
use super::gpu::view_clip_from_world;
use super::query::sun_query_matrix;
use super::tracker::{SunOcclusionTracker, query_visibility};
use crate::sky::SkyLook;
use crate::sky::dome::SKY_RADIUS;

#[test]
fn query_count_maps_to_the_retail_occlusion_fraction() {
    assert_eq!(query_visibility(0), 1.0);
    assert_eq!(query_visibility(750), 0.5);
    assert_eq!(query_visibility(1500), 0.0);
    assert_eq!(query_visibility(3000), 0.0);
}

#[test]
fn pending_query_keeps_the_previous_visibility_until_a_result_arrives() {
    let mut tracker = SunOcclusionTracker::new();

    assert_eq!(tracker.visibility(), 1.0);
    assert!(tracker.issue(SUN_QUERY_SLOT));

    tracker.update_queries(None);
    assert_eq!(tracker.visibility(), 1.0);
    assert!(!tracker.issue(SUN_QUERY_SLOT));

    tracker.update_queries(Some(750));
    assert_eq!(tracker.visibility(), 0.5);
    assert!(tracker.issue(SUN_QUERY_SLOT));

    tracker.update_queries(Some(3000));
    assert_eq!(tracker.visibility(), 0.0);
}

#[test]
fn fewer_than_ten_pixels_is_full_occlusion() {
    let mut tracker = SunOcclusionTracker::new();
    assert!(tracker.issue(SUN_QUERY_SLOT));
    tracker.update_queries(Some(9));
    assert_eq!(tracker.visibility(), 1.0);

    assert!(tracker.issue(SUN_QUERY_SLOT));
    tracker.update_queries(Some(10));
    assert!((tracker.visibility() - (1.0 - 10.0 / 1500.0)).abs() < 1e-6);
}

#[test]
fn zero_pixels_counts_as_full_occlusion() {
    let mut tracker = SunOcclusionTracker::new();
    assert!(tracker.issue(SUN_QUERY_SLOT));
    tracker.update_queries(Some(0));
    assert_eq!(tracker.visibility(), 1.0);
}

#[test]
fn query_matrix_scales_the_camera_facing_billboard_by_one_twenty_fifth() {
    let mut look = SkyLook::neutral();
    look.sun_look.billboard = openfnv_core::Position::new(300.0, -100.0, 400.0);
    look.sun_look.base_size = 750.0;
    look.interior = false;

    let camera = Transform::from_xyz(10.0, 20.0, 30.0);
    let matrix = sun_query_matrix(&look, &camera).expect("query matrix");

    let raw = Vec3::new(300.0, 400.0, 100.0);
    let scale = SKY_RADIUS / raw.length();
    let center = camera.translation + raw * scale;
    let half = 750.0 * scale / 25.0;

    let (actual_scale, _rotation, actual_center) = matrix.to_scale_rotation_translation();
    assert!((actual_scale.x - half).abs() < 1e-2, "{actual_scale}");
    assert!((actual_scale.y - half).abs() < 1e-2, "{actual_scale}");
    assert!((actual_scale.z - half).abs() < 1e-2, "{actual_scale}");
    assert!(
        (actual_center - center).length() < 1.0,
        "{actual_center} {center}"
    );
}

#[test]
fn interior_look_has_no_query_matrix() {
    let mut look = SkyLook::neutral();
    look.interior = true;

    assert!(sun_query_matrix(&look, &Transform::IDENTITY).is_none());
}

#[test]
fn query_clip_matrix_inverts_the_camera_transform() {
    let camera = Transform::from_xyz(10.0, 20.0, 30.0);
    let world_from_view = camera.to_matrix();
    let clip_from_view = Mat4::from_scale(Vec3::new(2.0, 3.0, 0.5));
    let clip_from_world = view_clip_from_world(clip_from_view, None, world_from_view);

    let world_point = camera.translation + Vec3::new(0.0, 0.0, -5.0);
    let clip = clip_from_world * world_point.extend(1.0);
    let expected = clip_from_view * Vec3::new(0.0, 0.0, -5.0).extend(1.0);

    assert!((clip - expected).length() < 1e-4, "{clip} {expected}");
}
