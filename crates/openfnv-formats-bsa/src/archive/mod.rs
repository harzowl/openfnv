//! The indexed archive: header data, folder and file lookup, and on-demand reads.

pub(crate) mod hash;
pub(crate) mod header;
pub(crate) mod parse;
pub(crate) mod path;
pub(crate) mod read;

use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use flate2::read::ZlibDecoder;

use crate::archive::hash::path_hashes;
use crate::archive::header::Header;
use crate::archive::parse::{ParsedArchive, parse};
use crate::archive::path::ArchivePath;
use crate::error::{BsaError, invalid};

/// The record's zlib stream begins with the uncompressed size.
const COMPRESSED_SIZE_BYTES: u32 = 4;

/// Hash pair that identifies a folder/file entry inside one archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PathKey {
    /// Hash of the folder path.
    folder: u64,

    /// Hash of the root file name.
    file: u64,
}

/// Metadata needed to read one archived file.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Lower-case folder name when the archive stores names.
    folder_name: Option<String>,

    /// Lower-case root file name when the archive stores names.
    file_name: Option<String>,

    /// Offset of the payload after any embedded-name prefix.
    payload_offset: u64,

    /// On-disk payload length, including the compressed-size word.
    payload_size: u32,

    /// Whether the stored payload is a zlib stream preceded by a size word.
    compressed: bool,
}

impl Entry {
    /// Display name only when the folder-name flag is set; hash-only archives
    /// return `None`.
    #[must_use]
    pub fn folder_name(&self) -> Option<&str> {
        self.folder_name.as_deref()
    }

    /// Root name only when the file-name flag is set; hash-only archives return
    /// `None`.
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        self.file_name.as_deref()
    }

    /// Returns the on-disk payload length, including a compressed-size word.
    #[must_use]
    pub const fn payload_size(&self) -> u32 {
        self.payload_size
    }

    /// Whether [`Archive::read_entry`] inflates the payload before returning it.
    #[must_use]
    pub const fn compressed(&self) -> bool {
        self.compressed
    }

    /// Rebuilds the canonical path when both name-table names are present.
    fn path(&self) -> Option<ArchivePath> {
        let folder = self.folder_name.as_deref()?;
        let file = self.file_name.as_deref()?;
        let joined = if folder.is_empty() {
            file.to_string()
        } else {
            format!("{folder}\\{file}")
        };

        ArchivePath::parse(&joined).ok()
    }
}

/// An immutable BSA index with on-demand reads.
pub struct Archive {
    /// Archive location for diagnostics and reads.
    path: PathBuf,

    /// Header fields retained for diagnostics.
    header: Header,

    /// One index for the whole archive, keyed by the two hashes.
    entries: HashMap<PathKey, Vec<Entry>>,
}

impl Archive {
    /// Parses the header and record tables and builds the archive's index.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, BsaError> {
        let path = path.as_ref().to_path_buf();
        let parsed = parse(&path)?;
        let entries = build_entries(&parsed);

