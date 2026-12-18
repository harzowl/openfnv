//! Reference transforms for placed models.

use openfnv_core::{Position, RotationMatrix, RotationRow, TransformMatrix, TransformRow};
use openfnv_data::{CollectionPlacement, Reference, Rotation};
use openfnv_formats_nif::{Mesh, Scene};

/// Multiplies two column-vector 4x4 matrices stored row-major.
#[must_use]
pub fn multiply(left: &TransformMatrix, right: &TransformMatrix) -> TransformMatrix {
    left.multiply(right)
}

/// Builds the column-vector transform of a placed reference.
///
/// Angles are radians. The original `NiRotationMatrix::FromEulerAnglesXYZ` builds
/// clockwise axis matrices from the positive angles and composes them in
/// X * Y * Z order. Scale is uniform and is applied before translation.
#[must_use]
pub fn reference_transform(reference: &Reference) -> TransformMatrix {
    pose_transform(
        reference.transform.position,
        reference.transform.rotation,
        reference.scale,
    )
}

/// Builds a collection part's local transform, relative to its collection reference.
#[must_use]
pub fn placement_transform(placement: &CollectionPlacement) -> TransformMatrix {
    pose_transform(
        placement.transform.position,
        placement.transform.rotation,
        placement.scale,
    )
}

/// Builds the 3 by 3 column-vector rotation of an Euler pose.
///
/// It follows the same clockwise X, Y, Z composition as [`reference_transform`].
pub fn pose_rotation(rotation: Rotation) -> RotationMatrix {
    let (sx, cx) = rotation.pitch.sin_cos();
    let (sy, cy) = rotation.roll.sin_cos();
    let (sz, cz) = rotation.yaw.sin_cos();

    RotationMatrix::new(
        RotationRow::new(cy * cz, cy * sz, -sy),
        RotationRow::new(cx * -sz + sx * sy * cz, cx * cz + sx * sy * sz, sx * cy),
        RotationRow::new(sx * sz + cx * sy * cz, -sx * cz + cx * sy * sz, cx * cy),
    )
}

/// Builds the column-vector transform of a position, Euler rotation and uniform scale.
fn pose_transform(position: Position, rotation: Rotation, scale: f32) -> TransformMatrix {
    let rotation = pose_rotation(rotation);

    TransformMatrix::new(
        scaled_row(rotation.first_row, scale, position.x),
        scaled_row(rotation.second_row, scale, position.y),
        scaled_row(rotation.third_row, scale, position.z),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    )
}

/// Scales one rotation row and appends its translation component.
fn scaled_row(values: RotationRow, scale: f32, translation: f32) -> TransformRow {
    TransformRow::new(
        values.x * scale,
        values.y * scale,
        values.z * scale,
        translation,
    )
}

/// One mesh placement borrowing its source geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedMesh<'a> {
    /// Borrowed source mesh with material and geometry.
    pub mesh: &'a Mesh,

    /// Composed world matrix for this placement.
    pub world: TransformMatrix,
}

/// Composes a mesh's world matrix with `transform` without cloning geometry.
#[must_use]
pub fn place_mesh<'a>(mesh: &'a Mesh, transform: &TransformMatrix) -> PlacedMesh<'a> {
    PlacedMesh {
        mesh,
        world: transform.multiply(&mesh.world),
    }
}

/// Places every mesh of a NIF scene using the reference's own pose.
#[must_use]
pub fn place_scene<'a>(scene: &'a Scene, reference: &Reference) -> Vec<PlacedMesh<'a>> {
    place_scene_with_transform(scene, &reference_transform(reference))
}

/// Places every mesh of a NIF scene with one already-composed world transform.
#[must_use]
pub fn place_scene_with_transform<'a>(
    scene: &'a Scene,
    transform: &TransformMatrix,
) -> Vec<PlacedMesh<'a>> {
    scene
        .meshes
        .iter()
        .map(|mesh| place_mesh(mesh, transform))
        .collect()
}
