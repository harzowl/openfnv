//! Reference transforms for placed models.

use openfnv_data::Reference;
use openfnv_formats_nif::{Mesh, Scene};

/// Multiplies two column-vector 4x4 matrices stored row-major.
#[must_use]
pub fn multiply(left: &[[f32; 4]; 4], right: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut result = [[0.0; 4]; 4];

    for row in 0..4 {
        for column in 0..4 {
            let mut sum = 0.0;

            for step in 0..4 {
                sum += left[row][step] * right[step][column];
            }

            result[row][column] = sum;
        }
    }

    result
}

/// Builds the column-vector transform of a placed reference.
///
/// Angles are radians and follow the original X, then Y, then Z convention.
/// The file's row-vector rotation is transposed so the matrix can be applied
/// as `transform * point`. Scale is uniform and is applied before translation.
#[must_use]
pub fn reference_transform(reference: &Reference) -> [[f32; 4]; 4] {
    let (sine_x, cosine_x) = reference.rotation.pitch.sin_cos();
    let (sine_y, cosine_y) = reference.rotation.roll.sin_cos();
    let (sine_z, cosine_z) = reference.rotation.yaw.sin_cos();
    let x = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, cosine_x, sine_x, 0.0],
        [0.0, -sine_x, cosine_x, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let y = [
        [cosine_y, 0.0, -sine_y, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [sine_y, 0.0, cosine_y, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let z = [
        [cosine_z, sine_z, 0.0, 0.0],
        [-sine_z, cosine_z, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let rotation = multiply(&multiply(&x, &y), &z);
    let mut transform = [[0.0; 4]; 4];

    for row in 0..3 {
        for column in 0..3 {
            transform[row][column] = rotation[column][row] * reference.scale;
        }
    }

    transform[0][3] = reference.position.x;
    transform[1][3] = reference.position.y;
    transform[2][3] = reference.position.z;
    transform[3][3] = 1.0;
    transform
}

/// Places a NIF mesh by a reference transform.
#[must_use]
pub fn place_mesh(mesh: &Mesh, transform: &[[f32; 4]; 4]) -> Mesh {
    Mesh {
        world: multiply(transform, &mesh.world),
        ..mesh.clone()
    }
}

/// Places every mesh of a NIF scene by a reference.
#[must_use]
pub fn place_scene(scene: &Scene, reference: &Reference) -> Vec<Mesh> {
    let transform = reference_transform(reference);

    scene
        .meshes
        .iter()
        .map(|mesh| place_mesh(mesh, &transform))
        .collect()
}
