//! Parsing of folder records, file records and the name tables.

use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};
use std::path::Path;

use crate::archive::header::Header;
use crate::archive::read::{read_bytes, read_u8, read_u32, read_u64};
use crate::error::BsaError;

/// Per-file compression toggle in the size word.
const SIZE_COMPRESSION_TOGGLE: u32 = 0x4000_0000;

/// Secondary-archive marker in the size word.
const SIZE_SECONDARY_ARCHIVE: u32 = 0x8000_0000;

/// Low 30 bits of the size word hold the on-disk payload length.
const SIZE_MASK: u32 = !(SIZE_COMPRESSION_TOGGLE | SIZE_SECONDARY_ARCHIVE);

/// Secondary-archive marker in the offset word.
const OFFSET_SECONDARY_ARCHIVE: u32 = 0x8000_0000;

/// Data offsets use the low 31 bits.
const OFFSET_MASK: u32 = !OFFSET_SECONDARY_ARCHIVE;

/// Upper bound on folder records accepted from one archive header.
///
/// The header stores a 32-bit count; the limit bounds the folder table and its
/// per-folder name vector before any record is read. Archives declaring more
/// are rejected as invalid.
const MAX_FOLDERS: u32 = 1_000_000;

/// Upper bound on file records accepted from one archive header.
///
/// The header stores a 32-bit count; the limit bounds the file-record table,
/// file-name split table and embedded-name walk before allocation.
const MAX_FILES: u32 = 10_000_000;

/// Bytes in one fixed folder record: hash, file count and ignored name offset.
const FOLDER_RECORD_BYTES: u64 = 16;

/// Bytes in one fixed file record: hash, size word and data offset.
const FILE_RECORD_BYTES: u64 = 16;

/// Bytes in the one-byte length prefix before each stored folder name.
const FOLDER_NAME_LENGTH_BYTES: u64 = 1;

/// Bytes in the one-byte length prefix before an embedded file path.
const EMBEDDED_NAME_LENGTH_BYTES: u32 = 1;

/// Folder record read from the BSA folder-record table.
///
/// Each record stores the canonical folder hash and the count of immediately
/// following file records belonging to that folder.
struct FolderRecord {
    /// Hash of the canonical folder path.
    hash: u64,

    /// Number of file records in its block.
    file_count: u32,
}

/// A folder plus its optional name from the name table.
pub(crate) struct ParsedFolder {
    /// Hash of the canonical folder path.
    pub(crate) hash: u64,

    /// Lower-case folder path when names are present.
    pub(crate) name: Option<String>,
}

/// One file record resolved from the archive tables.
pub(crate) struct ParsedFile {
    /// Owning folder index in the parsed archive folder list.
    ///
    /// The index points at the folder whose hash and name came from the archive
    /// folder table.
    pub(crate) folder_index: usize,

    /// Hash of the root file name.
    pub(crate) hash: u64,

    /// Offset of the payload after any embedded-name prefix.
    pub(crate) payload_offset: u64,

    /// On-disk payload length, including the compressed-size word.
    pub(crate) payload_size: u32,

    /// Whether the stored payload is a zlib stream preceded by a size word.
    pub(crate) compressed: bool,
}

/// Everything read from the archive's header and record tables.
pub(crate) struct ParsedArchive {
    /// Decoded header that owns the table offsets used by the parser.
    pub(crate) header: Header,

    /// Folder records in archive order.
    pub(crate) folders: Vec<ParsedFolder>,

    /// File records in archive order.
    pub(crate) files: Vec<ParsedFile>,

    /// Root file names in archive order, empty when omitted.
    pub(crate) file_names: Vec<String>,
}

