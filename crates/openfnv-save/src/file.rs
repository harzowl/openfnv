//! Reading and writing `.fos` save files.

use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::Path;

use tempfile::NamedTempFile;

use crate::container::{FosFile, MAGIC};
use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::state::{LoadedSave, SaveDocument, SaveState};

/// Writes a save document atomically, creating the parent directory if needed.
pub fn write_document(path: impl AsRef<Path>, document: &SaveDocument) -> Result<()> {
    let path = path.as_ref();

    let bytes = document.to_file()?.to_bytes()?;
    write_bytes(path, &bytes)
}

/// Reads a save file and extracts its header and domain state.
pub fn read_save(path: impl AsRef<Path>) -> Result<LoadedSave> {
    let path = path.as_ref();

    let bytes = std::fs::read(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let file = FosFile::parse(&bytes)?;

    let state = SaveState::from_file(&file)?;

    Ok(LoadedSave {
        header: file.header,
        state,
        plugins: file.plugins,
    })
}

/// Reads only the header block, for save lists without loading the body.
pub fn read_metadata(path: impl AsRef<Path>) -> Result<Header> {
    let path = path.as_ref();

    let file = File::open(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut reader = BufReader::new(file);

    let mut magic = [0u8; 11];
    read_full(&mut reader, &mut magic, path)?;

    if &magic != MAGIC {
        return Err(SaveError::BadMagic);
    }

    let mut length = [0u8; 4];
    read_full(&mut reader, &mut length, path)?;

    let length = u32::from_le_bytes(length) as usize;

    if length > 1 << 20 {
        return Err(SaveError::malformed(11, "header block is too large"));
    }

    let mut header = vec![0u8; length];
    read_full(&mut reader, &mut header, path)?;
    Header::from_pipe(&header, 15)
}

/// Reads an exact byte count and reports truncated files as malformed data.
fn read_full(reader: &mut impl Read, buffer: &mut [u8], path: &Path) -> Result<()> {
    reader.read_exact(buffer).map_err(|source| {
        if source.kind() == std::io::ErrorKind::UnexpectedEof {
            SaveError::malformed(0, "save header is truncated")
        } else {
            SaveError::Io {
                path: path.to_path_buf(),
                source,
            }
        }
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
