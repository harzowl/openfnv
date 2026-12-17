//! Per-cell and per-reference collision extraction cache.

use std::collections::{HashMap, HashSet, VecDeque};

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_world::{CellHandle, World};

use super::StaticCollider;
use super::colliders_for_reference;
use crate::cache::ModelCache;

/// Maximum per-cell and per-reference collider chunks kept by one cache.
pub const MAX_CACHED_COLLIDER_CHUNKS: usize = 512;

/// Snapshot of the collider-chunk cache bounds and counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollisionCacheMetrics {
    /// Cached cell and reference chunks currently retained.
    pub entries: usize,

    /// Configured maximum retained chunks.
    pub max_entries: usize,

    /// Window chunk lookups served from the cache.
    pub hits: u64,

    /// Window chunk lookups that extracted colliders.
    pub misses: u64,

    /// Oldest chunks evicted to stay within the bound.
    pub evictions: u64,
}

/// Stable identity of one cached collider chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ColliderKey {
    /// References owned by one cell.
    Cell {
        /// FormID of the cell that owns the cached collider chunk.
        cell: FormId,
    },

    /// One persistent reference outside the loaded cell list.
    Reference {
        /// FormID of the cached persistent reference.
        reference: FormId,
    },
}

/// Per-cell collider extraction cache reused across window changes.
#[derive(Default)]
pub struct CollisionCache {
    /// Cached world-space colliders for one cell or persistent reference.
    chunks: HashMap<ColliderKey, Vec<StaticCollider>>,

    /// Least-recently-used order used to bound retained chunks.
    order: VecDeque<ColliderKey>,

    /// Window chunk lookups served from the cache.
    hits: u64,

    /// Window chunk lookups that extracted colliders.
    misses: u64,

    /// Oldest chunks evicted to stay within the bound.
    evictions: u64,
}

