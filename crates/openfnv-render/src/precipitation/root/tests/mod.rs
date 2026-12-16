use super::*;

fn assert_close(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < 1e-4,
        "{actual} != {expected}"
    );
}

#[test]
fn converts_identity_and_rotated_placement_into_bevy_space() {
    let identity = PrecipitationTransform {
        translation: [0.0, 0.0, 1024.0],
        ..PrecipitationTransform::IDENTITY
    };
    let transform = system_transform(&identity);

    assert_close(transform.translation, Vec3::new(0.0, 1024.0, 0.0));
    assert_close(transform.rotation * Vec3::Y, Vec3::Y);
    assert_close(transform.rotation * Vec3::X, Vec3::X);

    let rotated = PrecipitationTransform {
        rotation: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        ..PrecipitationTransform::IDENTITY
    };
    let transform = system_transform(&rotated);

    assert_close(transform.rotation * Vec3::X, Vec3::Z);
}

#[test]
fn composes_the_scripted_feet_offset_before_system_placement() {
    let root = PrecipitationTransform {
        translation: [0.0, 0.0, -120.0],
        ..PrecipitationTransform::IDENTITY
    };
    let model = PrecipitationTransform {
        translation: [0.0, 0.0, 1024.0],
        ..PrecipitationTransform::IDENTITY
    };
    let placement = root.then_child(&model);
    let transform = system_transform(&placement);

    assert_close(transform.translation, Vec3::new(0.0, 904.0, 0.0));
    assert_close(
        Vec3::from_array(placement.inverse().apply_point([0.0; 3])),
        Vec3::new(0.0, 0.0, -904.0),
    );
}
