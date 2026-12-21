//! Reading and writing OpenFNV save files.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, OnceLock};

use tempfile::NamedTempFile;

use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::naming::backup_path;
use crate::state::{LoadedSave, SaveDocument};

/// Serialises save reads, writes and backup rotation within one process.
static SAVE_IO_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Maximum prefix read when listing save metadata.
///
/// Header text fields are bounded to 1 KiB each, so the encoded metadata
/// always fits in this prefix.
const METADATA_PREFIX_BYTES: usize = 8 * 1024;

/// Locks the process-wide save I/O gate, recovering a poisoned lock.
fn lock_io() -> MutexGuard<'static, ()> {
    SAVE_IO_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Writes a save atomically, creating the parent directory if needed.
///
/// A previous readable save is copied to its `.bak` sibling first. The new
/// file is flushed and fsynced before rename, and the parent directory is
/// fsynced after both renames so the replacement is durable.
pub fn write_document(path: impl AsRef<Path>, document: &SaveDocument) -> Result<()> {
    let _guard = lock_io();
    let bytes = document.to_bytes()?;

    write_bytes(path.as_ref(), &bytes)
}

impl LoadedSave {
    /// Reads a save file and extracts its header, state and plugin list.
    pub fn read(path: impl AsRef<Path>) -> Result<Self> {
        let _guard = lock_io();
        let path = path.as_ref();
        let bytes = read_bytes(path)?;
        let document = SaveDocument::decode(&bytes)?;

        Ok(Self {
            header: document.header,
            state: document.state,
            plugins: document.plugins,
        })
    }
}

impl Header {
    /// Reads only the bounded header prefix, for save lists without loading the body.
    pub fn read_from(path: impl AsRef<Path>) -> Result<Self> {
        let _guard = lock_io();
        let path = path.as_ref();
        let file = File::open(path).map_err(|source| SaveError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let file_len = file
            .metadata()
            .map_err(|source| SaveError::Io {
                path: path.to_path_buf(),
                source,
            })?
            .len();
        let limit = usize::try_from(file_len.min(METADATA_PREFIX_BYTES as u64)).unwrap_or(0);
        let mut prefix = Vec::with_capacity(limit);

        file.take(METADATA_PREFIX_BYTES as u64)
            .read_to_end(&mut prefix)
            .map_err(|source| SaveError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        Self::decode_prefix(&prefix, file_len)
    }
}

/// Reads all bytes and reports the path and operating-system error.
fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Writes bytes through a sibling temporary file and renames it into place.
fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = parent_dir(path);
    std::fs::create_dir_all(parent).map_err(|source| SaveError::Io {
        path: parent.to_path_buf(),
        source,
    })?;

    if path.is_file() {
        let backup = backup_path(path);
        copy_atomic(path, &backup)?;
        sync_parent(parent)?;
    }

    write_atomic(path, bytes)?;
    sync_parent(parent)?;

    Ok(())
}

/// Streams one previous save into its sibling backup file and syncs it.
fn copy_atomic(source: &Path, target: &Path) -> Result<()> {
    let parent = parent_dir(target);
    let mut input = File::open(source).map_err(|error| SaveError::Io {
        path: source.to_path_buf(),
        source: error,
    })?;
    let mut temp = NamedTempFile::new_in(parent).map_err(|error| SaveError::Io {
        path: target.to_path_buf(),
        source: error,
    })?;

    std::io::copy(&mut input, &mut temp).map_err(|error| SaveError::Io {
        path: source.to_path_buf(),
        source: error,
    })?;
    temp.flush().map_err(|error| SaveError::Io {
        path: target.to_path_buf(),
        source: error,
    })?;
    temp.as_file().sync_all().map_err(|error| SaveError::Io {
        path: target.to_path_buf(),
        source: error,
    })?;
    temp.persist(target).map_err(|error| SaveError::Io {
        path: target.to_path_buf(),
        source: error.error,
    })?;

    Ok(())
}

/// Flushes and fsyncs a sibling temporary file, then atomically renames it.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = parent_dir(path);
    let mut temp = NamedTempFile::new_in(parent).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    temp.write_all(bytes).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    temp.flush().map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    temp.as_file().sync_all().map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    temp.persist(path).map_err(|error| SaveError::Io {
        path: path.to_path_buf(),
        source: error.error,
    })?;

    Ok(())
}

/// Returns a path's parent directory, using `.` for a bare file name.
fn parent_dir(path: &Path) -> &Path {
    path.parent().unwrap_or_else(|| Path::new("."))
}

/// Fsyncs the parent directory after a rename on platforms that support it.
fn sync_parent(parent: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        let directory = File::open(parent).map_err(|source| SaveError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
        directory.sync_all().map_err(|source| SaveError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    #[cfg(not(unix))]
    let _ = parent;

    Ok(())
}
