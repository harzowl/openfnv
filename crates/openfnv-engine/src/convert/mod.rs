//! Conversion from parsed data to Bevy render assets.
//!
//! The formats crate stays Bevy-free. This module owns the single axis
//! conversion, the material mapping, and the shared handle caches. Repeated
//! references to the same asset reuse one GPU mesh, material, or image.

mod image;
mod material;
mod nif;
mod prepare;
mod skirt;
mod spawn;
mod terrain;
mod terrain_material;

/// Imports shared by the conversion submodules.
mod bevy_prelude {
    pub(super) use bevy::asset::RenderAssetUsages;
    pub(super) use bevy::math::bounding::Aabb3d;
    pub(super) use bevy::mesh::{Indices, MeshVertexAttribute, VertexAttributeValues};
    pub(super) use bevy::prelude::*;
    pub(super) use bevy::render::render_resource::PrimitiveTopology;
    pub(super) use openfnv_formats::asset::{AssetPath, AssetSource};
}

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::nif::{
    MaterialId, Matrix3 as NifRotation, MeshId, Transform as NifTransform, Vector3 as NifVector3,
};

pub use image::{TextureUse, image_from_dds};
pub use material::{ConvertedMaterial, SurfaceState};
pub use nif::{
    ConvertedEntity, ConvertedMesh, ConvertedNif, mesh_from_indices, mesh_from_indices_with_skirts,
    mesh_from_indices_with_skirts_and_uv1,
};
pub use prepare::{PreparedNif, PreparedTextures, open_nif, prepare_nif};
pub use spawn::spawn_converted_nif;
pub use terrain::{
    ConvertedQuadrant, ConvertedTerrain, DEFAULT_LAND_TEXTURE, TerrainAssets, terrain_indices,
};
pub use terrain_material::{TerrainExtension, TerrainMaterial, TerrainParams};

/// Identifies one cached mesh by the file that owns it and the geometry block.
///
/// The path is part of the key because two NIF files can use the same block
/// index for different geometry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MeshCacheKey {
    /// The NIF asset that owns the geometry.
    path: AssetPath,

    /// The geometry-data block inside that file.
    mesh: MeshId,
}

/// One cached mesh and its converted bounds.
#[derive(Debug, Clone)]
struct CachedMesh {
    /// The shared GPU mesh.
    handle: Handle<Mesh>,

    /// Bounds in Bevy space.
    bounds: Aabb3d,
}

/// Identifies one cached material by its owning file and resolved material.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MaterialCacheKey {
    /// The NIF asset that owns the material.
    path: AssetPath,

    /// The resolved material slot inside that file.
    material: MaterialId,
}

/// Identifies one cached image by its path and colour-space use.
///
/// The same DDS can be sampled as colour in one material and as linear data
/// in another, so the use is part of the key and the upload format.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TextureCacheKey {
    /// Canonical path of the DDS file.
    path: AssetPath,

    /// How the pixels are sampled.
    use_kind: TextureUse,
}

/// Wraps the synchronous asset source for use as a Bevy resource.
#[derive(Resource, Clone)]
pub struct AssetSourceResource {
    /// The shared source.
    pub source: Arc<AssetSource>,
}

/// Resolved `LTEX` texture paths keyed by form ID.
///
/// The cell loader fills this from `LTEX` and `TXST` records; the terrain
/// converter only needs the final archive-relative path.
#[derive(Resource, Debug, Clone, Default)]
pub struct LandscapeTextures {
    paths: BTreeMap<FormId, String>,
}

impl LandscapeTextures {
    /// Records the path for one landscape texture.
    pub fn insert(&mut self, texture: FormId, path: impl Into<String>) {
        self.paths.insert(texture, path.into());
    }

    /// Returns the path for a landscape texture, when the loader resolved it.
    #[must_use]
    pub fn path(&self, texture: FormId) -> Option<&str> {
        self.paths.get(&texture).map(String::as_str)
    }

    /// Removes one resolved landscape texture.
    pub fn remove(&mut self, texture: FormId) {
        self.paths.remove(&texture);
    }

    /// Returns the number of resolved landscape textures.
    #[must_use]
    pub fn len(&self) -> usize {
        self.paths.len()
    }

    /// Returns whether no landscape texture has been resolved.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }
}

/// Caches converted meshes, materials, and images.
///
/// The resource is owned by the app and mutated by the cell loader. A cache
/// hit reuses the handle stored on the first conversion.
#[derive(Resource, Default)]
pub struct AssetConversion {
    /// Meshes keyed by file and geometry block.
    meshes: HashMap<MeshCacheKey, CachedMesh>,

    /// Materials keyed by file and resolved material.
    materials: HashMap<MaterialCacheKey, ConvertedMaterial>,

    /// Images keyed by path and colour-space use.
    textures: HashMap<TextureCacheKey, Handle<Image>>,

    /// Texture paths confirmed absent from the mounted data.
    missing_textures: HashSet<AssetPath>,

    /// Mean specular mask per normal map path.
    normal_masks: HashMap<AssetPath, Option<f32>>,

    /// Neutral material used by shapes without shading properties.
    fallback_material: Option<Handle<StandardMaterial>>,
}

/// Registers the conversion caches and the landscape texture table.
pub struct ConversionPlugin;

impl Plugin for ConversionPlugin {
    fn build(&self, app: &mut App) {
        register_terrain_material(app);
        app.init_resource::<AssetConversion>()
            .init_resource::<LandscapeTextures>();
    }
}

