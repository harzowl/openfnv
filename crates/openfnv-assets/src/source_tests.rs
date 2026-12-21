use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use openfnv_formats_bsa::ArchivePath;

use crate::cache::{
    BoundedCache, CacheKey, Lookup, LookupOutcome, MAX_CACHE_BYTES, MAX_CACHE_ENTRIES,
};

#[test]
fn shares_loaded_bytes_and_caches_misses() {
    let cache = BoundedCache::default();
    let path = ArchivePath::parse(r"textures\shared.dds").expect("path");
    let key = CacheKey::new(Lookup::Archive, path.clone());
    let loads = AtomicUsize::new(0);

    let first = cache
        .get_or_load(key.clone(), || {
            loads.fetch_add(1, Ordering::SeqCst);

            LookupOutcome {
                bytes: Some(vec![1, 2, 3]),
                errors: 0,
            }
        })
        .expect("first");
    let second = cache
        .get_or_load(key.clone(), || {
            loads.fetch_add(1, Ordering::SeqCst);

            LookupOutcome {
                bytes: Some(vec![4, 5, 6]),
                errors: 0,
            }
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
}

#[test]
fn caches_archive_misses() {
    let cache = BoundedCache::default();
    let loads = AtomicUsize::new(0);
    let missing_key = CacheKey::new(
        Lookup::Archive,
        ArchivePath::parse(r"textures\missing.dds").expect("path"),
    );
    let missing = cache.get_or_load(missing_key.clone(), || {
        loads.fetch_add(1, Ordering::SeqCst);

        LookupOutcome {
            bytes: None,
            errors: 0,
        }
    });
    let missing_again = cache.get_or_load(missing_key, || {
        loads.fetch_add(1, Ordering::SeqCst);

        LookupOutcome {
            bytes: Some(vec![9]),
            errors: 0,
        }
    });

    assert!(missing.is_none());
    assert!(missing_again.is_none());
    assert_eq!(loads.load(Ordering::SeqCst), 1);
}

#[test]
fn evicts_oldest_entries_when_the_cache_is_full() {
    let cache = BoundedCache::default();
    let key = |index: usize| {
        CacheKey::new(
            Lookup::Archive,
            ArchivePath::parse(&format!("textures\\{index}.dds")).expect("path"),
        )
    };

    for index in 0..=MAX_CACHE_ENTRIES {
        cache.get_or_load(key(index), || LookupOutcome {
            bytes: Some(vec![index as u8]),
            errors: 0,
        });
    }

    let metrics = cache.metrics();
    assert_eq!(metrics.entries, MAX_CACHE_ENTRIES);
    assert_eq!(metrics.evictions, 1);

    let reloads = AtomicUsize::new(0);
    cache.get_or_load(key(0), || {
        reloads.fetch_add(1, Ordering::SeqCst);

        LookupOutcome {
            bytes: Some(vec![0]),
            errors: 0,
        }
    });
    assert_eq!(reloads.load(Ordering::SeqCst), 1);
}

/// Runs one cache lookup on a named worker thread.
fn spawn_lookup(
    name: &str,
    cache: Arc<BoundedCache>,
    key: CacheKey,
    load: impl FnOnce() -> LookupOutcome + Send + 'static,
) -> std::thread::JoinHandle<Option<Arc<[u8]>>> {
    let thread_name = format!("asset-cache-{name}");

    std::thread::Builder::new()
        .name(thread_name)
        .spawn(move || cache.get_or_load(key, load))
        .expect("spawn lookup")
}

#[test]
fn coalesces_concurrent_loads_for_one_key() {
    let cache = Arc::new(BoundedCache::default());
    let path = ArchivePath::parse(r"textures\shared.dds").expect("path");
    let key = CacheKey::new(Lookup::Archive, path);
    let loads = Arc::new(AtomicUsize::new(0));
    let (started_tx, started_rx) = std::sync::mpsc::sync_channel(1);
    let (release_tx, release_rx) = std::sync::mpsc::sync_channel(1);

    let leader_loads = Arc::clone(&loads);
    let leader = spawn_lookup("leader", Arc::clone(&cache), key.clone(), move || {
        leader_loads.fetch_add(1, Ordering::SeqCst);
        started_tx.send(()).expect("started");
        release_rx.recv().expect("release");

        LookupOutcome {
            bytes: Some(vec![7, 8, 9]),
            errors: 0,
        }
    });
    started_rx.recv().expect("leader started");

    let follower_loads = Arc::clone(&loads);
    let follower = spawn_lookup("follower", Arc::clone(&cache), key, move || {
        follower_loads.fetch_add(1, Ordering::SeqCst);

        LookupOutcome {
            bytes: Some(vec![1]),
            errors: 0,
        }
    });

    std::thread::sleep(std::time::Duration::from_millis(20));
    release_tx.send(()).expect("release leader");

    let first = leader.join().expect("leader").expect("leader bytes");
    let second = follower.join().expect("follower").expect("follower bytes");
    let metrics = cache.metrics();

    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(loads.load(Ordering::SeqCst), 1);
    assert_eq!(metrics.misses, 1);
    assert_eq!(metrics.coalesced, 1);
}

#[test]
fn classifies_archive_errors_without_caching_failures() {
    let cache = BoundedCache::default();
    let key = CacheKey::new(
        Lookup::Archive,
        ArchivePath::parse(r"textures\broken.dds").expect("path"),
    );
    let attempts = AtomicUsize::new(0);

    for _ in 0..2 {
        let result = cache.get_or_load(key.clone(), || {
            attempts.fetch_add(1, Ordering::SeqCst);

            LookupOutcome {
                bytes: None,
                errors: 1,
            }
        });

        assert!(result.is_none());
    }

    let metrics = cache.metrics();
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
    assert_eq!(metrics.read_errors, 2);
    assert_eq!(metrics.missing, 0);
    assert_eq!(metrics.entries, 0);
}
