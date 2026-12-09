use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::asset::path::AssetPath;

/// One cached asset and the bytes charged against the budget.
struct CacheEntry {
    /// Shared file contents.
    bytes: Arc<[u8]>,

    /// Size charged against the budget.
    weight: usize,
}

/// A bounded least-recently-used cache of asset contents.
pub(crate) struct ArcCache {
    /// Cached entries keyed by canonical path.
    entries: HashMap<AssetPath, CacheEntry>,

    /// Access order, oldest first.
    order: VecDeque<AssetPath>,

    /// Bytes currently charged against the budget.
    used_bytes: usize,

    /// Maximum bytes that may be retained.
    budget_bytes: usize,
}

impl ArcCache {
    /// Creates an empty cache with the given byte budget.
    pub(crate) fn new(budget_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            used_bytes: 0,
            budget_bytes,
        }
    }

    /// Returns a cached value and marks it as most recently used.
    pub(crate) fn get(&mut self, path: &AssetPath) -> Option<Arc<[u8]>> {
        let bytes = Arc::clone(&self.entries.get(path)?.bytes);

        self.order.retain(|key| key != path);
        self.order.push_back(path.clone());

        Some(bytes)
    }

    /// Stores a value, evicting the oldest entries until it fits.
    pub(crate) fn insert(&mut self, path: AssetPath, bytes: Arc<[u8]>) {
        let weight = bytes.len();

        if weight > self.budget_bytes {
            return;
        }

        if let Some(previous) = self.entries.remove(&path) {
            self.used_bytes = self.used_bytes.saturating_sub(previous.weight);
            self.order.retain(|key| key != &path);
        }

        while self.used_bytes.saturating_add(weight) > self.budget_bytes {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };

            if let Some(entry) = self.entries.remove(&oldest) {
                self.used_bytes = self.used_bytes.saturating_sub(entry.weight);
            }
        }

        self.used_bytes = self.used_bytes.saturating_add(weight);
        self.order.push_back(path.clone());
        self.entries.insert(path, CacheEntry { bytes, weight });
    }
}
