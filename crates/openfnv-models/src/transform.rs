//! Borrowed mesh placements under placed references.

use openfnv_core::TransformMatrix;
use openfnv_data::Reference;
use openfnv_formats_nif::{Mesh, Scene};

/// One mesh placement borrowing its source geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedMesh<'a> {
    /// Borrowed source mesh with material and geometry.
    pub mesh: &'a Mesh,

    /// Composed world matrix for this placement.
    pub world: TransformMatrix,
}

impl<'a> PlacedMesh<'a> {
    /// Composes a mesh's world matrix with `transform` without cloning geometry.
    #[must_use]
    pub fn place(mesh: &'a Mesh, transform: &TransformMatrix) -> Self {
        Self {
            mesh,
            world: transform.multiply(&mesh.world),
        }
    }

    /// Places every mesh of a NIF scene using the reference's own pose.
    #[must_use]
    pub fn from_scene(scene: &'a Scene, reference: &Reference) -> Vec<Self> {
        Self::from_scene_with_transform(scene, &reference.world_transform())
    }

    /// Places every mesh of a NIF scene with one already-composed world transform.
    #[must_use]
    pub fn from_scene_with_transform(scene: &'a Scene, transform: &TransformMatrix) -> Vec<Self> {
        scene
            .meshes
            .iter()
            .map(|mesh| Self::place(mesh, transform))
            .collect()
    }
}
