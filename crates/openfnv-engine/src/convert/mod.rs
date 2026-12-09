//! Conversion from parsed data to Bevy render assets.
//!
//! The formats crate stays Bevy-free. This module owns the single axis
//! conversion, the material mapping, and the shared handle caches. Repeated
//! references to the same asset reuse one GPU mesh, material, or image.

mod image;
mod material;
mod nif;
mod terrain;

/// Imports shared by the conversion submodules.
mod bevy_prelude {
    pub(super) use bevy::asset::RenderAssetUsages;
    pub(super) use bevy::math::bounding::Aabb3d;
    pub(super) use bevy::mesh::Indices;
    pub(super) use bevy::prelude::*;
    pub(super) use bevy::render::render_resource::PrimitiveTopology;
    pub(super) use openfnv_formats::asset::{AssetPath, AssetSource};
}

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use bevy::math::bounding::Aabb3d;
use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::nif::{MaterialId, MeshId, Transform as NifTransform, Vector3 as NifVector3};

pub use image::{TextureUse, image_from_dds};
pub use material::{ConvertedMaterial, SurfaceState};
pub use nif::{ConvertedEntity, ConvertedMesh, ConvertedNif};
pub use terrain::{ConvertedQuadrant, ConvertedTerrain};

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
    /// Terrain materials keyed by their base texture path.
    terrain_materials: HashMap<Option<AssetPath>, Handle<StandardMaterial>>,
    /// Neutral material used by shapes without shading properties.
    fallback_material: Option<Handle<StandardMaterial>>,
}

/// Registers the conversion caches and the landscape texture table.
pub struct ConversionPlugin;

impl Plugin for ConversionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AssetConversion>()
            .init_resource::<LandscapeTextures>();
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

/// Converts a NIF transform into Bevy space.
///
/// Translation uses [`to_bevy`]. The rotation is conjugated by the same basis
/// change, which for this axis swap means taking the NIF columns in
/// `x, z, -y` order before building the quaternion.
#[must_use]
pub fn to_bevy_transform(value: NifTransform) -> Transform {
    let rotation = value.rotation;
    let first = to_bevy(rotation.first);
    let second = to_bevy(rotation.third);
    let third = -to_bevy(rotation.second);
    let rotation = Quat::from_mat3(&Mat3::from_cols(first, second, third));

    Transform {
        translation: to_bevy(value.translation),
        rotation,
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