impl CollisionCache {
    /// Builds a window's colliders, extracting only cells not already cached.
    ///
    /// Returns `None` when cancellation was observed; unchanged cells keep
    /// their world-space shapes between window moves.
    pub fn colliders_in_window(
        &mut self,
        world: &World,
        center: CellHandle,
        radius: i32,
        assets: &AssetSource,
        models: &ModelCache,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Vec<StaticCollider>> {
        let context = CollectContext {
            world,
            assets,
            models,
            cancelled,
        };
        let cells = world.cells_around(center, radius);
        let mut in_cells = HashSet::new();
        let mut result = Vec::new();

        self.collect_cells(&context, &cells, &mut in_cells, &mut result)?;

        for reference_handle in world.references_in_window(center, radius) {
            if cancelled() {
                return None;
            }

            if in_cells.contains(&reference_handle) {
                continue;
            }

            let Some(reference) = world.reference(reference_handle) else {
                continue;
            };
            let form = world
                .form_data(reference.form())
                .map(openfnv_world::Form::id)?;
            let key = ColliderKey::Reference { reference: form };
            let colliders = self.chunk(key, || {
                Some(colliders_for_reference(world, reference, assets, models))
            })?;

            result.extend(colliders);
        }

        Some(result)
    }

    /// Collects colliders for every cell in one window in cell order.
    fn collect_cells(
        &mut self,
        context: &CollectContext<'_>,
        cells: &[CellHandle],
        in_cells: &mut HashSet<openfnv_world::ReferenceHandle>,
        result: &mut Vec<StaticCollider>,
    ) -> Option<()> {
        for handle in cells {
            if (context.cancelled)() {
                return None;
            }

            let cell = context.world.cell(*handle)?;
            let form = context
                .world
                .form_data(cell.form())
                .map(openfnv_world::Form::id)?;
            let key = ColliderKey::Cell { cell: form };
            let colliders = self.chunk(key, || cell_chunk(context, cell))?;

            in_cells.extend(cell.references().iter().copied());
            result.extend(colliders);
        }

        Some(())
    }

    /// Returns one cached chunk or builds and stores it when absent.
    fn chunk(
        &mut self,
        key: ColliderKey,
        build: impl FnOnce() -> Option<Vec<StaticCollider>>,
    ) -> Option<Vec<StaticCollider>> {
        if let Some(hit) = self.chunks.get(&key) {
            let value = hit.clone();
            self.hits = self.hits.saturating_add(1);
            self.touch(key);

            return Some(value);
        }

        self.misses = self.misses.saturating_add(1);

        let value = build()?;

        if self.chunks.len() >= MAX_CACHED_COLLIDER_CHUNKS
            && let Some(oldest) = self.order.pop_front()
        {
            self.chunks.remove(&oldest);
            self.evictions = self.evictions.saturating_add(1);
        }

        self.chunks.insert(key, value.clone());
        self.order.push_back(key);

        Some(value)
    }

    /// Returns the collider-cache bounds, residency and hit counters.
    #[must_use]
    pub fn metrics(&self) -> CollisionCacheMetrics {
        CollisionCacheMetrics {
            entries: self.chunks.len(),
            max_entries: MAX_CACHED_COLLIDER_CHUNKS,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }

    /// Moves a chunk key to the most-recently-used end.
    fn touch(&mut self, key: ColliderKey) {
        self.order.retain(|entry| *entry != key);
        self.order.push_back(key);
    }
}

/// Shared inputs for collecting one window's colliders.
struct CollectContext<'a> {
    /// World snapshot read during extraction.
    world: &'a World,

    /// Game archives used for model reads.
    assets: &'a AssetSource,

    /// Shared parsed model cache.
    models: &'a ModelCache,

    /// Cooperative cancellation predicate checked between units.
    cancelled: &'a dyn Fn() -> bool,
}

/// Builds one cell's enabled static colliders with a cancellation check.
fn cell_chunk(
    context: &CollectContext<'_>,
    cell: &openfnv_world::Cell,
) -> Option<Vec<StaticCollider>> {
    let mut list = Vec::new();

    for reference_handle in cell.references().iter().copied() {
        if (context.cancelled)() {
            return None;
        }

        let Some(reference) = context.world.reference(reference_handle) else {
            continue;
        };

        if !context.world.reference_enabled(reference_handle) {
            continue;
        }

        list.extend(colliders_for_reference(
            context.world,
            reference,
            context.assets,
            context.models,
        ));
    }

    Some(list)
}

#[cfg(test)]
mod tests {
    use openfnv_core::FormId;

    use super::*;

    #[test]
    fn collision_cache_reuses_cells_and_evicts_oldest() {
        let mut cache = CollisionCache::default();
        let key = ColliderKey::Cell {
            cell: FormId::from_raw(0x1000),
        };
        let mut builds = 0usize;

        let first = cache.chunk(key, || {
            builds += 1;

            Some(Vec::new())
        });
        let second = cache.chunk(key, || {
            builds += 1;

            Some(Vec::new())
        });

        assert_eq!(builds, 1);
        assert!(first.is_some() && second.is_some());

        for index in 0..MAX_CACHED_COLLIDER_CHUNKS {
            let key = ColliderKey::Cell {
                cell: FormId::from_raw(0x2000 + index as u32),
            };
            let _ = cache.chunk(key, || Some(Vec::new()));
        }

        assert_eq!(cache.chunks.len(), MAX_CACHED_COLLIDER_CHUNKS);
        assert!(!cache.chunks.contains_key(&key));

        let metrics = cache.metrics();
        assert_eq!(metrics.entries, MAX_CACHED_COLLIDER_CHUNKS);
        assert_eq!(metrics.hits, 1);
        assert_eq!(metrics.misses, (MAX_CACHED_COLLIDER_CHUNKS + 1) as u64);
        assert_eq!(metrics.evictions, 1);
        assert_eq!(metrics.max_entries, MAX_CACHED_COLLIDER_CHUNKS);
    }
}
