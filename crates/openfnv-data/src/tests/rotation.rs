//! Rotation type tests.

use crate::Rotation;
use openfnv_core::Radians;

#[test]
fn maps_pitch_roll_and_yaw() {
    let rotation = Rotation::new(Radians::new(1.0), Radians::new(2.0), Radians::new(3.0));

    assert_eq!(rotation.pitch, 1.0);
    assert_eq!(rotation.roll, 2.0);
    assert_eq!(rotation.yaw, 3.0);
    assert_eq!(
        Rotation::new(Radians::new(4.0), Radians::new(5.0), Radians::new(6.0)).yaw,
        6.0
    );
}

#[test]
fn defaults_to_zero() {
    assert_eq!(Rotation::default(), Rotation::ZERO);
    assert_eq!(Rotation::yaw(Radians::new(1.5)).pitch, 0.0);
}

#[test]
fn builds_clockwise_euler_xyz_matrix() {
    let quarter_turn = std::f32::consts::FRAC_PI_2;
    let matrix = Rotation::yaw(Radians::new(quarter_turn)).matrix();
    let rotated = matrix.apply_position(crate::Position::new(1.0, 0.0, 0.0));

    assert!(rotated.x.abs() < 1e-5);
    assert!((rotated.y + 1.0).abs() < 1e-5);
    assert!(rotated.z.abs() < 1e-5);
}