impl ParsedArchive {
    /// Reads the header and index tables from `path`.
    pub(crate) fn parse(path: &Path) -> Result<Self, BsaError> {
        let file = File::open(path).map_err(|source| BsaError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let mut reader = BufReader::new(file);
        let file_len = reader
            .get_ref()
            .metadata()
            .map_err(|source| BsaError::Io {
                path: path.to_path_buf(),
                source,
            })?
            .len();
        let header = Header::read(&mut reader, path)?;
        validate_counts(path, &header, file_len)?;

        let folders = read_folders(&mut reader, path, &header)?;
        let blocks = read_file_blocks(&mut reader, path, &header, &folders)?;
        let file_names = read_file_name_table(&mut reader, path, &header)?;
        validate_folder_name_bytes(path, &header, &blocks.folder_names)?;

        let folders = folders
            .into_iter()
            .zip(blocks.folder_names)
            .map(|(folder, name)| ParsedFolder {
                hash: folder.hash,
                name,
            })
            .collect();

        let files = apply_embedded_names(&mut reader, path, &header, blocks.files)?;

        Ok(Self {
            header,
            folders,
            files,
            file_names,
        })
    }
}

/// Rejects impossible folder and file counts and tables that cannot fit.
fn validate_counts(path: &Path, header: &Header, file_len: u64) -> Result<(), BsaError> {
    if header.folder_count > MAX_FOLDERS {
        return Err(BsaError::invalid(path, "too many folder records"));
    }

    if header.file_count > MAX_FILES {
        return Err(BsaError::invalid(path, "too many file records"));
    }

    let folder_names = if header.folder_names() {
        u64::from(header.folder_count)
            .saturating_mul(FOLDER_NAME_LENGTH_BYTES)
            .saturating_add(u64::from(header.folder_name_bytes))
    } else {
        0
    };
    let file_names = if header.file_names() {
        u64::from(header.file_name_bytes)
    } else {
        0
    };
    let minimum = u64::from(header.folder_count)
        .saturating_mul(FOLDER_RECORD_BYTES)
        .saturating_add(folder_names)
        .saturating_add(u64::from(header.file_count).saturating_mul(FILE_RECORD_BYTES))
        .saturating_add(file_names)
        .saturating_add(u64::from(crate::archive::header::HEADER_SIZE));

    if minimum > file_len {
        return Err(BsaError::invalid(
            path,
            "record tables run past end of archive",
        ));
    }

    Ok(())
}

/// Reads the fixed folder records; the stored name offset is ignored because
/// names are walked in table order.
fn read_folders(
    reader: &mut impl std::io::Read,
    path: &Path,
    header: &Header,
) -> Result<Vec<FolderRecord>, BsaError> {
    let mut folders = Vec::with_capacity(header.folder_count as usize);

    for _ in 0..header.folder_count {
        let hash = read_u64(reader, path)?;
        let file_count = read_u32(reader, path)?;
        let _name_offset = read_u32(reader, path)?;
        folders.push(FolderRecord { hash, file_count });
    }

    Ok(folders)
}

/// Folder names and file records read together from the record tables.
struct FileBlocks {
    /// Folder names in archive order; `None` when the archive omits names.
    folder_names: Vec<Option<String>>,

