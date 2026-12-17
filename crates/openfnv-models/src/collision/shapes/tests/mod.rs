use super::*;
use openfnv_core::{Extents, Offset, Position, Quaternion, TransformMatrix, TransformRow};

#[test]
fn body_offset_rotates_and_scales_its_translation() {
    let half = std::f32::consts::FRAC_PI_4;
    let offset = BodyOffset {
        translation: Offset::new(1.0, 0.0, 0.0),
        rotation: Quaternion::new(0.0, 0.0, half.sin(), half.cos()),
    };
    let matrix = body_offset_matrix(offset);

    assert!((matrix.first_row.w - 7.0).abs() < 1e-6);

    let rotated = matrix.transform_point(Position::new(1.0, 0.0, 0.0));
    assert!((rotated.x - 7.0).abs() < 1e-6, "{rotated:?}");
    assert!((rotated.y - 1.0).abs() < 1e-6, "{rotated:?}");
}

#[test]
fn box_hulls_have_eight_corners() {
    assert_eq!(box_hull(Extents::new(1.0, 1.0, 1.0)).len(), 8);
}

#[test]
fn place_shape_preserves_analytic_primitives() {
    use crate::collision::{ColliderShape, place_shape};

    let matrix = TransformMatrix::new(
        TransformRow::new(0.0, -2.0, 0.0, 10.0),
        TransformRow::new(2.0, 0.0, 0.0, 20.0),
        TransformRow::new(0.0, 0.0, 2.0, 30.0),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    );
    let owner = openfnv_core::FormId::from_raw(0x800);

    let sphere = place_shape(
        owner,
        &LocalShape::Sphere {
            center: Position::new(1.0, 0.0, 0.0),
            radius: 0.5,
        },
        &matrix,
    );
    let ColliderShape::Sphere { center, radius } = sphere.shape else {
        panic!("sphere");
    };
    assert!((center.x - 10.0).abs() < 1e-5, "{center:?}");
    assert!((center.y - 22.0).abs() < 1e-5, "{center:?}");
    assert!((center.z - 30.0).abs() < 1e-5, "{center:?}");
    assert!((radius - 1.0).abs() < 1e-5, "{radius}");

    let capsule = place_shape(
        owner,
        &LocalShape::Capsule {
            first: Position::new(0.0, 0.0, -1.0),
            second: Position::new(0.0, 0.0, 1.0),
            radius: 0.25,
        },
        &matrix,
    );
    let ColliderShape::Capsule {
        first,
        second,
        radius,
    } = capsule.shape
    else {
        panic!("capsule");
    };
    assert!((first.z - 28.0).abs() < 1e-5, "{first:?}");
    assert!((second.z - 32.0).abs() < 1e-5, "{second:?}");
    assert!((radius - 0.5).abs() < 1e-5, "{radius}");
}
