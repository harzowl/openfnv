use std::collections::{BTreeSet, HashMap};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use flate2::read::ZlibDecoder;

use crate::asset::bsa::header::BsaHeader;
use crate::asset::bsa::parse::{ParsedArchive, parse};
use crate::asset::error::AssetError;
use crate::asset::hash::path_hashes;
use crate::asset::io::{io_error, open_reader, read_error};
use crate::asset::path::AssetPath;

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
pub(crate) struct ArchiveEntry {
    /// Lower-case folder name when the archive stores names.
    folder_name: Option<String>,

    /// Lower-case root file name when the archive stores names.
    file_name: Option<String>,

    /// Offset of the payload after any embedded-name prefix.
    payload_offset: u64,

    /// On-disk payload length, including the compressed-size word.
    payload_size: u32,

    /// Whether the payload is zlib-compressed.
    compressed: bool,
}

impl ArchiveEntry {
    /// Returns whether the payload is compressed.
    pub(crate) const fn compressed(&self) -> bool {
        self.compressed
    }

    /// Rebuilds the canonical path when both name-table names are present.
    fn path(&self) -> Option<AssetPath> {
        let folder = self.folder_name.as_deref()?;
        let file = self.file_name.as_deref()?;
        let joined = if folder.is_empty() {
            file.to_string()
        } else {
            format!("{folder}\\{file}")
        };

        AssetPath::parse(&joined).ok()
    }
}

/// An immutable BSA index with on-demand reads.
pub(crate) struct BsaArchive {
    /// Archive location for diagnostics and reads.
    path: PathBuf,

    /// Header fields retained for lookups.
    header: BsaHeader,

    /// One index for the whole archive, keyed by the two hashes.
    entries: HashMap<PathKey, Vec<ArchiveEntry>>,
}

impl BsaArchive {
    /// Parses the header and record tables and builds the archive's index.
    pub(crate) fn load(path: &Path) -> Result<Self, AssetError> {
        let parsed = parse(path)?;
        let entries = build_entries(path, &parsed);

        Ok(Self {
            path: path.to_path_buf(),
            header: parsed.header,
            entries,
        })
    }

    /// Returns the archive location.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the archive's declared content-type flags.
    pub(crate) const fn content_flags(&self) -> u16 {
        self.header.content_flags
    }

    /// Finds an entry, verifying stored names when the archive has them.
    pub(crate) fn find(&self, path: &AssetPath) -> Option<&ArchiveEntry> {
        let (folder, file) = path_hashes(path)?;
        let key = PathKey { folder, file };
        let candidates = self.entries.get(&key)?;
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

        // Without a name table the hash is the only evidence available.
        unnamed
    }

    /// Reads and, when needed, decompresses one entry.
    pub(crate) fn read(&self, entry: &ArchiveEntry) -> Result<Vec<u8>, AssetError> {
        let mut reader = open_reader(&self.path)?;
        reader
            .seek(SeekFrom::Start(entry.payload_offset))
            .map_err(|source| io_error(&self.path, source))?;

        let mut payload = vec![0u8; entry.payload_size as usize];
        reader.read_exact(&mut payload).map_err(|source| {
            read_error(&self.path, source, "file data runs past end of archive")
        })?;

        if entry.compressed {
            decompress(&self.path, &payload)
        } else {
            Ok(payload)
        }
    }

    /// Returns the uncompressed size for diagnostics.
    pub(crate) fn uncompressed_size(&self, entry: &ArchiveEntry) -> u64 {
        if !entry.compressed {
            return u64::from(entry.payload_size);
        }

        self.read_compressed_size(entry)
            .unwrap_or_else(|| u64::from(entry.payload_size))
    }

    /// Adds every named file directly inside `dir` to `out`.
    pub(crate) fn list(&self, dir: &AssetPath, out: &mut BTreeSet<AssetPath>) {
        self.collect(dir, false, out);
    }

    /// Adds every named file at or below `dir` to `out`.
    pub(crate) fn list_recursive(&self, dir: &AssetPath, out: &mut BTreeSet<AssetPath>) {
        self.collect(dir, true, out);
    }

    /// Adds named files under `dir`, recursively when `recursive` is set.
    fn collect(&self, dir: &AssetPath, recursive: bool, out: &mut BTreeSet<AssetPath>) {
        for entries in self.entries.values() {
            for entry in entries {
                let Some(path) = entry.path() else {
                    continue;
                };

                let matches = if recursive {
                    is_under(&path, dir)
                } else {
                    path.parent().as_ref() == Some(dir)
                };

                if matches {
                    out.insert(path);
                }
            }
        }
    }

    fn read_compressed_size(&self, entry: &ArchiveEntry) -> Option<u64> {
        let mut reader = open_reader(&self.path).ok()?;
        reader.seek(SeekFrom::Start(entry.payload_offset)).ok()?;

        let mut bytes = [0u8; COMPRESSED_SIZE_BYTES as usize];
        reader.read_exact(&mut bytes).ok()?;

        Some(u64::from(u32::from_le_bytes(bytes)))
    }
}

fn build_entries(path: &Path, parsed: &ParsedArchive) -> HashMap<PathKey, Vec<ArchiveEntry>> {
    let mut entries: HashMap<PathKey, Vec<ArchiveEntry>> = HashMap::new();

    for (index, file) in parsed.files.iter().enumerate() {
        if file.hash == 0 {
            tracing::warn!(archive = %path.display(), "skipping record with a zero name hash");
            continue;
        }

        // An uncompressed zero-size record is a valid empty file. A compressed
        // one still needs its four-byte size word.
        if file.compressed && file.payload_size < COMPRESSED_SIZE_BYTES {
            tracing::warn!(archive = %path.display(), "skipping compressed record without a size word");
            continue;
        }

        let Some(folder) = parsed.folders.get(file.folder_index) else {
            continue;
        };

        let key = PathKey {
            folder: folder.hash,
            file: file.hash,
        };

        let entry = ArchiveEntry {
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

fn decompress(path: &Path, payload: &[u8]) -> Result<Vec<u8>, AssetError> {
    let Some((size_bytes, compressed)) = payload.split_first_chunk::<4>() else {
        return Err(AssetError::InvalidArchive {
            path: path.to_path_buf(),
            reason: "compressed record is too small",
        });
    };

    let expected = u64::from(u32::from_le_bytes(*size_bytes));
    let decoder = ZlibDecoder::new(compressed);
    let mut output = Vec::new();

    // Cap the decoder at one byte over the declared size so a corrupt stream
    // cannot expand without bound.
    decoder
        .take(expected.saturating_add(1))
        .read_to_end(&mut output)
        .map_err(|source| AssetError::Decompression {
            path: path.to_path_buf(),
            source,
        })?;

    if output.len() as u64 != expected {
        return Err(AssetError::SizeMismatch {
            path: path.to_path_buf(),
            expected,
            actual: output.len() as u64,
        });
    }

    Ok(output)
}

/// Returns whether `path` lies below `dir` in the asset tree.
fn is_under(path: &AssetPath, dir: &AssetPath) -> bool {
    let mut current = path.parent();

    while let Some(parent) = current {
        if &parent == dir {
            return true;
        }

        current = parent.parent();
    }

    false
}
