//! Shared bounded cache of parsed NIF models for render and collision workers.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use std::sync::Condvar;

use openfnv_assets::AssetSource;
use openfnv_core::TransformMatrix;
use openfnv_formats_nif::{Nif, Scene, SceneNode};

use crate::ChunkCacheMetrics;
use crate::collision::shapes::LocalColliders;

/// Maximum parsed models retained by one shared model cache.
const MAX_CACHED_MODELS: usize = 256;

/// Bounds, residency and lookup counters shared by bounded caches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Entries currently retained, including cached misses.
    pub entries: usize,

    /// Configured maximum retained entries.
    pub max_entries: usize,

    /// Lookups served from the cache.
    pub hits: u64,

    /// Lookups that loaded or recorded a miss.
    pub misses: u64,

    /// Entries evicted to stay within the bound.
    pub evictions: u64,
}

/// Count of lookups that shared another caller's in-flight load.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoalescedLoads {
    /// Lookups that waited for another caller's load.
    count: u64,
}

impl CoalescedLoads {
    /// Builds a coalesced-load count from its counter.
    #[must_use]
    pub const fn new(count: u64) -> Self {
        Self { count }
    }

    /// Returns the number of coalesced lookups.
    #[must_use]
    pub const fn count(self) -> u64 {
        self.count
    }
}

/// Snapshot of the shared parsed-model cache bounds and counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModelCacheMetrics {
    /// Shared cache bounds, residency and lookup counters.
    pub stats: CacheStats,

    /// Lookups that waited for another caller's in-flight load.
    pub coalesced: CoalescedLoads,
}

/// Parsed scene and collision geometry for one model path.
pub struct Model {
    /// Render scene built from the NIF roots, or `None` when scene building failed.
    scene: Option<Scene>,

    /// Collision shapes in NIF space, or `None` when collision parsing failed.
    colliders: Option<LocalColliders>,

    /// World matrices of named scene nodes, such as skeleton bones.
    nodes: HashMap<String, TransformMatrix>,

    /// Scene-node hierarchy rooted at the NIF footer roots.
    hierarchy: Vec<SceneNode>,
}

impl Model {
    /// Returns the flattened render scene when the NIF could be traversed.
    #[must_use]
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    /// Returns the model's local collision shapes when collision parsing succeeded.
    #[must_use]
    pub fn colliders(&self) -> Option<&LocalColliders> {
        self.colliders.as_ref()
    }

    /// Returns one named scene node's model-space matrix.
    #[must_use]
    pub fn node_matrix(&self, name: &str) -> Option<&TransformMatrix> {
        self.nodes.get(name)
    }

    /// Returns the model's scene-node hierarchy.
    #[must_use]
    pub fn hierarchy(&self) -> &[SceneNode] {
        &self.hierarchy
    }

    /// Returns all named bind node matrices.
    #[must_use]
    pub fn bind_nodes(&self) -> &HashMap<String, TransformMatrix> {
        &self.nodes
    }
}

/// Thread-safe bounded cache of parsed models shared by streaming workers.
#[derive(Default)]
pub struct ModelCache {
    /// Model entries and their insertion order, protected for worker threads.
    state: Mutex<ModelCacheState>,
}

/// Cached model results and their least-recently-inserted eviction order.
#[derive(Default)]
struct ModelCacheState {
    /// Model path to parsed result; failed parses are cached as `None`.
    models: HashMap<String, Option<Arc<Model>>>,

    /// Insertion order used to evict the oldest entry first.
    order: VecDeque<String>,

    /// Lookups served from the cache.
    hits: u64,

    /// Lookups that loaded a model or recorded a cached miss.
    misses: u64,

    /// Oldest entries evicted to stay within the bound.
    evictions: u64,

    /// Lookups that waited for another caller's in-flight load.
    coalesced: u64,

    /// In-flight loads keyed by model path.
    loading: HashMap<String, Arc<ModelFlight>>,
}

/// One in-flight model load shared by concurrent callers for the same path.
#[derive(Default)]
struct ModelFlight {
    /// Completed result; outer `None` means not ready, inner `None` a miss.
    result: Mutex<Option<Option<Arc<Model>>>>,

    /// Wakes followers when the result is stored.
    ready: Condvar,
}

impl ModelFlight {
    /// Publishes the loaded model and wakes followers.
    fn complete(&self, value: &Option<Arc<Model>>) {
        let mut result = self
            .result
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *result = Some(value.clone());
        self.ready.notify_all();
    }

    /// Waits for the leader and returns the shared model result.
    fn wait(&self) -> Option<Arc<Model>> {
        let result = self
            .result
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let done = self
            .ready
            .wait_while(result, |value| value.is_none())
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        done.as_ref().and_then(Clone::clone)
    }
}

