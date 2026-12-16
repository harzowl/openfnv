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
fn primitive_hulls_have_sample_points() {
    assert_eq!(box_hull([1.0; 3]).len(), 8);
    assert!(sphere_hull(1.0).len() >= 6);
    assert!(capsule_hull([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.5).len() >= 10);
}
