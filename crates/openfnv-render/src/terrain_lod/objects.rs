//! Retail distant-object blocks: merged level-4 building and landmark meshes.

use std::sync::Arc;

use bevy::image::Image;
use bevy::mesh::Mesh;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_settings::Lod;

use crate::Vertex;
use crate::material::RenderMaterial;
use crate::material::world::WorldMaterial;
use crate::scene::assets::{image_from_dds, material_from_scene, mesh_from_vertices};
use crate::scene::worker::ChunkCache;
use crate::scene::world::SceneMesh;
use crate::state::{AlphaTest, Compare};

use super::model::load_lod_scene;
use super::settings::{DlodSettings, object_block_model_path};
use super::tree::{LodNodeKey, nodes_at};

/// Shader flag 2 bit 2 marking a distant-object LOD building material.
const LOD_BUILDING_FLAG2: u32 = 0x4;

/// Retail alpha test threshold for distant-object building atlases.
const LOD_BUILDING_ALPHA_THRESHOLD: u8 = 128;

/// One selected distant-object block for the current view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ObjectBlockRequest {
    /// South-west cell and level of the block.
    pub(crate) node: LodNodeKey,

    /// Whether the far "high" model is selected past `fBlockLoadDistanceLow`.
    pub(crate) high: bool,
}

/// Selects the distant-object blocks the retail terrain manager keeps.
///
/// Blocks are returned nearest-first so the worker prepares and the stream
/// spawns the visible surroundings before distant horizon blocks. Ties keep the
/// quadtree traversal order.
#[must_use]
pub(crate) fn select_object_blocks(
    settings: &DlodSettings,
    lod: &Lod,
    x: f32,
    y: f32,
) -> Vec<ObjectBlockRequest> {
    if settings.block_level == 0 || !lod.use_distant_object_blocks || !lod.display_lod_buildings {
        return Vec::new();
    }

    let mut selected: Vec<(f32, ObjectBlockRequest)> = nodes_at(settings, settings.block_level)
        .into_iter()
        .filter_map(|node| {
            let distance = node.distance(x, y);

            (distance < lod.block_load_distance).then_some((
                distance,
                ObjectBlockRequest {
                    node,
                    high: distance >= lod.block_load_distance_low,
                },
            ))
        })
        .collect();

    selected.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then_with(|| left.1.node.cmp(&right.1.node))
    });

    selected.into_iter().map(|(_, request)| request).collect()
}

/// Cache key combining the owning worldspace and one distant-object block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ObjectBlockKey {
    /// Worldspace root FormID.
    pub(crate) worldspace: FormId,

    /// South-west cell and level of the block.
    pub(crate) node: LodNodeKey,

    /// Whether this is the far "high" model.
    pub(crate) high: bool,
}

/// One prepared segment of a distant-object block.
pub(crate) struct PreparedObjectSegment {
    /// Cell whose loaded statics replace this segment, or `None` for an
    /// unsegmented mesh.
    pub(crate) cell: Option<(i32, i32)>,

    /// Bevy mesh for this segment's triangles.
    pub(crate) mesh: Mesh,
}

/// One prepared distant-object block ready for the main thread.
pub(crate) struct PreparedObjectBlock {
    /// Stable block identity.
    pub(crate) key: ObjectBlockKey,

    /// Prepared geometry segments.
    pub(crate) segments: Vec<PreparedObjectSegment>,

    /// Shared material for every segment of the block.
    pub(crate) material: Option<WorldMaterial>,

    /// Shared building-atlas texture for the block.
    pub(crate) image: Option<Image>,
}

impl PreparedObjectBlock {
    /// Returns whether the block produced no drawable geometry.
    pub(crate) fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
}

/// Cached prepared object blocks with least-recently-used eviction.
pub(crate) type ObjectBlockCache = ChunkCache<ObjectBlockKey, PreparedObjectBlock>;

/// Prepares one distant-object block, reusing the worker cache.
pub(crate) fn prepared_object_block(
    assets: &AssetSource,
    cache: &mut ObjectBlockCache,
    worldspace: FormId,
    worldspace_name: &str,
    request: ObjectBlockRequest,
) -> Arc<PreparedObjectBlock> {
    let key = ObjectBlockKey {
        worldspace,
        node: request.node,
        high: request.high,
    };

    if let Some(cached) = cache.get(key) {
        return cached;
    }

    let path = object_block_model_path(worldspace_name, request.node, request.high);
    let prepared = Arc::new(load_object_block(assets, key, &path));
    cache.insert(key, Arc::clone(&prepared));

    prepared
}

/// Returns an empty block carrying only its cache key.
fn empty_object_block(key: ObjectBlockKey) -> PreparedObjectBlock {
    PreparedObjectBlock {
        key,
        segments: Vec::new(),
        material: None,
        image: None,
    }
}

