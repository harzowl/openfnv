//! Background scene preparation.
//!
//! NIF parsing, DDS decoding, mesh conversion and material preparation run on
//! one named job worker. Prepared chunks are cached by cell or persistent
//! reference so a window change reuses unchanged cells. The main thread only
//! applies prepared assets and spawns entities under its per-frame budget.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, PoisonError, RwLock};

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{
    ByteRgba, CancelToken, JobOutcome, JobPolicy, KeyedService, WindowError, WindowKey,
};
use openfnv_models::{ChunkCacheMetrics, ModelCache};
use openfnv_world::World;

use crate::GameAssets;
use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::assets::{image_from_dds, material_from_scene, mesh_from_scene};
use crate::scene::chunk::{
    ChunkKey, ChunkSnapshot, SceneChunk, build_chunk_snapshot, snapshot_window,
};
use crate::scene::fade::ModelFade;

/// Maximum prepared chunks retained by one scene worker.
const MAX_CACHED_CHUNKS: usize = 512;

/// Prepared material inputs for one mesh before image upload.
#[derive(Clone)]
pub(crate) enum PreparedMaterial {
    /// A static or untextured world material.
    World {
        /// Material with no texture handle yet.
        material: Box<WorldMaterial>,

        /// Texture index into the prepared chunk image list.
        texture: Option<usize>,

        /// Solid fallback colour when a named texture does not resolve.
        fallback_color: Option<ByteRgba>,
    },

    /// A blended terrain material naming its layer image indices.
    Terrain {
        /// Image index in the prepared chunk image list for each layer.
        layers: Vec<Option<usize>>,
    },
}

/// One mesh prepared for the main thread.
#[derive(Clone)]
pub(crate) struct PreparedMesh {
    /// Bevy mesh data.
    pub mesh: Mesh,

    /// Material inputs resolved during chunk preparation.
    pub material: PreparedMaterial,

    /// Retail fade descriptor for placed models.
    pub fade: Option<ModelFade>,

    /// Owning reference FormID for a region-imposter mesh.
    pub imposter: Option<openfnv_core::FormId>,
}

/// One reusable scene chunk prepared off the main thread.
pub(crate) struct PreparedChunk {
    /// Stable key used to match chunks across windows.
    pub key: ChunkKey,

    /// Meshes in extraction order.
    pub meshes: VecDeque<PreparedMesh>,

    /// Decoded textures in first-use order.
    pub images: Vec<Option<Image>>,
}

/// One scene window prepared off the main thread.
pub(crate) struct SceneWindow {
    /// Prepared chunks in window order.
    pub chunks: Vec<Arc<PreparedChunk>>,
}

/// Shared world, archive and model handles passed to session workers.
pub(crate) struct SessionHandles {
    /// Shared runtime world.
    pub(crate) world: Arc<RwLock<World>>,

    /// Shared retail archives.
    pub(crate) assets: Arc<AssetSource>,

    /// Shared parsed-model cache.
    pub(crate) models: Arc<ModelCache>,
}

/// Background service started with the shared world, archive and model handles.
pub(crate) trait SessionWorker: Resource + Sized {
    /// Short service label used in startup logs.
    const LABEL: &'static str;

    /// Starts the worker with shared handles.
    fn start(handles: SessionHandles) -> std::io::Result<Self>;
}

/// Starts one session worker resource when the session and assets exist.
pub(crate) fn start_session_worker<S: SessionWorker>(
    mut commands: Commands,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
) {
    let (Some(host), Some(assets)) = (host, assets) else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let handles = SessionHandles {
        world: session.world_handle(),
        assets: assets.source_handle(),
        models: assets.model_cache_handle(),
    };

    match S::start(handles) {
        Ok(service) => {
            commands.insert_resource(service);
            tracing::info!(service = S::LABEL, "worker started");
        }
        Err(error) => tracing::error!(%error, service = S::LABEL, "worker failed to start"),
    }
}

/// Owns the scene worker and the latest window request state.
#[derive(Resource)]
pub(crate) struct SceneService {
    /// Shared keyed job state running the scene worker.
    service: KeyedService<SceneWindow, WindowError>,
}

impl SessionWorker for SceneService {
    const LABEL: &'static str = "scene";

    fn start(handles: SessionHandles) -> std::io::Result<Self> {
        let SessionHandles {
            world,
            assets,
            models,
        } = handles;

        Self::builder()
            .world(world)
            .assets(assets)
            .models(models)
            .build()
    }
}

