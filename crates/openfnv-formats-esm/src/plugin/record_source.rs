//! Seek-based reader for deferred record payloads in one plugin file.

use std::borrow::Cow;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::error::{EsmError, Result};
use crate::plugin::{RecordInfo, parse_subrecords, record_range};
use crate::record::compression::record_data;
use crate::record::subrecord::Subrecord;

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

    /// Reads and decompresses one indexed record from disk.
    fn record_data(&mut self, info: &RecordInfo) -> Result<Cow<'static, [u8]>> {
        let (start, end) = record_range(info)?;
        let mut stored = vec![0u8; end - start];

        self.file
            .seek(SeekFrom::Start(start as u64))
            .and_then(|_| self.file.read_exact(&mut stored))
            .map_err(|source| EsmError::Io {
                path: self.path.clone(),
                source,
            })?;

        Ok(
            record_data(&stored, info.flags.is_compressed(), info.offset)?
                .into_owned()
                .into(),
        )
    }

    /// Returns every subrecord of one deferred record.
    pub fn subrecords(&mut self, info: &RecordInfo) -> Result<Vec<Subrecord>> {
        let data = self.record_data(info)?;

        parse_subrecords(&data, info.data_offset)
    }
}
