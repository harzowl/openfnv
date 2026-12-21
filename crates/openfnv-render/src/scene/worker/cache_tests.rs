//! Prepared chunk cache unit tests.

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
        terrain: crate::scene::chunk::TerrainDigest::new(0),
    };
    let first_chunk = empty_chunk(first);

    cache.insert(first, Arc::clone(&first_chunk));

    let hit = cache.get(first).expect("cached chunk");
    assert!(Arc::ptr_eq(&hit, &first_chunk));

    for index in 0..MAX_CACHED_CHUNKS {
        let key = ChunkKey::Cell {
            cell: FormId::from_raw(0x2000 + index as u32),
            terrain: crate::scene::chunk::TerrainDigest::new(0),
        };
        cache.insert(key, empty_chunk(key));
    }

    assert_eq!(cache.entries.len(), MAX_CACHED_CHUNKS);
    assert!(cache.get(first).is_none());

    let metrics = cache.metrics();
    assert_eq!(metrics.stats.entries, MAX_CACHED_CHUNKS);
    assert_eq!(metrics.stats.max_entries, MAX_CACHED_CHUNKS);
    assert_eq!(metrics.stats.hits, 1);
    assert_eq!(metrics.stats.misses, (MAX_CACHED_CHUNKS + 1) as u64);
    assert_eq!(metrics.stats.evictions, 1);
}