        Ok(Self {
            path,
            header: parsed.header,
            entries,
        })
    }

    /// Path used for diagnostics and reopened for every read.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// On-disk version word; `0x68` is the Fallout: New Vegas version and the
    /// newest this reader accepts.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.header.version
    }

    /// Header bits naming the asset kinds the archive holds; retained for
    /// diagnostics and never consulted while reading.
    #[must_use]
    pub const fn content_flags(&self) -> u16 {
        self.header.content_flags
    }

    /// Finds an entry, verifying stored names when the archive has them.
    #[must_use]
    pub fn find(&self, path: &ArchivePath) -> Option<&Entry> {
        let (folder, file) = path_hashes(path)?;
        let candidates = self.entries.get(&PathKey { folder, file })?;
        let mut unnamed = None;

        for entry in candidates {
            match (&entry.folder_name, &entry.file_name) {
                (Some(folder_name), Some(file_name))
                    if folder_name == path.folder() && file_name == path.file_name() =>
                {
                    return Some(entry);
                }
                (Some(_), Some(_)) => {}
                _ => unnamed = Some(entry),
            }
        }

        unnamed
    }

    /// Reads and, when needed, decompresses one entry by canonical path.
    pub fn read(&self, path: &ArchivePath) -> Result<Vec<u8>, BsaError> {
        let entry = self.find(path).ok_or_else(|| BsaError::NotFound {
            path: path.as_str().to_string(),
        })?;

        self.read_entry(entry)
    }

    /// Reads a previously found entry; compressed payloads are inflated against
    /// their declared size.
    pub fn read_entry(&self, entry: &Entry) -> Result<Vec<u8>, BsaError> {
        let mut file = self.open_at(entry.payload_offset)?;
        let file_len = file
            .metadata()
            .map_err(|source| BsaError::Io {
                path: self.path.clone(),
                source,
            })?
            .len();

        if entry
            .payload_offset
            .saturating_add(u64::from(entry.payload_size))
            > file_len
        {
            return Err(invalid(&self.path, "file data runs past end of archive"));
        }

        let mut payload = vec![0u8; entry.payload_size as usize];
        file.read_exact(&mut payload)
            .map_err(|source| BsaError::Io {
                path: self.path.clone(),
                source,
            })?;

        if entry.compressed {
            decompress(&self.path, &payload)
        } else {
            Ok(payload)
        }
    }

    /// Returns the inflated length, reading the four-byte size word for
    /// compressed entries.
    pub fn uncompressed_size(&self, entry: &Entry) -> Result<u64, BsaError> {
        if !entry.compressed {
            return Ok(u64::from(entry.payload_size));
        }

        let mut file = self.open_at(entry.payload_offset)?;

        let mut bytes = [0u8; 4];
        file.read_exact(&mut bytes).map_err(|source| BsaError::Io {
            path: self.path.clone(),
            source,
        })?;

        Ok(u64::from(u32::from_le_bytes(bytes)))
    }

    /// Opens the archive file and seeks to one byte offset.
    fn open_at(&self, offset: u64) -> Result<File, BsaError> {
        let mut file = File::open(&self.path).map_err(|source| BsaError::Io {
            path: self.path.clone(),
            source,
        })?;
        file.seek(SeekFrom::Start(offset))
            .map_err(|source| BsaError::Io {
                path: self.path.clone(),
                source,
            })?;
        Ok(file)
    }

    /// Returns every named file in the archive, sorted by path.
    #[must_use]
    pub fn list_all(&self) -> Vec<ArchivePath> {
        let mut out = BTreeSet::new();
        self.collect(None, true, &mut out);
        out.into_iter().collect()
    }

    /// Returns every named file directly inside `folder`.
    #[must_use]
    pub fn list(&self, folder: &ArchivePath) -> Vec<ArchivePath> {
        let mut out = BTreeSet::new();
        self.collect(Some(folder), false, &mut out);
        out.into_iter().collect()
    }

    /// Returns every named file at or below `folder`.
    #[must_use]
    pub fn list_recursive(&self, folder: &ArchivePath) -> Vec<ArchivePath> {
        let mut out = BTreeSet::new();
        self.collect(Some(folder), true, &mut out);
        out.into_iter().collect()
    }

    /// Collects paths under a folder, optionally including nested folders.
    fn collect(
        &self,
        folder: Option<&ArchivePath>,
        recursive: bool,
        out: &mut BTreeSet<ArchivePath>,
    ) {
        for entries in self.entries.values() {
            for entry in entries {
                let Some(path) = entry.path() else {
                    continue;
                };

                if let Some(folder) = folder {
                    let matches = if recursive {
                        is_under(&path, folder)
                    } else {
                        path.parent().as_ref() == Some(folder)
                    };

                    if !matches {
                        continue;
                    }
                }

                out.insert(path);
            }
        }
    }
}

/// Groups parsed files by their folder and file hashes.
fn build_entries(parsed: &ParsedArchive) -> HashMap<PathKey, Vec<Entry>> {
    let mut entries: HashMap<PathKey, Vec<Entry>> = HashMap::new();

    for (index, file) in parsed.files.iter().enumerate() {
        if file.hash == 0 {
            continue;
        }

        if file.compressed && file.payload_size < COMPRESSED_SIZE_BYTES {
            continue;
        }

        let Some(folder) = parsed.folders.get(file.folder_index) else {
            continue;
        };

        let key = PathKey {
            folder: folder.hash,
            file: file.hash,
        };
        let entry = Entry {
            folder_name: folder.name.clone(),
            file_name: parsed.file_names.get(index).cloned(),
            payload_offset: file.payload_offset,
            payload_size: file.payload_size,
            compressed: file.compressed,
        };

        entries.entry(key).or_default().push(entry);
    }

    entries
}

/// Inflates one compressed payload and checks its declared size.
fn decompress(path: &Path, payload: &[u8]) -> Result<Vec<u8>, BsaError> {
    let Some((size_bytes, compressed)) = payload.split_first_chunk::<4>() else {
        return Err(invalid(path, "compressed record is too small"));
    };

    let expected = u64::from(u32::from_le_bytes(*size_bytes));
    let decoder = ZlibDecoder::new(compressed);
    let mut output = Vec::new();

    decoder
        .take(expected.saturating_add(1))
        .read_to_end(&mut output)
        .map_err(|source| BsaError::Decompress {
            path: path.to_path_buf(),
            source,
        })?;

    if output.len() as u64 != expected {
        return Err(BsaError::SizeMismatch {
            path: path.to_path_buf(),
            expected,
            actual: output.len() as u64,
        });
    }

    Ok(output)
}

/// Returns whether a path is the folder itself or a descendant.
fn is_under(path: &ArchivePath, folder: &ArchivePath) -> bool {
    path.as_str() == folder.as_str()
        || path
            .as_str()
            .strip_prefix(folder.as_str())
            .is_some_and(|rest| rest.starts_with('\\'))
}