impl ModelCache {
    /// Returns the parsed model, loading and caching it on the first request.
    ///
    /// Failed archive reads and failed NIF parses are cached as misses so
    /// repeated cell rebuilds do not reopen the archive for the same path.
    /// Concurrent callers for one path share a single parse.
    #[must_use]
    pub fn model(&self, assets: &AssetSource, path: &str) -> Option<Arc<Model>> {
        enum Lookup {
            Hit(Option<Arc<Model>>),
            Follower(Arc<ModelFlight>),
            Leader(Arc<ModelFlight>),
        }

        let lookup = {
            let mut state = self.lock();

            if let Some(hit) = state.models.get(path).cloned() {
                state.hits = state.hits.saturating_add(1);

                Lookup::Hit(hit)
            } else if let Some(flight) = state.loading.get(path).cloned() {
                state.coalesced = state.coalesced.saturating_add(1);

                Lookup::Follower(flight)
            } else {
                let flight = Arc::new(ModelFlight::default());
                state.loading.insert(path.to_string(), Arc::clone(&flight));
                state.misses = state.misses.saturating_add(1);

                Lookup::Leader(flight)
            }
        };

        match lookup {
            Lookup::Hit(value) => value,
            Lookup::Follower(flight) => flight.wait(),
            Lookup::Leader(flight) => {
                let loaded = load_model(assets, path);
                let mut state = self.lock();

                if let Some(existing) = state.models.get(path).cloned() {
                    state.loading.remove(path);
                    flight.complete(&existing);

                    return existing;
                }

                state.models.insert(path.to_string(), loaded.clone());
                state.order.retain(|entry| entry != path);
                state.order.push_back(path.to_string());

                while state.models.len() > MAX_CACHED_MODELS {
                    let Some(oldest) = state.order.pop_front() else {
                        break;
                    };
                    state.models.remove(&oldest);
                    state.evictions = state.evictions.saturating_add(1);
                }

                state.loading.remove(path);
                flight.complete(&loaded);

                loaded
            }
        }
    }

    /// Returns the model-cache bounds, residency and hit counters.
    #[must_use]
    pub fn metrics(&self) -> ModelCacheMetrics {
        let state = self.lock();

        ModelCacheMetrics {
            stats: CacheStats {
                entries: state.models.len(),
                max_entries: MAX_CACHED_MODELS,
                hits: state.hits,
                misses: state.misses,
                evictions: state.evictions,
            },
            coalesced: CoalescedLoads::new(state.coalesced),
        }
    }

    /// Emits one trace event with chunk, asset and model cache residency counters.
    pub fn trace_window_cache_metrics(&self, assets: &AssetSource, chunks: ChunkCacheMetrics) {
        let assets = assets.cache_metrics();
        let models = self.metrics();
        let chunks = chunks.stats;
        let model_stats = models.stats;

        tracing::trace!(
            target: "openfnv_models",
            chunk_entries = chunks.entries,
            chunk_max_entries = chunks.max_entries,
            chunk_hits = chunks.hits,
            chunk_misses = chunks.misses,
            chunk_evictions = chunks.evictions,
            asset_entries = assets.entries,
            asset_bytes = assets.bytes,
            asset_max_entries = assets.max_entries,
            asset_max_bytes = assets.max_bytes,
            asset_hits = assets.hits,
            asset_misses = assets.misses,
            asset_evictions = assets.evictions,
            asset_coalesced = assets.coalesced,
            asset_missing = assets.missing,
            asset_read_errors = assets.read_errors,
            model_entries = model_stats.entries,
            model_max_entries = model_stats.max_entries,
            model_hits = model_stats.hits,
            model_misses = model_stats.misses,
            model_evictions = model_stats.evictions,
            model_coalesced = models.coalesced.count(),
            "cache residency"
        );
    }

    /// Locks the cache, recovering the state after a worker panic.
    fn lock(&self) -> MutexGuard<'_, ModelCacheState> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Reads and parses one model into its render and collision forms.
fn load_model(assets: &AssetSource, path: &str) -> Option<Arc<Model>> {
    let source = assets.read_model(path)?;
    let nif = Nif::from_shared_bytes(Arc::clone(&source)).ok()?;
    let scene = nif.build_scene().ok();
    let colliders = LocalColliders::from_nif(&nif);
    let hierarchy = nif.scene_nodes().unwrap_or_default();
    let nodes = if hierarchy.is_empty() {
        nif.named_node_world_matrices().unwrap_or_default()
    } else {
        hierarchy
            .iter()
            .filter_map(|node| node.name.as_ref().map(|name| (name.clone(), node.world)))
            .fold(HashMap::new(), |mut map, (name, world)| {
                map.entry(name).or_insert(world);

                map
            })
    };

    Some(Arc::new(Model {
        scene,
        colliders,
        nodes,
        hierarchy,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_empty_bounded_metrics() {
        let metrics = ModelCache::default().metrics();

        assert_eq!(metrics.stats.entries, 0);
        assert_eq!(metrics.stats.max_entries, MAX_CACHED_MODELS);
        assert_eq!(metrics.stats.hits, 0);
        assert_eq!(metrics.stats.misses, 0);
        assert_eq!(metrics.stats.evictions, 0);
        assert_eq!(metrics.coalesced.count(), 0);
    }
}
