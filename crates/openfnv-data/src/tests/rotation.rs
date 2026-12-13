//! Rotation type tests.

use crate::Rotation;

#[test]
fn maps_pitch_roll_and_yaw() {
    let rotation = Rotation::new(1.0, 2.0, 3.0);

    assert_eq!(rotation.pitch, 1.0);
    assert_eq!(rotation.roll, 2.0);
    assert_eq!(rotation.yaw, 3.0);
    assert_eq!(rotation.to_array(), [1.0, 2.0, 3.0]);
    assert_eq!(Rotation::from_array([4.0, 5.0, 6.0]).yaw, 6.0);
}

#[test]
fn defaults_to_zero() {
    assert_eq!(Rotation::default(), Rotation::ZERO);
    assert_eq!(Rotation::yaw(1.5).pitch, 0.0);
}
