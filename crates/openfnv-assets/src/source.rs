//! The game directory and its archives.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use openfnv_formats_bsa::{Archive, ArchivePath};

use crate::error::{AssetError, Result};

/// Maximum entries retained in the shared byte cache.
const MAX_CACHE_ENTRIES: usize = 512;

/// Maximum total bytes retained in the shared byte cache.
const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;

/// Namespace used for cache keys so model and archive lookups do not alias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Lookup {
    /// A path searched in the mesh archive first.
    Model,

    /// A path searched in the texture and add-on archives.
    Archive,
}

/// Which archive search path produced a cache key.
type CacheKey = (Lookup, ArchivePath);

/// Result of one cache lookup.
type CachedBytes = Option<Arc<[u8]>>;

/// Bounded LRU-style cache of archive bytes and misses shared by readers.
#[derive(Default)]
struct BoundedCache {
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
}

impl BoundedCache {
    /// Returns a cached result, or loads and stores it within both bounds.
    fn get_or_load(
        &self,
        key: CacheKey,
        load: impl FnOnce() -> Option<Vec<u8>>,
    ) -> Option<Arc<[u8]>> {
        if let Ok(mut state) = self.state.lock() {
            let hit = state.entries.get(&key).cloned();

            if let Some(hit) = hit {
                state.hits = state.hits.saturating_add(1);

                return hit;
            }

            state.misses = state.misses.saturating_add(1);
        }

        let value = load().map(Arc::<[u8]>::from);

        let Ok(mut state) = self.state.lock() else {
            return value;
        };

        if let Some(existing) = state.entries.get(&key) {
            return existing.clone();
        }

        let bytes = value.as_ref().map_or(0, |value| value.len());

        if bytes <= MAX_CACHE_BYTES {
            state.entries.insert(key.clone(), value.clone());
            state.order.retain(|entry| entry != &key);
            state.order.push_back(key);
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

        value
    }

    /// Captures the cache bounds and resident counters.
    fn metrics(&self) -> AssetCacheMetrics {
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
        }
    }
}

/// The archive that holds models.
const MESHES: &str = "Fallout - Meshes.bsa";

/// The first archive that holds textures.
const TEXTURES: &str = "Fallout - Textures.bsa";

/// The second archive that holds textures.
const TEXTURES2: &str = "Fallout - Textures2.bsa";

/// The archive that holds miscellaneous data files such as LOD settings.
const MISC: &str = "Fallout - Misc.bsa";

/// Suffix shared by the official add-on main archives.
const ADDON_SUFFIX: &str = " - main.bsa";

/// Open retail data directory with its base and add-on archives held for the life of the source.
pub struct AssetSource {
    /// Root the archives and caller-facing paths resolve against.
    data_dir: PathBuf,

    /// Archive that [`Self::read_model`] searches first.
    meshes: Archive,

    /// Tried before the secondary archive for texture reads.
    textures: Archive,

    /// Fallback for textures that the primary archive lacks.
    secondary_textures: Archive,

    /// Miscellaneous data files kept outside model and texture prefixes.
    misc: Archive,

    /// Add-on main archives searched after the base archives.
    addons: Vec<Archive>,

    /// Shared bounded byte cache keyed by lookup kind and normalised path.
    cache: BoundedCache,
}

/// The three required base-game archives.
struct BaseArchives {
    /// Archive that [`AssetSource::read_model`] searches first.
    meshes: Archive,

    /// Tried before the secondary archive for texture reads.
    textures: Archive,

    /// Fallback for textures that the primary archive lacks.
    secondary_textures: Archive,

    /// Miscellaneous data files such as LOD settings.
    misc: Archive,
}

impl BaseArchives {
    /// Opens the required base-game archives.
    fn open(data_dir: &Path) -> Result<Self> {
        Ok(Self {
            meshes: open_archive(data_dir, MESHES)?,
            textures: open_archive(data_dir, TEXTURES)?,
            secondary_textures: open_archive(data_dir, TEXTURES2)?,
            misc: open_archive(data_dir, MISC)?,
        })
    }
}

impl AssetSource {
    /// Opens the retail archives in a data directory.
    ///
    /// A missing or malformed base archive fails the whole open. Add-on main
    /// archives are discovered in deterministic filename order.
    pub fn open(data_dir: impl Into<PathBuf>) -> Result<Self> {
        let data_dir = data_dir.into();
        let base = BaseArchives::open(&data_dir)?;
        let addon_paths = addon_archive_paths(&data_dir)?;

        Self::open_with_addon_paths(data_dir, base, addon_paths)
    }

    /// Opens the base archives and the add-on archives belonging to `plugins`.
    ///
    /// Add-on archives are searched in the supplied plugin load order, so
    /// asset overrides follow the same mount order as FormID resolution.
    pub fn open_with_plugins<I, P>(data_dir: impl Into<PathBuf>, plugins: I) -> Result<Self>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<str>,
    {
        let data_dir = data_dir.into();
        let base = BaseArchives::open(&data_dir)?;
        let addon_paths = plugin_archive_paths(&data_dir, plugins)?;

        Self::open_with_addon_paths(data_dir, base, addon_paths)
    }

