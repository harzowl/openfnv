//! Reading and writing OpenFNV save files.

use std::io::Write;
use std::path::Path;

use tempfile::NamedTempFile;

use crate::codec;
use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::state::{LoadedSave, SaveDocument};

/// Writes a save atomically, creating the parent directory if needed.
pub fn write_document(path: impl AsRef<Path>, document: &SaveDocument) -> Result<()> {
    let bytes = document.to_bytes()?;

    write_bytes(path.as_ref(), &bytes)
}

/// Reads a save file and extracts its header, state and plugin list.
pub fn read_save(path: impl AsRef<Path>) -> Result<LoadedSave> {
    let path = path.as_ref();
    let bytes = read_bytes(path)?;
    let document = codec::decode_document(&bytes)?;

    Ok(LoadedSave {
        header: document.header,
        state: document.state,
        plugins: document.plugins,
    })
}

/// Reads only the header fields, for save lists without loading the body.
pub fn read_metadata(path: impl AsRef<Path>) -> Result<Header> {
    let bytes = read_bytes(path.as_ref())?;

    codec::decode_header_bytes(&bytes)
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
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|source| SaveError::Io {
        path: parent.to_path_buf(),
        source,
    })?;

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
    temp.persist(path).map_err(|error| SaveError::Io {
        path: path.to_path_buf(),
        source: error.error,
    })?;

    Ok(())
}