#[bon::bon]
impl SceneService {
    /// Starts the worker with shared world, archive and model handles.
    #[builder]
    pub(crate) fn new(
        world: Arc<RwLock<World>>,
        assets: Arc<AssetSource>,
        models: Arc<ModelCache>,

        #[builder(default)] policy: JobPolicy,
    ) -> std::io::Result<Self> {
        let mut cache = ChunkCache::<ChunkKey, PreparedChunk>::default();
        let service = KeyedService::builder()
            .thread_name("openfnv-scene")
            .policy(policy)
            .worker(move |key: &WindowKey, cancel: &CancelToken| {
                let snapshots = {
                    let world = world.read().unwrap_or_else(PoisonError::into_inner);

                    snapshot_window(&world, key.cell, key.radius)
                };
                let Some(snapshots) = snapshots else {
                    return JobOutcome::Failed {
                        error: WindowError::MissingCell { cell: key.cell },
                    };
                };

                build_window(snapshots, &assets, &models, *key, &mut cache, cancel)
            })
            .build()?;

        Ok(Self { service })
    }
}

impl Deref for SceneService {
    type Target = KeyedService<SceneWindow, WindowError>;

    fn deref(&self) -> &Self::Target {
        &self.service
    }
}

impl DerefMut for SceneService {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.service
    }
}

/// Cached prepared chunks with their least-recently-used ordering.
pub(crate) struct ChunkCache<K, T> {
    /// Chunk key to prepared content.
    entries: HashMap<K, Arc<T>>,

    /// Usage order used to evict the oldest chunk first.
    order: VecDeque<K>,

    /// Chunk lookups served from the cache.
    hits: u64,

    /// Chunk lookups that prepared a chunk.
    misses: u64,

    /// Oldest chunks evicted to stay within the bound.
    evictions: u64,
}

impl<K, T> Default for ChunkCache<K, T> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }
}

impl<K: Copy + Eq + Hash, T> ChunkCache<K, T> {
    /// Returns a cached chunk and marks it most recently used.
    pub(crate) fn get(&mut self, key: K) -> Option<Arc<T>> {
        let value = self.entries.get(&key).cloned()?;
        self.hits = self.hits.saturating_add(1);
        self.order.retain(|entry| *entry != key);
        self.order.push_back(key);

        Some(value)
    }

    /// Stores a prepared chunk and evicts the oldest entries past the bound.
    pub(crate) fn insert(&mut self, key: K, chunk: Arc<T>) {
        self.misses = self.misses.saturating_add(1);
        self.entries.insert(key, chunk);
        self.order.retain(|entry| *entry != key);
        self.order.push_back(key);

        while self.entries.len() > MAX_CACHED_CHUNKS {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            self.entries.remove(&oldest);
            self.evictions = self.evictions.saturating_add(1);
        }
    }

