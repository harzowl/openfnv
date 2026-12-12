//! Generated terrain LOD meshes and their XDG cache.

mod generate;
mod spawn;
mod stream;

pub(crate) use spawn::spawn_generated;
pub(super) use stream::{TerrainLodGeneration, prefetch_terrain_lod};

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use openfnv_engine::{AssetConversion, TerrainExtension, TerrainMaterial, TerrainParams};
use openfnv_formats::asset::AssetSource;
use serde::{Deserialize, Serialize};

use super::CellOutput;
use super::assets::AssetWorld;

use generate::{BlockInput, generate_block};

/// Cache file magic.
const MAGIC: &[u8; 8] = b"OFNVTLOD";

/// Cache format version.
const FORMAT_VERSION: u32 = 1;

/// Mesh generator version.
const GENERATOR_VERSION: u32 = 6;

/// Header length: magic, format version, generator version.
const HEADER_LEN: usize = 16;

/// One coarse terrain block.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TerrainBlock {
    /// Lowercase worldspace name.
    pub(super) world: String,

    /// Cells per side.
    pub(super) level: i32,

    /// South-west cell.
    pub(super) base: (i32, i32),
}

/// One generated terrain block mesh.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct CachedTerrain {
    /// NIF-space positions relative to the block origin.
    pub(super) positions: Vec<[f32; 3]>,

    /// NIF-space normals.
    pub(super) normals: Vec<[f32; 3]>,

    /// Tiled landscape UVs.
    pub(super) uvs: Vec<[f32; 2]>,

    /// Vertex colours.
    pub(super) colors: Vec<[f32; 4]>,

    /// Triangle indices.
    pub(super) indices: Vec<u32>,

    /// Base landscape texture path, when one could be resolved.
    pub(super) texture: Option<String>,

    /// Alpha landscape layer paths, in weight-map channel order.
    pub(super) layers: Vec<String>,

    /// Layer weights 0 to 3 in RGBA, one texel per 128 units.
    pub(super) weights_low: Vec<u8>,

    /// Layer weights 4 and 5 in RG and BA, one texel per 128 units.
    pub(super) weights_high: Vec<u8>,

    /// Weight-map samples along one side.
    pub(super) weight_side: u32,

    /// Bits for the supplied alpha layers.
    pub(super) layer_mask: u32,
}

/// Whether the terrain LOD cache needed for the initial view is ready.
#[derive(Debug, Default, Resource)]
pub struct TerrainLodReady {
    /// The initial terrain LOD blocks are cached.
    pub ready: bool,
}

/// Background loads of cached terrain blocks.
///
/// A block is read and decoded off the main thread, then taken by the LOD
/// spawner. A request whose block is not ready waits a frame instead of
/// blocking the frame on disk.
#[derive(Resource, Default)]
pub(crate) struct TerrainBlockPrefetch {
    tasks: HashMap<TerrainBlock, Task<Option<CachedTerrain>>>,
    ready: HashMap<TerrainBlock, CachedTerrain>,
}

/// Resources shared by one LOD spawn.
pub(crate) struct SpawnResources<'a, 'w> {
    /// Asset source for shipped NIFs.
    pub(crate) source: &'a AssetSource,

    /// Spawned output.
    pub(crate) output: &'a mut CellOutput<'w>,

    /// Meshes and materials.
    pub(crate) assets: &'a mut AssetWorld<'w>,

    /// Generated terrain cache.
    pub(crate) cache: &'a mut TerrainLodCache,

    /// Background cached-block loads.
    pub(crate) prefetch: &'a mut TerrainBlockPrefetch,
}

impl TerrainBlockPrefetch {
    /// Starts loading one block if it is not already loaded or in flight.
    pub(crate) fn request(&mut self, cache: &TerrainLodCache, block: &TerrainBlock) {
        if self.ready.contains_key(block) || self.tasks.contains_key(block) {
            return;
        }

        let cache = cache.clone();
        let key = block.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move { cache.load_block(&key) });

