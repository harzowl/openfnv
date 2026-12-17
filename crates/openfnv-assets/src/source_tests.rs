use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[test]
fn shares_loaded_bytes_and_caches_misses() {
    let cache = BoundedCache::default();
    let path = ArchivePath::parse(r"textures\shared.dds").expect("path");
    let key = (Lookup::Archive, path.clone());
    let loads = AtomicUsize::new(0);

    let first = cache
        .get_or_load(key.clone(), || {
            loads.fetch_add(1, Ordering::SeqCst);

            Some(vec![1, 2, 3])
        })
        .expect("first");
    let second = cache
        .get_or_load(key.clone(), || {
            loads.fetch_add(1, Ordering::SeqCst);

            Some(vec![4, 5, 6])
        })
        .expect("second");

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(loads.load(Ordering::SeqCst), 1);

    let metrics = cache.metrics();
    assert_eq!(metrics.hits, 1);
    assert_eq!(metrics.misses, 1);
    assert_eq!(metrics.entries, 1);
    assert_eq!(metrics.bytes, 3);
    assert_eq!(metrics.max_entries, MAX_CACHE_ENTRIES);
    assert_eq!(metrics.max_bytes, MAX_CACHE_BYTES);

    let missing_key = (
        Lookup::Archive,
        ArchivePath::parse(r"textures\missing.dds").expect("path"),
    );
    let missing = cache.get_or_load(missing_key.clone(), || {
        loads.fetch_add(1, Ordering::SeqCst);

        None
    });
    let missing_again = cache.get_or_load(missing_key, || {
        loads.fetch_add(1, Ordering::SeqCst);

        Some(vec![9])
    });

    assert!(missing.is_none());
    assert!(missing_again.is_none());
    assert_eq!(loads.load(Ordering::SeqCst), 2);
}

#[test]
fn evicts_oldest_entries_when_the_cache_is_full() {
    let cache = BoundedCache::default();
    let key = |index: usize| {
        (
            Lookup::Archive,
            ArchivePath::parse(&format!("textures\\{index}.dds")).expect("path"),
        )
    };

    for index in 0..=MAX_CACHE_ENTRIES {
        cache.get_or_load(key(index), || Some(vec![index as u8]));
    }

    let len = cache.state.lock().expect("lock").entries.len();
    assert_eq!(len, MAX_CACHE_ENTRIES);

    let metrics = cache.metrics();
    assert_eq!(metrics.entries, MAX_CACHE_ENTRIES);
    assert_eq!(metrics.evictions, 1);

    let reloads = AtomicUsize::new(0);
    cache.get_or_load(key(0), || {
        reloads.fetch_add(1, Ordering::SeqCst);

        Some(vec![0])
    });
    assert_eq!(reloads.load(Ordering::SeqCst), 1);
}