    /// Returns the prepared-chunk cache bounds, residency and hit counters.
    pub(crate) fn metrics(&self) -> ChunkCacheMetrics {
        ChunkCacheMetrics {
            entries: self.entries.len(),
            max_entries: MAX_CACHED_CHUNKS,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }
}

/// Builds one complete window from reusable chunks, checking cancellation between units.
fn build_window(
    snapshots: Vec<ChunkSnapshot>,
    assets: &AssetSource,
    models: &ModelCache,
    key: WindowKey,
    cache: &mut ChunkCache<ChunkKey, PreparedChunk>,
    cancel: &CancelToken,
) -> JobOutcome<SceneWindow, WindowError> {
    let span = tracing::trace_span!(
        "build_world_scene",
        cell = key.cell.raw(),
        radius = key.radius,
        chunks = tracing::field::Empty,
        meshes = tracing::field::Empty,
        textures = tracing::field::Empty
    );
    let _enter = span.enter();
    let Some((chunks, meshes, textures)) =
        build_window_chunks(snapshots, assets, models, cache, cancel)
    else {
        return JobOutcome::Cancelled;
    };
    openfnv_models::trace_window_cache_metrics(assets, models, cache.metrics());
    tracing::info!(
        cell = key.cell.raw(),
        radius = key.radius,
        chunks = chunks.len(),
        meshes,
        textures,
        "scene prepared"
    );

    JobOutcome::Completed {
        value: SceneWindow { chunks },
    }
}

/// Collects and prepares every chunk of one window or stops on cancellation.
fn build_window_chunks(
    snapshots: Vec<ChunkSnapshot>,
    assets: &AssetSource,
    models: &ModelCache,
    cache: &mut ChunkCache<ChunkKey, PreparedChunk>,
    cancel: &CancelToken,
) -> Option<(Vec<Arc<PreparedChunk>>, usize, usize)> {
    let mut chunks = Vec::with_capacity(snapshots.len());
    let mut meshes = 0usize;
    let mut textures = 0usize;

    for snapshot in snapshots {
        if cancel.is_cancelled() {
            return None;
        }

        let prepared = prepared_chunk(assets, models, snapshot, cache, cancel)?;
        meshes += prepared.meshes.len();
        textures += prepared.images.len();
        chunks.push(prepared);
    }

    if cancel.is_cancelled() {
        return None;
    }

    Some((chunks, meshes, textures))
}

/// Returns one cached or newly prepared chunk, or `None` when cancelled.
fn prepared_chunk(
    assets: &AssetSource,
    models: &ModelCache,
    snapshot: ChunkSnapshot,
    cache: &mut ChunkCache<ChunkKey, PreparedChunk>,
    cancel: &CancelToken,
) -> Option<Arc<PreparedChunk>> {
    let key = snapshot.key;

    if let Some(cached) = cache.get(key) {
        return Some(cached);
    }

    let cancelled = || cancel.is_cancelled();
    let scene_chunk = build_chunk_snapshot(snapshot, assets, models, &cancelled)?;
    let prepared = Arc::new(prepare_chunk(scene_chunk, cancel)?);
    cache.insert(key, Arc::clone(&prepared));

    Some(prepared)
}

/// Converts one extracted chunk into Bevy assets, stopping on cancellation.
pub(crate) fn prepare_chunk(scene: SceneChunk, cancel: &CancelToken) -> Option<PreparedChunk> {
    let _span = tracing::trace_span!("prepare_scene_chunk").entered();
    let images = scene
        .textures
        .iter()
        .map(image_from_dds)
        .collect::<Vec<_>>();

    if cancel.is_cancelled() {
        return None;
    }

    let mut meshes = VecDeque::with_capacity(scene.meshes.len());

    for ((scene_mesh, fade), imposter) in
        scene.meshes.iter().zip(&scene.fades).zip(&scene.imposters)
    {
        if cancel.is_cancelled() {
            return None;
        }

        let Some(mesh) = mesh_from_scene(scene_mesh) else {
            continue;
        };

        let material = if let Some(terrain) = &scene_mesh.terrain {
            PreparedMaterial::Terrain {
                layers: terrain.layers.clone(),
            }
        } else {
            PreparedMaterial::World {
                material: Box::new(material_from_scene(scene_mesh, &[])),
                texture: scene_mesh.texture,
                fallback_color: scene_mesh
                    .material
                    .has_texture_path()
                    .then_some(scene_mesh.material.missing_texture_color),
            }
        };

        meshes.push_back(PreparedMesh {
            mesh,
            material,
            fade: *fade,
            imposter: *imposter,
        });
    }

    Some(PreparedChunk {
        key: scene.key,
        meshes,
        images,
    })
}

#[cfg(test)]
mod cache_tests {
    use openfnv_core::FormId;

    use super::*;

    /// Builds an empty prepared chunk for cache-only tests.
    fn empty_chunk(key: ChunkKey) -> Arc<PreparedChunk> {
        Arc::new(PreparedChunk {
            key,
            meshes: VecDeque::new(),
            images: Vec::new(),
        })
    }

    #[test]
    fn chunk_cache_reuses_and_bounds_prepared_chunks() {
        let mut cache = ChunkCache::<ChunkKey, PreparedChunk>::default();
        let first = ChunkKey::Cell {
            cell: FormId::from_raw(0x1000),
            terrain: 0,
        };
        let first_chunk = empty_chunk(first);

        cache.insert(first, Arc::clone(&first_chunk));

        let hit = cache.get(first).expect("cached chunk");
        assert!(Arc::ptr_eq(&hit, &first_chunk));

        for index in 0..MAX_CACHED_CHUNKS {
            let key = ChunkKey::Cell {
                cell: FormId::from_raw(0x2000 + index as u32),
                terrain: 0,
            };
            cache.insert(key, empty_chunk(key));
        }

        assert_eq!(cache.entries.len(), MAX_CACHED_CHUNKS);
        assert!(cache.get(first).is_none());

        let metrics = cache.metrics();
        assert_eq!(metrics.entries, MAX_CACHED_CHUNKS);
        assert_eq!(metrics.max_entries, MAX_CACHED_CHUNKS);
        assert_eq!(metrics.hits, 1);
        assert_eq!(metrics.misses, (MAX_CACHED_CHUNKS + 1) as u64);
        assert_eq!(metrics.evictions, 1);
    }
}
