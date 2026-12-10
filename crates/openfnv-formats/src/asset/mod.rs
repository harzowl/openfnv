//! Canonical asset paths, BSA lookup, loose files, and the shared `Arc` cache.

mod bsa;
mod cache;
mod error;
mod hash;
mod io;
mod path;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use bsa::{ArchiveEntry, BsaArchive};
use cache::ArcCache;
use io::io_error;

pub use error::AssetError;
pub use path::{AssetPath, PathError};

/// One mebibyte in bytes.
const MIB: usize = 1024 * 1024;

/// Default cache budget: 256 MiB.
pub const DEFAULT_CACHE_BUDGET: usize = 256 * MIB;

/// Where an asset would be read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    /// A file under the data directory.
    Loose,

    /// A file inside a BSA archive.
    Archived,
}

/// Diagnostic description of where a path resolves.
#[derive(Debug, Clone)]
pub struct AssetLocation {
    /// Loose file or archive entry.
    pub kind: AssetKind,

    /// Uncompressed size in bytes.
    pub size: u64,

    /// Archive location when [`AssetKind::Archived`].
    pub archive: Option<PathBuf>,

    /// Whether the archived payload is compressed.
    pub compressed: bool,

    /// Declared content-type flags when [`AssetKind::Archived`].
    pub content_flags: Option<u16>,
}

/// A synchronous source that resolves canonical paths against loose files and
/// an ordered list of BSA archives.
///
/// Inputs are immutable for the lifetime of the source. Rebuild the source if
/// the data directory or archives change, so a cache hit is identical to a
/// miss.
pub struct AssetSource {
    /// Root of the loose-file namespace.
    data_dir: PathBuf,

    /// Archives in priority order, highest priority first.
    archives: Vec<BsaArchive>,

    /// Whether a loose file wins over an archive entry.
    loose_override: bool,

    /// Contents cache shared by callers.
    cache: Mutex<ArcCache>,
}

/// The outcome of applying precedence to one path.
enum Resolved<'a> {
    /// A file under the data directory.
    Loose {
        /// Operating-system path.
        path: PathBuf,

        /// Uncompressed file size.
        size: u64,
    },

    /// A record inside an archive.
    Archived {
        /// Archive that owns the record.
        archive: &'a BsaArchive,

        /// Record metadata.
        entry: ArchiveEntry,
    },
}

impl AssetSource {
    /// Builds a source from an explicit data directory and ordered archive list.
    ///
    /// Unreadable or malformed archives are logged and skipped so one bad file
    /// cannot take down the source. The default cache budget is
    /// [`DEFAULT_CACHE_BUDGET`].
    #[must_use]
    pub fn new(data_dir: impl Into<PathBuf>, archives: Vec<PathBuf>, loose_override: bool) -> Self {
        Self::with_cache_budget(data_dir, archives, loose_override, DEFAULT_CACHE_BUDGET)
    }

    /// Builds a source with an explicit cache budget in bytes.
    #[must_use]
    pub fn with_cache_budget(
        data_dir: impl Into<PathBuf>,
        archives: Vec<PathBuf>,
        loose_override: bool,
        budget_bytes: usize,
    ) -> Self {
        let archives = archives
            .into_iter()
            .filter_map(|path| match BsaArchive::load(&path) {
                Ok(archive) => Some(archive),
                Err(error) => {
                    tracing::warn!(
                        archive = %path.display(),
                        %error,
                        "skipping unusable BSA archive"
                    );
                    None
                }
            })
            .collect();

        Self {
            data_dir: data_dir.into(),
            archives,
            loose_override,
            cache: Mutex::new(ArcCache::new(budget_bytes)),
        }
    }

    /// Resolves and reads a path.
    ///
    /// Missing files are `Ok(None)`. I/O, corruption, and decompression
    /// failures are errors. Loose files win when the source was built with
    /// `loose_override`; otherwise the first archive in order wins.
    pub fn open(&self, path: &AssetPath) -> Result<Option<Arc<[u8]>>, AssetError> {
        if let Some(bytes) = self.lock_cache().get(path) {
            return Ok(Some(bytes));
        }

        let Some(resolved) = self.resolve(path) else {
            return Ok(None);
        };

        let bytes: Arc<[u8]> = match resolved {
            Resolved::Loose {
                path: loose_path, ..
            } => {
                let data = std::fs::read(&loose_path).map_err(|source| AssetError::Io {
                    path: loose_path,
                    source,
                })?;

                Arc::from(data)
            }
            Resolved::Archived { archive, entry } => Arc::from(archive.read(&entry)?),
        };

        self.lock_cache().insert(path.clone(), Arc::clone(&bytes));

        Ok(Some(bytes))
    }

    /// Returns whether a path exists under the same precedence rules as
    /// [`AssetSource::open`].
    #[must_use]
    pub fn exists(&self, path: &AssetPath) -> bool {
        self.resolve(path).is_some()
    }

