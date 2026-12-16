use super::*;

#[test]
fn body_offset_rotates_and_scales_its_translation() {
    let half = std::f32::consts::FRAC_PI_4;
    let offset = BodyOffset {
        translation: [1.0, 0.0, 0.0],
        rotation: [0.0, 0.0, half.sin(), half.cos()],
    };
    let matrix = body_offset_matrix(offset);

    assert!((matrix[0][3] - 7.0).abs() < 1e-6);

    let rotated = apply(&matrix, [1.0, 0.0, 0.0]);
    assert!((rotated[0] - 7.0).abs() < 1e-6, "{rotated:?}");
    assert!((rotated[1] - 1.0).abs() < 1e-6, "{rotated:?}");
}

#[test]
fn box_hulls_have_eight_corners() {
    assert_eq!(box_hull([1.0; 3]).len(), 8);
}

#[test]
fn place_shape_preserves_analytic_primitives() {
    use crate::collision::{ColliderShape, place_shape};

    let matrix = [
        [0.0, -2.0, 0.0, 10.0],
        [2.0, 0.0, 0.0, 20.0],
        [0.0, 0.0, 2.0, 30.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let owner = openfnv_core::FormId::from_raw(0x800);

    let sphere = place_shape(
        owner,
        &LocalShape::Sphere {
            center: [1.0, 0.0, 0.0],
            radius: 0.5,
        },
        &matrix,
    );
    let ColliderShape::Sphere { center, radius } = sphere.shape else {
        panic!("sphere");
    };
    assert!((center[0] - 10.0).abs() < 1e-5, "{center:?}");
    assert!((center[1] - 22.0).abs() < 1e-5, "{center:?}");
    assert!((center[2] - 30.0).abs() < 1e-5, "{center:?}");
    assert!((radius - 1.0).abs() < 1e-5, "{radius}");

    let capsule = place_shape(
        owner,
        &LocalShape::Capsule {
            first: [0.0, 0.0, -1.0],
            second: [0.0, 0.0, 1.0],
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
    assert!((first[2] - 28.0).abs() < 1e-5, "{first:?}");
    assert!((second[2] - 32.0).abs() < 1e-5, "{second:?}");
    assert!((radius - 0.5).abs() < 1e-5, "{radius}");
}
