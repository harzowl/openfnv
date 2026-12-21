//! Seek-based reader for deferred record payloads in one plugin file.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::error::{EsmError, Result};
use crate::plugin::{RecordInfo, RecordRange};
use crate::record::compression::record_data;
use crate::record::subrecord::{Subrecord, Subrecords};
use std::sync::Arc;

/// Seek-based reader for deferred record payloads in one plugin file.
///
/// The loader indexes plugin headers eagerly and drops the full body; when a
/// cell is needed later, this reader seeks directly to that cell's `REFR` and
/// `LAND` records instead of reopening the whole container index.
pub struct PluginRecordSource {
    /// Plugin file opened for random access.
    path: PathBuf,

    /// Open file handle retained while loading one cell batch.
    file: File,
}

impl PluginRecordSource {
    /// Opens one plugin file for deferred record reads.
    pub(super) fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|source| EsmError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        Ok(Self {
            path: path.to_path_buf(),
            file,
        })
    }

    /// Returns the plugin path this source reads.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads one indexed record from disk and decompresses it when needed.
    fn record_bytes(&mut self, info: &RecordInfo) -> Result<Vec<u8>> {
        let range = RecordRange::for_record(info)?;
        let mut stored = vec![0u8; range.end - range.start];

        self.file
            .seek(SeekFrom::Start(range.start as u64))
            .and_then(|_| self.file.read_exact(&mut stored))
            .map_err(|source| EsmError::Io {
                path: self.path.clone(),
                source,
            })?;

        if info.flags.is_compressed() {
            Ok(record_data(&stored, true, info.location.offset)?.into_owned())
        } else {
            Ok(stored)
        }
    }

    /// Returns every subrecord of one deferred record without per-subrecord copies.
    pub fn subrecords(&mut self, info: &RecordInfo) -> Result<Vec<Subrecord>> {
        let bytes: Arc<[u8]> = Arc::from(self.record_bytes(info)?);
        let mut cursor = Subrecords::new(&bytes, info.location.data_offset);

        cursor.collect_shared(&bytes, 0)
    }
}
