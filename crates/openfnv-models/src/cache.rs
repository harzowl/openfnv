//! Shared bounded cache of parsed NIF models for render and collision workers.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use openfnv_assets::AssetSource;
use openfnv_formats_nif::{Nif, Scene};

use crate::collision::shapes::{LocalColliders, colliders_from_nif};

/// Maximum parsed models retained by one shared model cache.
const MAX_CACHED_MODELS: usize = 256;

/// Parsed scene and collision geometry for one model path.
pub struct Model {
    /// Render scene built from the NIF roots, or `None` when scene building failed.
    scene: Option<Scene>,

    /// Collision shapes in NIF space, or `None` when collision parsing failed.
    colliders: Option<LocalColliders>,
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
}

impl ModelCache {
    /// Returns the parsed model, loading and caching it on the first request.
    ///
    /// Failed archive reads and failed NIF parses are cached as misses so
    /// repeated cell rebuilds do not reopen the archive for the same path.
    #[must_use]
    pub fn model(&self, assets: &AssetSource, path: &str) -> Option<Arc<Model>> {
        if let Some(hit) = self.cached(path) {
            return hit;
        }

        let loaded = load_model(assets, path);
        let mut state = self.lock();

        if let Some(existing) = state.models.get(path) {
            return existing.clone();
        }

        state.models.insert(path.to_string(), loaded.clone());
        state.order.retain(|entry| entry != path);
        state.order.push_back(path.to_string());

        while state.models.len() > MAX_CACHED_MODELS {
            let Some(oldest) = state.order.pop_front() else {
                break;
            };
            state.models.remove(&oldest);
        }

        loaded
    }

    /// Returns a cached entry including a cached miss.
    fn cached(&self, path: &str) -> Option<Option<Arc<Model>>> {
        self.lock().models.get(path).cloned()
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
    let colliders = colliders_from_nif(&nif);

    Some(Arc::new(Model { scene, colliders }))
}
