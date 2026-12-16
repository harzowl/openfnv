use super::*;
use openfnv_core::{Offset, Position, RotationMatrix, RotationRow};

fn assert_close(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < 1e-4,
        "{actual} != {expected}"
    );
}

#[test]
fn converts_identity_and_rotated_placement_into_bevy_space() {
    let identity = PrecipitationTransform {
        translation: Offset::new(0.0, 0.0, 1024.0),
        ..PrecipitationTransform::IDENTITY
    };
    let transform = system_transform(&identity);

    assert_close(transform.translation, Vec3::new(0.0, 1024.0, 0.0));
    assert_close(transform.rotation * Vec3::Y, Vec3::Y);
    assert_close(transform.rotation * Vec3::X, Vec3::X);

    let rotated = PrecipitationTransform {
        rotation: RotationMatrix {
            first_row: RotationRow {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            second_row: RotationRow {
                x: -1.0,
                y: 0.0,
                z: 0.0,
            },
            third_row: RotationRow {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        },
        ..PrecipitationTransform::IDENTITY
    };
    let transform = system_transform(&rotated);

    assert_close(transform.rotation * Vec3::X, Vec3::Z);
}

#[test]
fn composes_the_scripted_feet_offset_before_system_placement() {
    let root = PrecipitationTransform {
        translation: Offset::new(0.0, 0.0, -120.0),
        ..PrecipitationTransform::IDENTITY
    };
    let model = PrecipitationTransform {
        translation: Offset::new(0.0, 0.0, 1024.0),
        ..PrecipitationTransform::IDENTITY
    };
    let placement = root.then_child(&model);
    let transform = system_transform(&placement);

    assert_close(transform.translation, Vec3::new(0.0, 904.0, 0.0));

    let eye = placement.inverse().apply_point(Position::ZERO);
    assert_close(Vec3::new(eye.x, eye.y, eye.z), Vec3::new(0.0, 0.0, -904.0));
}
