use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

use super::*;

#[test]
fn view_angles_start_at_zero() {
    let angles = ViewAngles::from_rotation(Quat::IDENTITY);

    assert_eq!(
        angles,
        ViewAngles {
            yaw: 0.0,
            pitch: 0.0
        }
    );
}

#[test]
fn view_angles_wrap_negative_yaw() {
    let angles = ViewAngles::from_rotation(Quat::from_rotation_y(-FRAC_PI_2));

    assert!((angles.yaw - 270.0).abs() < 0.01);
}

#[test]
fn view_angles_keep_yaw_and_pitch() {
    let rotation = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_6);
    let angles = ViewAngles::from_rotation(rotation);

    assert!((angles.yaw - 90.0).abs() < 0.01);
    assert!((angles.pitch - 30.0).abs() < 0.01);
}

#[test]
fn overlay_label_includes_rotation() {
    let label = overlay_label(
        60.0,
        Vec3::ZERO,
        Quat::from_rotation_y(FRAC_PI_2),
        "Goodsprings",
        105,
        true,
    );

    assert!(label.contains("rot yaw 90 pitch 0"), "{label}");
    assert!(label.contains("cell Goodsprings"), "{label}");
}