        self.tasks.insert(block.clone(), task);
    }

    /// Moves finished loads into the ready map.
    pub(crate) fn poll(&mut self) {
        let mut finished = Vec::new();

        for (block, task) in &mut self.tasks {
            if let Some(result) = block_on(poll_once(task)) {
                finished.push((block.clone(), result));
            }
        }

        for (block, result) in finished {
            self.tasks.remove(&block);

            if let Some(cached) = result {
                self.ready.insert(block, cached);
            }
        }
    }

    /// Returns whether one block is ready to spawn.
    pub(crate) fn is_ready(&self, block: &TerrainBlock) -> bool {
        self.ready.contains_key(block)
    }

    /// Takes one ready block.
    pub(crate) fn take(&mut self, block: &TerrainBlock) -> Option<CachedTerrain> {
        self.ready.remove(block)
    }
}

/// Generated terrain LOD cache and its materials.
#[derive(Resource, Default, Clone)]
pub struct TerrainLodCache {
    /// Cache root.
    root: PathBuf,

    /// Plugin-set hash used in the cache key.
    plugin_hash: String,

    /// Terrain materials keyed by block.
    materials: std::collections::HashMap<String, Handle<TerrainMaterial>>,
}

impl TerrainLodCache {
    /// Builds a cache under one root for a plugin set.
    #[must_use]
    pub fn new(root: PathBuf, plugin_hash: String) -> Self {
        Self {
            root,
            plugin_hash,
            materials: std::collections::HashMap::new(),
        }
    }

    /// Returns the cache root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the stable key for one block.
    #[must_use]
    pub(crate) fn block_key(block: &TerrainBlock) -> String {
        format!(
            "terrain/{}/level{}/x{}.y{}",
            sanitize(&block.world),
            block.level,
            block.base.0,
            block.base.1
        )
    }

    /// Returns whether a generated block is cached.
    #[must_use]
    pub(crate) fn has_block(&self, block: &TerrainBlock) -> bool {
        let Ok(mut file) = fs::File::open(self.block_path(block)) else {
            return false;
        };
        let mut header = [0u8; HEADER_LEN];

        file.read_exact(&mut header).is_ok() && header_ok(&header)
    }

    /// Loads a generated block from the cache.
    #[must_use]
    pub(crate) fn load_block(&self, block: &TerrainBlock) -> Option<CachedTerrain> {
        let bytes = fs::read(self.block_path(block)).ok()?;

        decode(&bytes)
    }

    /// Writes a generated block to the cache.
    pub(crate) fn store_block(
        &self,
        block: &TerrainBlock,
        mesh: &CachedTerrain,
    ) -> std::io::Result<()> {
        let path = self.block_path(block);
        let parent = path.parent().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "cache path has no parent")
        })?;
        fs::create_dir_all(parent)?;

        let bytes = encode(mesh)?;
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, bytes)?;
        fs::rename(temporary, path)
    }

    /// Returns a blended terrain material for one block.
    pub(crate) fn terrain_material(
        &mut self,
        key: &str,
        cached: &CachedTerrain,
        source: &openfnv_formats::asset::AssetSource,
        conversion: &mut AssetConversion,
        assets: &mut AssetWorld,
    ) -> Handle<TerrainMaterial> {
        if let Some(handle) = self.materials.get(key) {
            return handle.clone();
        }

        let base_texture = cached
            .texture
            .as_deref()
            .and_then(|path| conversion.texture(path, source, &mut assets.images));
        let layer_images: Vec<Option<Handle<Image>>> = cached
            .layers
            .iter()
            .map(|path| conversion.texture(path, source, &mut assets.images))
            .collect();
        let side = cached.weight_side;
        let weights_low = assets.images.add(weight_image(&cached.weights_low, side));
        let weights_high = assets.images.add(weight_image(&cached.weights_high, side));
        let mut layer_mask = 0u32;

        for (slot, image) in layer_images.iter().enumerate() {
            if image.is_some() {
                layer_mask |= 1 << slot;
            }
        }

        let extension = TerrainExtension {
            layer0: layer_images.first().cloned().flatten(),
            layer1: layer_images.get(1).cloned().flatten(),
            layer2: layer_images.get(2).cloned().flatten(),
            layer3: layer_images.get(3).cloned().flatten(),
            layer4: layer_images.get(4).cloned().flatten(),
            layer5: layer_images.get(5).cloned().flatten(),
            weights_low: Some(weights_low),
            weights_high: Some(weights_high),
            params: TerrainParams {
                layer_mask: cached.layer_mask & layer_mask,
                weight_span: side.saturating_sub(1) as f32,
                weight_samples: side as f32,
                padding: 0.0,
            },
        };
        let handle = assets.terrain_materials.add(TerrainMaterial {
            base: StandardMaterial {
                base_color_texture: base_texture,
                metallic: 0.0,
                perceptual_roughness: 1.0,
                ..default()
            },
            extension,
        });

        self.materials.insert(key.to_string(), handle.clone());

        handle
    }

    /// Returns the cache path for one block.
    fn block_path(&self, block: &TerrainBlock) -> PathBuf {
        self.root
            .join("terrain")
            .join(sanitize(&self.plugin_hash))
            .join(sanitize(&block.world))
            .join("v1")
            .join(format!("level{}", block.level))
            .join(format!("x{}.y{}.lod", block.base.0, block.base.1))
    }
}

