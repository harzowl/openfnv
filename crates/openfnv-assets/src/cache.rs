//! Shared bounded byte cache with per-key load coalescing.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};

use openfnv_formats_bsa::ArchivePath;

/// Maximum entries retained in the shared byte cache.
pub(crate) const MAX_CACHE_ENTRIES: usize = 512;

/// Maximum total bytes retained in the shared byte cache.
pub(crate) const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;

/// Namespace used for cache keys so model and archive lookups do not alias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Lookup {
    /// A path searched in the mesh archive first.
    Model,

    /// A path searched in the texture and add-on archives.
    Archive,
}

/// Cache identity of one archive lookup: its search path and normalized path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CacheKey {
    /// Archive namespace searched for the path.
    lookup: Lookup,

    /// Normalized archive path used for archive lookup and cache identity.
    path: ArchivePath,
}

impl CacheKey {
    /// Pairs one lookup namespace with its normalized archive path.
    pub(crate) fn new(lookup: Lookup, path: ArchivePath) -> Self {
        Self { lookup, path }
    }
}

/// Result of one cache lookup.
type CachedBytes = Option<Arc<[u8]>>;

/// Outcome of one archive read attempt.
pub(crate) struct LookupOutcome {
    /// Loaded bytes on a hit, or `None` for a miss and a recorded failure.
    pub(crate) bytes: Option<Vec<u8>>,

    /// Non-`NotFound` archive errors observed while searching.
    pub(crate) errors: u64,
}

/// Completed result published by one in-flight cache load.
#[derive(Clone)]
struct InFlightResult {
    /// Shared loaded bytes, or `None` for a miss or failed load.
    bytes: CachedBytes,
}

/// One in-flight load shared by concurrent callers for the same key.
#[derive(Default)]
struct InFlight {
    /// Completed bytes and error count, set once by the loading caller.
    result: Mutex<Option<InFlightResult>>,

    /// Wakes followers when `result` is set.
    ready: Condvar,
}

impl InFlight {
    /// Publishes the completed load result and wakes all followers.
    fn complete(&self, bytes: &CachedBytes, errors: u64) {
        let mut result = self
            .result
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = errors;
        *result = Some(InFlightResult {
            bytes: bytes.clone(),
        });
        self.ready.notify_all();
    }

    /// Waits for the leader to complete and returns the shared bytes.
    fn wait(&self) -> CachedBytes {
        let mut result = self
            .result
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        while result.is_none() {
            result = self
                .ready
                .wait(result)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }

        result.as_ref().and_then(|result| result.bytes.clone())
    }
}

/// Bounded LRU-style cache of archive bytes and misses shared by readers.
#[derive(Default)]
pub(crate) struct BoundedCache {
    /// Cache state protected for concurrent scene, collision and host reads.
    state: Mutex<CacheState>,
}

/// Cache entries and their least-recently-inserted ordering.
#[derive(Default)]
struct CacheState {
    /// Cached hits and misses keyed by lookup kind and normalised path.
    entries: HashMap<CacheKey, CachedBytes>,

    /// Insertion order used to evict the oldest entry first.
    order: VecDeque<CacheKey>,

    /// Sum of cached hit payload lengths.
    bytes: usize,

    /// Lookups served from the cache.
    hits: u64,

    /// Lookups that had to load or miss.
    misses: u64,

    /// Oldest entries removed to stay within the entry or byte bound.
    evictions: u64,

    /// Lookups that waited for another caller's in-flight load.
    coalesced: u64,

    /// Paths absent from every archive searched.
    missing: u64,

    /// Non-`NotFound` archive read errors encountered while searching.
    read_errors: u64,

    /// In-flight loads keyed by cache key.
    loading: HashMap<CacheKey, Arc<InFlight>>,
}

/// Snapshot of the shared archive byte cache bounds and counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AssetCacheMetrics {
    /// Entries currently retained, including cached misses.
    pub entries: usize,

    /// Total payload bytes currently retained.
    pub bytes: usize,

    /// Configured maximum cached entries.
    pub max_entries: usize,

    /// Configured maximum cached bytes.
    pub max_bytes: usize,

    /// Lookups served from the cache.
    pub hits: u64,

    /// Lookups that had to read the archive or record a miss.
    pub misses: u64,

    /// Entries evicted to stay within the bounds.
    pub evictions: u64,

    /// Lookups that shared another caller's in-flight load.
    pub coalesced: u64,

    /// Lookups that found no matching archive entry.
    pub missing: u64,

    /// Non-`NotFound` archive errors encountered while searching.
    pub read_errors: u64,
}

impl BoundedCache {
    /// Returns a cached result, or loads and stores it within both bounds.
    pub(crate) fn get_or_load(
        &self,
        key: CacheKey,
        load: impl FnOnce() -> LookupOutcome,
    ) -> Option<Arc<[u8]>> {
        let (leader, flight) = {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            if let Some(hit) = state.entries.get(&key).cloned() {
                state.hits = state.hits.saturating_add(1);

                return hit;
            }

            if let Some(flight) = state.loading.get(&key).cloned() {
                state.coalesced = state.coalesced.saturating_add(1);

                (false, flight)
            } else {
                let flight = Arc::new(InFlight::default());
                state.loading.insert(key.clone(), Arc::clone(&flight));
                state.misses = state.misses.saturating_add(1);

                (true, flight)
            }
        };

        if !leader {
            return flight.wait();
        }

        let mut outcome = load();
        let value = outcome.bytes.take().map(Arc::<[u8]>::from);

        {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            state.read_errors = state.read_errors.saturating_add(outcome.errors);

            if value.is_none() && outcome.errors == 0 {
                state.missing = state.missing.saturating_add(1);
            }

            if outcome.errors == 0 && !state.entries.contains_key(&key) {
                let bytes = value.as_ref().map_or(0, |value| value.len());

                if bytes <= MAX_CACHE_BYTES {
                    state.entries.insert(key.clone(), value.clone());
                    state.order.retain(|entry| entry != &key);
                    state.order.push_back(key.clone());
                    state.bytes = state.bytes.saturating_add(bytes);

                    while state.entries.len() > MAX_CACHE_ENTRIES || state.bytes > MAX_CACHE_BYTES {
                        let Some(oldest) = state.order.pop_front() else {
                            break;
                        };
                        let Some(removed) = state.entries.remove(&oldest) else {
                            continue;
                        };
                        state.bytes = state
                            .bytes
                            .saturating_sub(removed.as_ref().map_or(0, |value| value.len()));
                        state.evictions = state.evictions.saturating_add(1);
                    }
                }
            }

            state.loading.remove(&key);
        }

        flight.complete(&value, outcome.errors);

        value
    }

    /// Captures the cache bounds and resident counters.
    pub(crate) fn metrics(&self) -> AssetCacheMetrics {
        let Ok(state) = self.state.lock() else {
            return AssetCacheMetrics {
                max_entries: MAX_CACHE_ENTRIES,
                max_bytes: MAX_CACHE_BYTES,
                ..AssetCacheMetrics::default()
            };
        };

        AssetCacheMetrics {
            entries: state.entries.len(),
            bytes: state.bytes,
            max_entries: MAX_CACHE_ENTRIES,
            max_bytes: MAX_CACHE_BYTES,
            hits: state.hits,
            misses: state.misses,
            evictions: state.evictions,
            coalesced: state.coalesced,
            missing: state.missing,
            read_errors: state.read_errors,
        }
    }
}