/// Loads one distant-object block NIF and splits it into cell segments.
fn load_object_block(
    assets: &AssetSource,
    key: ObjectBlockKey,
    model_path: &str,
) -> PreparedObjectBlock {
    let Some((_nif, scene)) = load_lod_scene(assets, model_path, "object") else {
        return empty_object_block(key);
    };
    let mesh = scene
        .meshes
        .iter()
        .find(|mesh| !mesh.geometry.indices.is_empty());

    let Some(mesh) = mesh else {
        tracing::warn!(model = model_path, "object lod nif has no geometry");

        return empty_object_block(key);
    };
    let segments = object_segments(mesh, key);

    if segments.is_empty() {
        return empty_object_block(key);
    }

    let (material, image) = object_material(assets, mesh, model_path);

    PreparedObjectBlock {
        key,
        segments,
        material: Some(material),
        image,
    }
}

/// Splits one segmented shape into prepared cell meshes.
fn object_segments(
    mesh: &openfnv_formats_nif::Mesh,
    key: ObjectBlockKey,
) -> Vec<PreparedObjectSegment> {
    let vertices = Vertex::from_mesh(mesh);

    if vertices.is_empty() {
        return Vec::new();
    }

    if mesh.segments.is_empty() {
        return prepare_segment(&vertices, &mesh.geometry.indices, None)
            .into_iter()
            .collect();
    }

    let mut segments = Vec::new();

    for (index, source) in mesh.segments.iter().enumerate() {
        let Some(start) = (source.first_triangle as usize).checked_mul(3) else {
            continue;
        };
        let Some(len) = (source.triangles as usize).checked_mul(3) else {
            continue;
        };
        let Some(end) = start.checked_add(len) else {
            continue;
        };
        let Some(indices) = mesh.geometry.indices.get(start..end) else {
            continue;
        };
        let cell = Some(segment_cell(key.node, index));

        if let Some(segment) = prepare_segment(&vertices, indices, cell) {
            segments.push(segment);
        }
    }

    segments
}

/// Maps one block segment index to the cell it covers.
fn segment_cell(node: LodNodeKey, index: usize) -> (i32, i32) {
    let index = index as i32;

    (i32::from(node.x) + index / 4, i32::from(node.y) + index % 4)
}

/// Builds the block's shared material and atlas image.
fn object_material(
    assets: &AssetSource,
    mesh: &openfnv_formats_nif::Mesh,
    model_path: &str,
) -> (WorldMaterial, Option<Image>) {
    let mut render_material = RenderMaterial::from_nif(&mesh.material);
    let lod_building = mesh
        .material
        .shader
        .as_ref()
        .is_some_and(|shader| shader.second_shader_flags & LOD_BUILDING_FLAG2 != 0);

    if lod_building && render_material.state.alpha_test.is_none() {
        render_material.state.alpha_test = Some(AlphaTest {
            function: Compare::Greater,
            threshold: LOD_BUILDING_ALPHA_THRESHOLD,
        });
    }

    let texture_path = render_material
        .textures
        .iter()
        .find(|path| !path.is_empty())
        .cloned();
    let image = texture_path
        .as_deref()
        .and_then(|path| load_object_texture(assets, path, model_path));
    let scene_mesh = SceneMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        material: render_material,
        texture: image.as_ref().map(|_| 0),
        terrain: None,
    };
    let material = material_from_scene(&scene_mesh, &[]);

    (material, image)
}

/// Compacts one segment's vertices and builds its Bevy mesh.
fn prepare_segment(
    vertices: &[Vertex],
    indices: &[u32],
    cell: Option<(i32, i32)>,
) -> Option<PreparedObjectSegment> {
    if indices.is_empty() {
        return None;
    }

    let mut remap = vec![u32::MAX; vertices.len()];
    let mut used = Vec::new();
    let mut local_indices = Vec::with_capacity(indices.len());

    for &index in indices {
        let source = *vertices.get(index as usize)?;
        let slot = *remap.get(index as usize)?;
        let local = if slot == u32::MAX {
            let local = u32::try_from(used.len()).ok()?;
            used.push(source);
            remap[index as usize] = local;

            local
        } else {
            slot
        };
        local_indices.push(local);
    }

    let mesh = mesh_from_vertices(&used, &local_indices, |color| color)?;

    Some(PreparedObjectSegment { cell, mesh })
}

/// Reads one building-atlas texture through the archives.
fn load_object_texture(assets: &AssetSource, path: &str, model_path: &str) -> Option<Image> {
    let Some(bytes) = assets.read_archive_path(path) else {
        tracing::warn!(
            model = model_path,
            texture = path,
            "object lod texture missing"
        );

        return None;
    };
    let dds = match Dds::from_shared_bytes(bytes) {
        Ok(dds) => dds,
        Err(error) => {
            tracing::warn!(
                model = model_path,
                texture = path,
                %error,
                "object lod texture invalid"
            );

            return None;
        }
    };

    image_from_dds(&dds)
}