    /// Opens the base archives and the explicit add-on archive paths.
    fn open_with_addon_paths(
        data_dir: PathBuf,
        base: BaseArchives,
        addon_paths: Vec<PathBuf>,
    ) -> Result<Self> {
        let BaseArchives {
            meshes,
            textures,
            secondary_textures,
            misc,
        } = base;
        let mut addons = Vec::new();

        for path in addon_paths {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let archive =
                Archive::open(&path).map_err(|source| AssetError::Archive { name, source })?;
            addons.push(archive);
        }

        Ok(Self {
            meshes,
            textures,
            secondary_textures,
            misc,
            addons,
            cache: BoundedCache::default(),
            data_dir,
        })
    }

    /// Root used for every archive lookup; fixed at construction.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Returns the shared byte-cache bounds, residency and hit counters.
    #[must_use]
    pub fn cache_metrics(&self) -> AssetCacheMetrics {
        self.cache.metrics()
    }

    /// Reads a model path relative to `Data\Meshes`.
    ///
    /// Base meshes are searched first, then the add-on main archives. Results,
    /// including misses, are shared through the bounded byte cache.
    #[must_use]
    pub fn read_model(&self, model: &str) -> Option<Arc<[u8]>> {
        let normalized = ArchivePath::model(model).ok()?;
        let key = (Lookup::Model, normalized.clone());

        self.cache.get_or_load(key, || {
            self.meshes
                .read(&normalized)
                .ok()
                .or_else(|| self.read_addon(&normalized))
        })
    }

    /// Reads a texture path relative to `Data\Textures`.
    ///
    /// Base textures are searched first, then the add-on main archives. The
    /// returned bytes are shared by every caller that resolves the same path.
    #[must_use]
    pub fn read_texture(&self, texture: &str) -> Option<Arc<[u8]>> {
        let path = ArchivePath::texture(texture).ok()?;

        self.read_archive_cached(path)
    }

    /// Reads a path that already includes its archive folder.
    #[must_use]
    pub fn read_archive_path(&self, path: &str) -> Option<Arc<[u8]>> {
        let path = ArchivePath::parse(path).ok()?;

        self.read_archive_cached(path)
    }

    /// Reads one archive path through the shared cache.
    fn read_archive_cached(&self, path: ArchivePath) -> Option<Arc<[u8]>> {
        let key = (Lookup::Archive, path.clone());

        self.cache.get_or_load(key, || self.read_archive(&path))
    }

    /// Reads a texture from either base texture archive, then add-ons.
    fn read_archive(&self, path: &ArchivePath) -> Option<Vec<u8>> {
        self.textures
            .read(path)
            .ok()
            .or_else(|| self.secondary_textures.read(path).ok())
            .or_else(|| self.misc.read(path).ok())
            .or_else(|| self.read_addon(path))
    }

    /// Reads a path from the add-on main archives in name order.
    fn read_addon(&self, path: &ArchivePath) -> Option<Vec<u8>> {
        self.addons
            .iter()
            .find_map(|archive| archive.read(path).ok())
    }
}

/// Lists existing regular files in one data directory by lower-case name.
fn directory_files(directory: &Path) -> Result<Vec<(String, PathBuf)>> {
    let entries =
        std::fs::read_dir(directory).map_err(|source| AssetError::Directory { source })?;
    let mut files = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|source| AssetError::Directory { source })?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        files.push((name.to_ascii_lowercase(), path));
    }

    Ok(files)
}

/// Lists existing add-on main archives in plugin load order.
fn plugin_archive_paths<I, P>(directory: &Path, plugins: I) -> Result<Vec<PathBuf>>
where
    I: IntoIterator<Item = P>,
    P: AsRef<str>,
{
    let files: HashMap<_, _> = directory_files(directory)?.into_iter().collect();
    let mut paths = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for plugin in plugins {
        let plugin = plugin.as_ref();
        let Some(stem) = Path::new(plugin).file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let key = format!("{stem} - main.bsa").to_ascii_lowercase();

        if let Some(path) = files.get(&key)
            && seen.insert(key)
        {
            paths.push(path.clone());
        }
    }

    Ok(paths)
}

/// Lists the add-on main archives in deterministic name order.
pub(crate) fn addon_archive_paths(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = directory_files(directory)?
        .into_iter()
        .filter_map(|(name, path)| name.ends_with(ADDON_SUFFIX).then_some(path))
        .collect();

    paths.sort_by_key(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    });

    Ok(paths)
}

/// Opens one archive or reports its name.
fn open_archive(directory: &Path, name: &str) -> Result<Archive> {
    Archive::open(directory.join(name)).map_err(|source| AssetError::Archive {
        name: name.to_string(),
        source,
    })
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod cache_tests;