    /// Describes where a path would come from without changing selection.
    #[must_use]
    pub fn locate(&self, path: &AssetPath) -> Option<AssetLocation> {
        match self.resolve(path)? {
            Resolved::Loose { size, .. } => Some(AssetLocation {
                kind: AssetKind::Loose,
                size,
                archive: None,
                compressed: false,
                content_flags: None,
            }),
            Resolved::Archived { archive, entry } => Some(AssetLocation {
                kind: AssetKind::Archived,
                size: archive.uncompressed_size(&entry),
                archive: Some(archive.path().to_path_buf()),
                compressed: entry.compressed(),
                content_flags: Some(archive.content_flags()),
            }),
        }
    }

    /// Lists files directly inside `dir`, combining loose scanning with every
    /// archive name table that is present.
    pub fn list(&self, dir: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        let mut paths = BTreeSet::new();

        self.list_loose(dir, &mut paths)?;

        for archive in &self.archives {
            archive.list(dir, &mut paths);
        }

        Ok(paths.into_iter().collect())
    }

    /// Lists every file at or below `dir`, combining loose scanning with every
    /// archive name table that is present.
    pub fn list_recursive(&self, dir: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        let mut paths = BTreeSet::new();

        self.list_loose_recursive(dir, &mut paths)?;

        for archive in &self.archives {
            archive.list_recursive(dir, &mut paths);
        }

        Ok(paths.into_iter().collect())
    }

    /// Returns how many archives the source loaded.
    #[must_use]
    pub fn archive_count(&self) -> usize {
        self.archives.len()
    }

    /// Adds every loose file at or below `dir` to `out`.
    fn list_loose_recursive(
        &self,
        dir: &AssetPath,
        out: &mut BTreeSet<AssetPath>,
    ) -> Result<(), AssetError> {
        let root = self.data_dir.join(dir.to_path_buf());

        if !root.is_dir() {
            return Ok(());
        }

        let mut pending = vec![root];

        while let Some(current) = pending.pop() {
            for entry in std::fs::read_dir(&current).map_err(|source| io_error(&current, source))? {
                let entry = entry.map_err(|source| io_error(&current, source))?;
                let path = entry.path();

                if path.is_dir() {
                    pending.push(path);
                } else if path.is_file() {
                    let Ok(relative) = path.strip_prefix(&self.data_dir) else {
                        continue;
                    };
                    let canonical = relative.to_string_lossy().replace('\\', "/");

                    if let Ok(asset) = AssetPath::parse(&canonical) {
                        out.insert(asset);
                    }
                }
            }
        }

        Ok(())
    }

    fn resolve(&self, path: &AssetPath) -> Option<Resolved<'_>> {
        if self.loose_override {
            self.resolve_loose(path)
                .or_else(|| self.resolve_archived(path))
        } else {
            self.resolve_archived(path)
                .or_else(|| self.resolve_loose(path))
        }
    }

    fn resolve_loose(&self, path: &AssetPath) -> Option<Resolved<'_>> {
        let loose_path = self.data_dir.join(path.to_path_buf());
        let metadata = std::fs::metadata(&loose_path).ok()?;

        if !metadata.is_file() {
            return None;
        }

        Some(Resolved::Loose {
            path: loose_path,
            size: metadata.len(),
        })
    }

    fn resolve_archived(&self, path: &AssetPath) -> Option<Resolved<'_>> {
        self.archives.iter().find_map(|archive| {
            archive.find(path).map(|entry| Resolved::Archived {
                archive,
                entry: entry.clone(),
            })
        })
    }

    fn list_loose(&self, dir: &AssetPath, out: &mut BTreeSet<AssetPath>) -> Result<(), AssetError> {
        let loose_dir = self.data_dir.join(dir.to_path_buf());
        let entries = match std::fs::read_dir(&loose_dir) {
            Ok(entries) => entries,
            Err(source)
                if source.kind() == std::io::ErrorKind::NotFound
                    || source.kind() == std::io::ErrorKind::NotADirectory =>
            {
                return Ok(());
            }
            Err(source) => {
                return Err(AssetError::Io {
                    path: loose_dir,
                    source,
                });
            }
        };

        for entry in entries {
            let entry = entry.map_err(|source| AssetError::Io {
                path: loose_dir.clone(),
                source,
            })?;

            if !entry.file_type().is_ok_and(|file_type| file_type.is_file()) {
                continue;
            }

            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };

            let candidate = format!("{}\\{name}", dir.as_str());

            if let Ok(path) = AssetPath::parse(&candidate) {
                out.insert(path);
            }
        }

        Ok(())
    }

    fn lock_cache(&self) -> MutexGuard<'_, ArcCache> {
        self.cache
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

#[cfg(test)]
mod tests;
