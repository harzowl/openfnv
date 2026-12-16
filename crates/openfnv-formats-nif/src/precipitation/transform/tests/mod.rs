use super::*;

const ROTATION_Z: [[f32; 3]; 3] = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

#[test]
fn applies_scale_rotation_and_translation_in_order() {
    let transform = PrecipitationTransform {
        rotation: ROTATION_Z,
        translation: [10.0, 20.0, 30.0],
        scale: 2.0,
    };

    assert_eq!(transform.apply_point([1.0, 0.0, 0.0]), [10.0, 18.0, 30.0]);
    assert_eq!(transform.apply_rotation([1.0, 0.0, 0.0]), [0.0, -1.0, 0.0]);
}

#[test]
fn composing_and_inverting_round_trip() {
    let parent = PrecipitationTransform {
        rotation: ROTATION_Z,
        translation: [10.0, 0.0, 0.0],
        scale: 2.0,
    };
    let child = PrecipitationTransform {
        scale: 0.5,
        translation: [0.0, 0.0, 4.0],
        ..PrecipitationTransform::IDENTITY
    };
    let world = parent.then_child(&child);
    let point = [3.0, -4.0, 5.0];

    assert_eq!(
        world.apply_point(point),
        parent.apply_point(child.apply_point(point))
    );
    assert_eq!(world.inverse().apply_point(world.apply_point(point)), point);
    assert_eq!(
        PrecipitationTransform::scaled(0.0).inverse(),
        PrecipitationTransform::IDENTITY
    );
}
