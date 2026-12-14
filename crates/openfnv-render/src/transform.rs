//! Reference transforms for placed models.

use openfnv_data::{CollectionPlacement, Reference, Rotation, Vector3};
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
/// Angles are radians. The original `NiMatrix3::FromEulerAnglesXYZ` builds
/// clockwise axis matrices from the positive angles and composes them in
/// X * Y * Z order. Scale is uniform and is applied before translation.
#[must_use]
pub fn reference_transform(reference: &Reference) -> [[f32; 4]; 4] {
    pose_transform(
        reference.transform.position,
        reference.transform.rotation,
        reference.scale,
    )
}

/// Builds a collection part's local transform, relative to its collection reference.
#[must_use]
pub fn placement_transform(placement: &CollectionPlacement) -> [[f32; 4]; 4] {
    pose_transform(
        placement.transform.position,
        placement.transform.rotation,
        placement.scale,
    )
}

/// Builds the column-vector transform of a position, Euler rotation and uniform scale.
fn pose_transform(position: Vector3, rotation: Rotation, scale: f32) -> [[f32; 4]; 4] {
    let (sine_x, cosine_x) = rotation.pitch.sin_cos();
    let (sine_y, cosine_y) = rotation.roll.sin_cos();
    let (sine_z, cosine_z) = rotation.yaw.sin_cos();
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
            transform[row][column] = rotation[row][column] * scale;
        }
    }

    transform[0][3] = position.x;
    transform[1][3] = position.y;
    transform[2][3] = position.z;
    transform[3][3] = 1.0;
    transform
}

/// Multiplies the mesh's world matrix by `transform`, leaving geometry unchanged.
#[must_use]
pub fn place_mesh(mesh: &Mesh, transform: &[[f32; 4]; 4]) -> Mesh {
    Mesh {
        world: multiply(transform, &mesh.world),
        ..mesh.clone()
    }
}

/// Places every mesh of a NIF scene using the reference's own pose.
#[must_use]
pub fn place_scene(scene: &Scene, reference: &Reference) -> Vec<Mesh> {
    place_scene_with_transform(scene, &reference_transform(reference))
}

/// Places every mesh of a NIF scene with one already-composed world transform.
#[must_use]
pub fn place_scene_with_transform(scene: &Scene, transform: &[[f32; 4]; 4]) -> Vec<Mesh> {
    scene
        .meshes
        .iter()
        .map(|mesh| place_mesh(mesh, transform))
        .collect()
}
