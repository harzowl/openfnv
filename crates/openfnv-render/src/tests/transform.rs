//! Reference transform tests.

use openfnv_core::FormId;
use openfnv_data::{Reference, Vector3};

use crate::reference_transform;

fn reference(position: [f32; 3], rotation: [f32; 3], scale: f32) -> Reference {
    Reference {
        editor_id: None,
        base: FormId::from_raw(1),
        position: Vector3 {
            x: position[0],
            y: position[1],
            z: position[2],
        },
        rotation: Vector3 {
            x: rotation[0],
            y: rotation[1],
            z: rotation[2],
        },
        scale,
    }
}

fn apply(transform: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        transform[0][0] * point[0]
            + transform[0][1] * point[1]
            + transform[0][2] * point[2]
            + transform[0][3],
        transform[1][0] * point[0]
            + transform[1][1] * point[1]
            + transform[1][2] * point[2]
            + transform[1][3],
        transform[2][0] * point[0]
            + transform[2][1] * point[1]
            + transform[2][2] * point[2]
            + transform[2][3],
    ]
}

fn close(left: [f32; 3], right: [f32; 3]) {
    for (left, right) in left.into_iter().zip(right) {
        assert!((left - right).abs() < 1e-5, "{left} != {right}");
    }
}

#[test]
fn identity_keeps_a_point() {
    let transform = reference_transform(&reference([0.0; 3], [0.0; 3], 1.0));

    close(apply(&transform, [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
}

#[test]
fn rotates_around_each_axis() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let x = reference_transform(&reference([0.0; 3], [quarter, 0.0, 0.0], 1.0));
    let z = reference_transform(&reference([0.0; 3], [0.0, 0.0, quarter], 1.0));

    close(apply(&x, [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
    close(apply(&z, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]);
}

#[test]
fn applies_x_before_z() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let transform = reference_transform(&reference([0.0; 3], [quarter, 0.0, quarter], 1.0));

    close(apply(&transform, [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
}

#[test]
fn scales_then_translates() {
    let transform = reference_transform(&reference([10.0, 20.0, 30.0], [0.0; 3], 2.0));

    close(apply(&transform, [1.0, 1.0, 1.0]), [12.0, 22.0, 32.0]);
}