/// Generates one block and writes it to the cache.
pub(super) fn generate_and_store(
    cache: &TerrainLodCache,
    block: &TerrainBlock,
    input: &BlockInput<'_>,
) -> bool {
    let Some(mesh) = generate_block(input) else {
        return false;
    };

    cache.store_block(block, &mesh).is_ok()
}

/// Encodes one cache entry.
fn encode(mesh: &CachedTerrain) -> std::io::Result<Vec<u8>> {
    let body = rmp_serde::to_vec_named(mesh)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let mut bytes = Vec::with_capacity(HEADER_LEN + body.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&GENERATOR_VERSION.to_le_bytes());
    bytes.extend_from_slice(&body);

    Ok(bytes)
}

/// Decodes one cache entry.
fn decode(bytes: &[u8]) -> Option<CachedTerrain> {
    if !header_ok(bytes) {
        return None;
    }

    rmp_serde::from_slice(&bytes[HEADER_LEN..]).ok()
}

/// Returns whether a cache header matches this build.
fn header_ok(bytes: &[u8]) -> bool {
    if bytes.len() < HEADER_LEN || &bytes[..8] != MAGIC {
        return false;
    }

    let format = u32::from_le_bytes(bytes[8..12].try_into().unwrap_or([0; 4]));
    let generator = u32::from_le_bytes(bytes[12..16].try_into().unwrap_or([0; 4]));

    format == FORMAT_VERSION && generator == GENERATOR_VERSION
}

/// Builds one square weight image.
fn weight_image(data: &[u8], side: u32) -> Image {
    Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data.to_vec(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

/// Keeps a plugin or world name safe for one path component.
fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '_' | '-') {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_root() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());

        std::env::temp_dir().join(format!(
            "openfnv-terrain-lod-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn block_cache_round_trips() {
        let root = temporary_root();
        let cache = TerrainLodCache::new(root.clone(), "abc123".into());
        let block = TerrainBlock {
            world: "wastelandnv".into(),
            level: 4,
            base: (-16, 8),
        };
        let mesh = CachedTerrain {
            positions: vec![[1.0, 2.0, 3.0]],
            normals: vec![[0.0, 1.0, 0.0]],
            uvs: vec![[0.0, 0.0]],
            colors: vec![[1.0, 1.0, 1.0, 1.0]],
            indices: vec![0],
            texture: Some("textures\\landscape\\test.dds".into()),
            layers: Vec::new(),
            weights_low: vec![0; 4],
            weights_high: vec![0; 4],
            weight_side: 1,
            layer_mask: 0,
        };

        assert!(!cache.has_block(&block));
        cache.store_block(&block, &mesh).expect("store");
        assert!(cache.has_block(&block));

        let loaded = cache.load_block(&block).expect("load");
        assert_eq!(loaded.positions, mesh.positions);
        assert_eq!(loaded.texture, mesh.texture);

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn corrupt_entries_are_rejected() {
        assert!(decode(b"not a cache").is_none());

        let mut bytes = Vec::new();
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&(FORMAT_VERSION + 1).to_le_bytes());
        bytes.extend_from_slice(&GENERATOR_VERSION.to_le_bytes());
        assert!(decode(&bytes).is_none());
    }
}
