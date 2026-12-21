//! The game directory and its archives.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use openfnv_formats_bsa::{Archive, ArchivePath};

use crate::cache::{AssetCacheMetrics, BoundedCache, CacheKey, Lookup, LookupOutcome};
use crate::error::{ArchiveFailure, ArchiveName, AssetError, Result};

/// The archive that holds models.
const MESHES: &str = "Fallout - Meshes.bsa";

/// The first archive that holds textures.
const TEXTURES: &str = "Fallout - Textures.bsa";

/// The second archive that holds textures.
const TEXTURES2: &str = "Fallout - Textures2.bsa";

/// The archive that holds miscellaneous data files such as LOD settings.
const MISC: &str = "Fallout - Misc.bsa";

/// The archive that holds sound effects and music assets.
const SOUND: &str = "Fallout - Sound.bsa";

/// The archive that holds dialogue voice and lip-sync assets.
const VOICES: &str = "Fallout - Voices1.bsa";

/// Suffix shared by the official add-on main archives.
const ADDON_SUFFIX: &str = " - main.bsa";

/// Root directory that archives and caller-facing paths resolve against.
struct AssetRoot {
    /// Filesystem path to the retail game data directory.
    path: PathBuf,
}

impl AssetRoot {
    /// Wraps the game data directory fixed at source construction.
    fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Returns the game data directory path.
    fn path(&self) -> &Path {
        &self.path
    }
}

/// Open retail data directory with its base and add-on archives held for the life of the source.
pub struct AssetSource {
    /// Game data directory fixed at construction.
    root: AssetRoot,

    /// Required base-game archives searched before add-ons.
    base: BaseArchives,

    /// Add-on main archives searched after the base archives.
    addons: Vec<Archive>,

    /// Shared bounded byte cache keyed by lookup kind and normalised path.
    cache: BoundedCache,
}

/// The required base-game archives.
struct BaseArchives {
    /// Archive that [`AssetSource::read_model`] searches first.
    meshes: Archive,

    /// Tried before the secondary archive for texture reads.
    textures: Archive,

    /// Fallback for textures that the primary archive lacks.
    secondary_textures: Archive,

    /// Miscellaneous data files such as LOD settings.
    misc: Archive,

    /// Sound effects and music assets.
    sound: Archive,

    /// Dialogue voice and lip-sync assets.
    voices: Archive,
}

impl BaseArchives {
    /// Opens the required base-game archives.
    fn open(data_dir: &Path) -> Result<Self> {
        Ok(Self {
            meshes: open_archive(data_dir, MESHES)?,
            textures: open_archive(data_dir, TEXTURES)?,
            secondary_textures: open_archive(data_dir, TEXTURES2)?,
            misc: open_archive(data_dir, MISC)?,
            sound: open_archive(data_dir, SOUND)?,
            voices: open_archive(data_dir, VOICES)?,
        })
    }

    /// Reads a model from the base mesh archive.
    fn read_model(&self, path: &ArchivePath, errors: &mut u64) -> Option<Vec<u8>> {
        read_archive_part(&self.meshes, path, errors)
    }

    /// Reads an archive path from every base archive in search order.
    fn read_archive(&self, path: &ArchivePath, errors: &mut u64) -> Option<Vec<u8>> {
        read_archive_part(&self.textures, path, errors)
            .or_else(|| read_archive_part(&self.secondary_textures, path, errors))
            .or_else(|| read_archive_part(&self.misc, path, errors))
            .or_else(|| read_archive_part(&self.sound, path, errors))
            .or_else(|| read_archive_part(&self.voices, path, errors))
    }
}

#[bon::bon]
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
    #[builder(start_fn = builder, finish_fn = build)]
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
        let mut addons = Vec::new();

        for path in addon_paths {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let archive = Archive::open(&path).map_err(|source| AssetError::Archive {
                failure: ArchiveFailure::new(ArchiveName::new(name), source),
            })?;
            addons.push(archive);
        }

        Ok(Self {
            root: AssetRoot::new(data_dir),
            base,
            addons,
            cache: BoundedCache::default(),
        })
    }

    /// Root used for every archive lookup; fixed at construction.
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        self.root.path()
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
        let key = CacheKey::new(Lookup::Model, normalized.clone());

        self.cache.get_or_load(key, || {
            let mut errors = 0;
            let bytes = self
                .base
                .read_model(&normalized, &mut errors)
                .or_else(|| self.read_addon(&normalized, &mut errors));

            LookupOutcome { bytes, errors }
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
        let key = CacheKey::new(Lookup::Archive, path.clone());

        self.cache.get_or_load(key, || {
            let mut errors = 0;
            let bytes = self.read_archive(&path, &mut errors);

            LookupOutcome { bytes, errors }
        })
    }

    /// Reads a texture from either base texture archive, then add-ons.
    fn read_archive(&self, path: &ArchivePath, errors: &mut u64) -> Option<Vec<u8>> {
        self.base
            .read_archive(path, errors)
            .or_else(|| self.read_addon(path, errors))
    }

    /// Reads a path from the add-on main archives in name order.
    ///
    /// TODO(#418): mount add-on sound archives in plugin order once DLC audio
    /// assets are needed for gameplay slices.
    fn read_addon(&self, path: &ArchivePath, errors: &mut u64) -> Option<Vec<u8>> {
        self.addons
            .iter()
            .find_map(|archive| read_archive_part(archive, path, errors))
    }
}

/// Reads one archive path, classifying missing entries separately from errors.
fn read_archive_part(archive: &Archive, path: &ArchivePath, errors: &mut u64) -> Option<Vec<u8>> {
    match archive.read(path) {
        Ok(bytes) => Some(bytes),
        Err(openfnv_formats_bsa::BsaError::NotFound { .. }) => None,
        Err(_) => {
            *errors = errors.saturating_add(1);

            None
        }
    }
}

/// One regular file found in a data directory with its lower-case name.
struct DirectoryFile {
    /// Lower-case file name used for case-insensitive archive matching.
    name: String,

    /// Full path of the matching file on disk.
    path: PathBuf,
}

/// Lists existing regular files in one data directory by lower-case name.
fn directory_files(directory: &Path) -> Result<Vec<DirectoryFile>> {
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

        files.push(DirectoryFile {
            name: name.to_ascii_lowercase(),
            path,
        });
    }

    Ok(files)
}

/// Lists existing add-on main archives in plugin load order.
fn plugin_archive_paths<I, P>(directory: &Path, plugins: I) -> Result<Vec<PathBuf>>
where
    I: IntoIterator<Item = P>,
    P: AsRef<str>,
{
    let files: HashMap<_, _> = directory_files(directory)?
        .into_iter()
        .map(|file| (file.name, file.path))
        .collect();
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
        .filter_map(|file| file.name.ends_with(ADDON_SUFFIX).then_some(file.path))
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
        failure: ArchiveFailure::new(ArchiveName::new(name.to_string()), source),
    })
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod cache_tests;
