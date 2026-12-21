use super::*;

const ROTATION_Z: RotationMatrix = RotationMatrix {
    first_row: RotationRow::new(0.0, 1.0, 0.0),
    second_row: RotationRow::new(-1.0, 0.0, 0.0),
    third_row: RotationRow::new(0.0, 0.0, 1.0),
};

#[test]
fn applies_scale_rotation_and_translation_in_order() {
    let transform = PrecipitationTransform {
        rotation: ROTATION_Z,
        translation: Offset::new(10.0, 20.0, 30.0),
        scale: TransformScale::new(2.0),
    };

    assert_eq!(
        transform.apply_point(Position::from_xz(1.0, 0.0)),
        Position::new(10.0, 18.0, 30.0)
    );
    assert_eq!(
        transform.apply_direction(Direction::from_xy(1.0, 0.0)),
        Direction::from_xy(0.0, -1.0)
    );
}

#[test]
fn composing_and_inverting_round_trip() {
    let parent = PrecipitationTransform {
        rotation: ROTATION_Z,
        translation: Offset::new(10.0, 0.0, 0.0),
        scale: TransformScale::new(2.0),
    };
    let child = PrecipitationTransform {
        scale: TransformScale::new(0.5),
        translation: Offset::new(0.0, 0.0, 4.0),
        ..PrecipitationTransform::IDENTITY
    };
    let world = parent.then_child(&child);
    let point = Position::new(3.0, -4.0, 5.0);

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
