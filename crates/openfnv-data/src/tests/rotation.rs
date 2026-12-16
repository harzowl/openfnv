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