    /// File records in archive order with resolved payload metadata.
    files: Vec<ParsedFile>,
}

/// Reads each folder name and its file records.
fn read_file_blocks(
    reader: &mut impl std::io::Read,
    path: &Path,
    header: &Header,
    folders: &[FolderRecord],
) -> Result<FileBlocks, BsaError> {
    let mut names = Vec::with_capacity(folders.len());
    let mut files = Vec::with_capacity(header.file_count as usize);
    let mut seen_files = 0u32;

    for (folder_index, folder) in folders.iter().enumerate() {
        names.push(read_folder_name(reader, path, header)?);

        for _ in 0..folder.file_count {
            let hash = read_u64(reader, path)?;
            let size_word = read_u32(reader, path)?;
            let data_offset = read_u32(reader, path)?;

            files.push(ParsedFile {
                folder_index,
                hash,
                payload_offset: u64::from(data_offset & OFFSET_MASK),
                payload_size: size_word & SIZE_MASK,
                compressed: is_compressed(header, size_word),
            });
        }

        seen_files = seen_files.saturating_add(folder.file_count);
    }

    if seen_files != header.file_count {
        return Err(BsaError::invalid(
            path,
            "file count does not match folder records",
        ));
    }

    Ok(FileBlocks {
        folder_names: names,
        files,
    })
}

/// Reads one length-prefixed folder name when names are present.
fn read_folder_name(
    reader: &mut impl std::io::Read,
    path: &Path,
    header: &Header,
) -> Result<Option<String>, BsaError> {
    if !header.folder_names() {
        return Ok(None);
    }

    let size = u32::from(read_u8(reader, path)?);

    if size == 0 {
        return Ok(Some(String::new()));
    }

    let bytes = read_bytes(reader, path, size)?;

    let Some((terminator, name)) = bytes.split_last() else {
        return Err(BsaError::invalid(path, "truncated folder name"));
    };

    if *terminator != 0 {
        return Err(BsaError::invalid(path, "folder name is not NUL terminated"));
    }

    Ok(Some(normalize_name(path, name)?))
}

/// Reads the NUL-terminated file-name table when names are present.
fn read_file_name_table(
    reader: &mut impl std::io::Read,
    path: &Path,
    header: &Header,
) -> Result<Vec<String>, BsaError> {
    if !header.file_names() {
        return Ok(Vec::new());
    }

    let bytes = read_bytes(reader, path, header.file_name_bytes)?;

    split_file_names(path, &bytes, header.file_count)?
        .into_iter()
        .map(|name| normalize_name(path, name))
        .collect()
}

/// Splits a file-name table into exactly `count` NUL-terminated names.
///
/// Retail archives can pad the table with extra NUL bytes after the last name.
fn split_file_names<'a>(
    path: &Path,
    bytes: &'a [u8],
    count: u32,
) -> Result<Vec<&'a [u8]>, BsaError> {
    let count = count as usize;

    if count > bytes.len() {
        return Err(BsaError::invalid(path, "file name table is truncated"));
    }

    let mut names = Vec::with_capacity(count);
    let mut start = 0usize;

    for _ in 0..count {
        let remaining = bytes.get(start..).unwrap_or_default();

        let Some(length) = remaining.iter().position(|byte| *byte == 0) else {
            return Err(BsaError::invalid(path, "file name table is truncated"));
        };

        let end = start.saturating_add(length);
        names.push(&bytes[start..end]);
        start = end.saturating_add(1);
    }

    if bytes
        .get(start..)
        .unwrap_or_default()
        .iter()
        .any(|byte| *byte != 0)
    {
        return Err(BsaError::invalid(
            path,
            "file name table has data after the last name",
        ));
    }

    Ok(names)
}

/// Removes each embedded path prefix from its payload offset.
fn apply_embedded_names(
    reader: &mut (impl std::io::Read + Seek),
    path: &Path,
    header: &Header,
    mut files: Vec<ParsedFile>,
) -> Result<Vec<ParsedFile>, BsaError> {
    if !header.embedded_names() {
        return Ok(files);
    }

    for file in &mut files {
        reader
            .seek(SeekFrom::Start(file.payload_offset))
            .map_err(|source| BsaError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        let name_len = u32::from(read_u8(reader, path)?);
        let prefix_len = name_len.saturating_add(EMBEDDED_NAME_LENGTH_BYTES);

        if file.payload_size < prefix_len {
            return Err(BsaError::invalid(
                path,
                "embedded name is larger than the file record",
            ));
        }

        file.payload_size = file.payload_size.saturating_sub(prefix_len);
        file.payload_offset = file.payload_offset.saturating_add(u64::from(prefix_len));
    }

    Ok(files)
}

/// Checks the declared folder-name byte total: each name contributes its text
/// length plus the NUL byte.
fn validate_folder_name_bytes(
    path: &Path,
    header: &Header,
    names: &[Option<String>],
) -> Result<(), BsaError> {
    if !header.folder_names() {
        return Ok(());
    }

    let total: u32 = names
        .iter()
        .flatten()
        .map(|name| name.len() as u32 + 1)
        .sum();

    if total != header.folder_name_bytes {
        return Err(BsaError::invalid(
            path,
            "folder name table length does not match header",
        ));
    }

    Ok(())
}

/// Resolves the per-file compression toggle against the archive default.
fn is_compressed(header: &Header, size_word: u32) -> bool {
    let toggled = size_word & SIZE_COMPRESSION_TOGGLE != 0;

    toggled != header.compressed_default()
}

/// Converts a stored name to the canonical lowercase namespace.
fn normalize_name(path: &Path, bytes: &[u8]) -> Result<String, BsaError> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| BsaError::invalid(path, "name is not UTF-8"))?;

    Ok(text.replace('/', "\\").to_ascii_lowercase())
}

#[cfg(test)]
mod tests;
