//! Retail distant-land chunk extraction from one LOD NIF.

use std::sync::Arc;

use bevy::image::Image;
use bevy::mesh::{Indices, Mesh};
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position};
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::{Nif, Scene};

use super::model::LodScene;

use crate::scene::worker::ChunkCache;

use super::material::ATTRIBUTE_MORPH_HEIGHT;
use super::settings::lod_model_path;
use super::tree::LodNodeKey;
use crate::scene::assets::{image_from_dds, image_from_dds_linear, to_bevy};
use crate::scene::mesh::{insert_vec2_attribute, insert_vec3_attribute};

/// One prepared distant-land chunk ready for the main thread.
pub(crate) struct PreparedLodChunk {
    /// Quadtree node this chunk represents.
    pub(crate) node: LodNodeKey,

    /// World-space mesh with position, UV and morph-height attributes, or
    /// `None` when the model is missing or invalid.
    pub(crate) mesh: Option<Mesh>,

    /// Decoded chunk diffuse map, sampled as sRGB.
    pub(crate) diffuse: Option<Image>,

    /// Decoded chunk normal map, sampled linearly.
    pub(crate) normal: Option<Image>,
}

impl PreparedLodChunk {
    /// Returns whether the model produced no drawable terrain mesh.
    pub(crate) fn is_empty(&self) -> bool {
        self.mesh.is_none()
    }
}

/// Cache key combining the owning worldspace and quadtree node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct LodChunkKey {
    /// Worldspace root FormID.
    pub(crate) worldspace: FormId,

    /// Quadtree node.
    pub(crate) node: LodNodeKey,
}

/// Cached prepared LOD chunks with least-recently-used eviction.
pub(crate) type LodChunkCache = ChunkCache<LodChunkKey, PreparedLodChunk>;

/// Prepares one terrain LOD node, reusing the worker cache.
pub(crate) fn prepared_lod_node(
    assets: &AssetSource,
    cache: &mut LodChunkCache,
    worldspace: FormId,
    worldspace_name: &str,
    node: LodNodeKey,
) -> Arc<PreparedLodChunk> {
    let key = LodChunkKey { worldspace, node };

    if let Some(cached) = cache.get(key) {
        return cached;
    }

    let path = lod_model_path(worldspace_name, node);
    let prepared = Arc::new(load_lod_model(assets, node, &path));
    cache.insert(key, Arc::clone(&prepared));

    prepared
}

/// Loads one retail LOD NIF and converts its terrain shape to a mesh.
fn load_lod_model(assets: &AssetSource, node: LodNodeKey, model_path: &str) -> PreparedLodChunk {
    let empty = |diffuse, normal| PreparedLodChunk {
        node,
        mesh: None,
        diffuse,
        normal,
    };
    let Some(lod_scene) = LodScene::load(assets, model_path, "terrain") else {
        return empty(None, None);
    };
    let nif = lod_scene.nif;
    let scene = lod_scene.scene;
    let Some(mesh) = terrain_shape(&scene) else {
        tracing::warn!(model = model_path, "terrain lod nif has no terrain shape");

        return empty(None, None);
    };
    let textures = mesh.material.textures.as_ref();
    let diffuse_path = textures
        .and_then(|set| set.paths.first())
        .filter(|path| !path.is_empty());
    let normal_path = textures
        .and_then(|set| set.paths.get(1))
        .filter(|path| !path.is_empty());
    let diffuse = load_texture(assets, diffuse_path, false, model_path);
    let normal = load_texture(assets, normal_path, true, model_path);
    let Some(mesh) = build_lod_mesh(&nif, mesh) else {
        return empty(diffuse, normal);
    };

    PreparedLodChunk {
        node,
        mesh: Some(mesh),
        diffuse,
        normal,
    }
}

/// Selects the terrain shape from one LOD scene.
///
/// Some LOD files contain an additional unshaded child shape; the terrain
/// shape is the one that carries the distant-land textures.
fn terrain_shape(scene: &Scene) -> Option<&openfnv_formats_nif::Mesh> {
    scene
        .meshes
        .iter()
        .find(|mesh| {
            mesh.material
                .textures
                .as_ref()
                .and_then(|set| set.paths.first())
                .is_some_and(|path| !path.is_empty())
        })
        .or_else(|| scene.meshes.first())
}

/// Reads one LOD texture through the archives and decodes it for the GPU.
fn load_texture(
    assets: &AssetSource,
    path: Option<&String>,
    linear: bool,
    model_path: &str,
) -> Option<Image> {
    let path = path?;
    let bytes = assets.read_archive_path(path)?;
    let dds = Dds::from_shared_bytes(bytes).ok()?;
    let image = if linear {
        image_from_dds_linear(&dds)
    } else {
        image_from_dds(&dds)
    };

    if image.is_none() {
        tracing::warn!(
            model = model_path,
            texture = path,
            "terrain lod texture unsupported"
        );
    }

    image
}

/// Builds world-space positions for one LOD terrain mesh.
fn lod_positions(mesh: &openfnv_formats_nif::Mesh) -> Vec<Vec3> {
    mesh.geometry
        .positions
        .iter()
        .map(|position| {
            let world = mesh.world.transform_point(*position);

            to_bevy(world)
        })
        .collect()
}

/// Builds the Bevy mesh with world-space positions and morph heights.
fn build_lod_mesh(nif: &Nif, mesh: &openfnv_formats_nif::Mesh) -> Option<Mesh> {
    let geometry = &mesh.geometry;

    if geometry.positions.is_empty() || geometry.indices.is_empty() {
        return None;
    }

    let vertex_count = geometry.positions.len();
    let morph_heights = morph_heights(nif, mesh);
    let positions = lod_positions(mesh);
    let morphs = positions
        .iter()
        .enumerate()
        .map(|(index, position)| {
            morph_heights
                .as_ref()
                .and_then(|heights| heights.get(index).copied())
                .map_or(position.y, |height| {
                    let local = geometry.positions[index];
                    let world = mesh
                        .world
                        .transform_point(Position::new(local.x, local.y, height));

                    world.z
                })
        })
        .collect::<Vec<_>>();
    let uvs = (0..vertex_count)
        .map(|index| {
            geometry
                .uvs
                .get(index)
                .map_or(Vec2::ZERO, |uv| Vec2::new(uv.x, uv.y))
        })
        .collect::<Vec<_>>();
    let mut bevy_mesh = crate::scene::assets::triangle_mesh_shell();
    insert_vec3_attribute(&mut bevy_mesh, Mesh::ATTRIBUTE_POSITION, &positions);
    insert_vec2_attribute(&mut bevy_mesh, Mesh::ATTRIBUTE_UV_0, &uvs);
    bevy_mesh.insert_attribute(ATTRIBUTE_MORPH_HEIGHT, morphs);
    bevy_mesh.insert_indices(Indices::U32(geometry.indices.clone()));

    Some(bevy_mesh)
}

/// Reads the per-vertex morph heights from the geometry's additional data.
fn morph_heights(nif: &Nif, mesh: &openfnv_formats_nif::Mesh) -> Option<Vec<f32>> {
    let block_index = mesh.geometry.additional_data?;
    let block = *nif.blocks().get(block_index as usize)?;
    let geometry = nif.parse_additional_geometry(block).ok().flatten()?;
    let heights = geometry.channels.first()?.floats()?;

    (heights.len() == mesh.geometry.positions.len()).then_some(heights)
}