/// Registers the landscape shader and material once.
pub(crate) fn register_terrain_material(app: &mut App) {
    if !app.is_plugin_added::<terrain_material::TerrainMaterialPlugin>() {
        app.add_plugins(terrain_material::TerrainMaterialPlugin);
    }
}

/// Applies the one NIF-to-Bevy basis change.
///
/// NIF is Z-up and Bevy is Y-up, so `(x, y, z)` becomes `(x, z, -y)`. The swap
/// has determinant one: triangle winding is preserved and normals and tangents
/// keep their orientation. Every conversion path uses this function so physics
/// and rendering cannot drift apart.
#[must_use]
pub fn to_bevy(value: NifVector3) -> Vec3 {
    Vec3::new(value.x, value.z, -value.y)
}

/// Converts a NIF rotation matrix into Bevy space.
///
/// The basis change is a conjugation. For the `(x, y, z) -> (x, z, -y)` swap
/// that means taking the NIF columns in `x, z, -y` order before building the
/// quaternion. Render and reference placement both use this function.
#[must_use]
pub fn to_bevy_rotation(rotation: NifRotation) -> Quat {
    let first = to_bevy(rotation.first);
    let second = to_bevy(rotation.third);
    let third = -to_bevy(rotation.second);

    Quat::from_mat3(&Mat3::from_cols(first, second, third))
}

/// Converts an exterior reference's Euler rotation into Bevy space.
///
/// The game stores reference rotations as XYZ Euler angles in radians and
/// composes them in X * Y * Z order with clockwise axis matrices. This builds
/// the same matrix before the shared [`to_bevy_rotation`] seam.
#[must_use]
pub fn to_bevy_euler_rotation(angles: NifVector3) -> Quat {
    let (sin_x, cos_x) = (-angles.x).sin_cos();
    let (sin_y, cos_y) = (-angles.y).sin_cos();
    let (sin_z, cos_z) = (-angles.z).sin_cos();
    let rotation_x = NifRotation {
        first: NifVector3::new(1.0, 0.0, 0.0),
        second: NifVector3::new(0.0, cos_x, sin_x),
        third: NifVector3::new(0.0, -sin_x, cos_x),
    };
    let rotation_y = NifRotation {
        first: NifVector3::new(cos_y, 0.0, -sin_y),
        second: NifVector3::new(0.0, 1.0, 0.0),
        third: NifVector3::new(sin_y, 0.0, cos_y),
    };
    let rotation_z = NifRotation {
        first: NifVector3::new(cos_z, sin_z, 0.0),
        second: NifVector3::new(-sin_z, cos_z, 0.0),
        third: NifVector3::new(0.0, 0.0, 1.0),
    };

    to_bevy_rotation(
        rotation_x
            .multiply_matrix(rotation_y)
            .multiply_matrix(rotation_z),
    )
}

/// Converts a NIF transform into Bevy space.
///
/// Translation uses [`to_bevy`] and the rotation uses [`to_bevy_rotation`], so
/// every conversion path shares the same axis seam.
#[must_use]
pub fn to_bevy_transform(value: NifTransform) -> Transform {
    Transform {
        translation: to_bevy(value.translation),
        rotation: to_bevy_rotation(value.rotation),
        scale: Vec3::splat(value.scale),
    }
}

/// Returns the bounds of converted positions.
fn bounds_from_positions(positions: &[[f32; 3]]) -> Aabb3d {
    let Some(first) = positions.first() else {
        return Aabb3d::new(Vec3::ZERO, Vec3::ZERO);
    };

    let mut min = Vec3::from_array(*first);
    let mut max = min;

    for position in &positions[1..] {
        let position = Vec3::from_array(*position);
        min = min.min(position);
        max = max.max(position);
    }

    Aabb3d::from_min_max(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_yaw_matches_the_game_order() {
        let rotation =
            to_bevy_euler_rotation(NifVector3::new(0.0, 0.0, std::f32::consts::FRAC_PI_2));
        let direction = rotation * Vec3::X;

        assert!((direction - Vec3::Z).length() < 1.0e-5);
    }

    #[test]
    fn reference_pitch_matches_the_game_order() {
        let rotation =
            to_bevy_euler_rotation(NifVector3::new(std::f32::consts::FRAC_PI_2, 0.0, 0.0));
        let direction = rotation * Vec3::NEG_Z;

        assert!((direction - Vec3::NEG_Y).length() < 1.0e-5);
    }

    #[test]
    fn reference_order_keeps_wall_art_vertical() {
        let rotation = to_bevy_euler_rotation(NifVector3::new(
            std::f32::consts::FRAC_PI_2,
            0.0,
            std::f32::consts::FRAC_PI_2,
        ));
        let normal = rotation * Vec3::Z;

        assert!(normal.y.abs() < 1.0e-5, "{normal:?}");
    }

    #[test]
    fn reference_order_keeps_the_cue_horizontal() {
        let rotation = to_bevy_euler_rotation(NifVector3::new(4.824, -0.559, 4.624));
        let long_axis = rotation * Vec3::NEG_Z;

        assert!(long_axis.y.abs() < 0.1, "{long_axis:?}");
    }

    #[test]
    fn landscape_texture_remove_clears_the_entry() {
        let texture = FormId::from_parts(0, 1);
        let mut textures = LandscapeTextures::default();
        textures.insert(texture, "textures/landscape/dirt.dds");

        assert_eq!(textures.len(), 1);
        textures.remove(texture);

        assert!(textures.is_empty());
        assert!(textures.path(texture).is_none());
    }
}
