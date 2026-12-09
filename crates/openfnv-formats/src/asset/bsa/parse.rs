use std::fs::File;
use std::io::BufReader;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::asset::bsa::header::{BsaHeader, invalid, read_header};
use crate::asset::error::AssetError;
use crate::asset::io::{io_error, open_reader, read_exact, read_u8, read_u32, read_u64};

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

/// One folder from the folder-record table.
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
    /// Index into the parsed folder list.
    pub(crate) folder_index: usize,
    /// Hash of the root file name.
    pub(crate) hash: u64,
    /// Offset of the payload after any embedded-name prefix.
    pub(crate) payload_offset: u64,
    /// On-disk payload length, including the compressed-size word.
    pub(crate) payload_size: u32,
    /// Whether the payload is zlib-compressed.
    pub(crate) compressed: bool,
}

/// Everything read from the archive's header and record tables.
pub(crate) struct ParsedArchive {
    /// Header fields.
    pub(crate) header: BsaHeader,
    /// Folder records in archive order.
    pub(crate) folders: Vec<ParsedFolder>,
    /// File records in archive order.
    pub(crate) files: Vec<ParsedFile>,
    /// Root file names in archive order, empty when omitted.
    pub(crate) file_names: Vec<String>,
}

/// Reads the header and index tables from `path`.
pub(crate) fn parse(path: &Path) -> Result<ParsedArchive, AssetError> {
    let mut reader = open_reader(path)?;
    let header = read_header(&mut reader, path)?;
    let folders = read_folders(&mut reader, path, &header)?;
    let (folder_names, files) = read_file_blocks(&mut reader, path, &header, &folders)?;
    let file_names = read_file_name_table(&mut reader, path, &header)?;

    validate_folder_name_bytes(path, &header, &folder_names)?;

    let folders = folders
        .into_iter()
        .zip(folder_names)
        .map(|(folder, name)| ParsedFolder {
            hash: folder.hash,
            name,
        })
        .collect();

    let files = apply_embedded_names(&mut reader, path, &header, files)?;

    Ok(ParsedArchive {
        header,
        folders,
        files,
        file_names,
    })
}

fn read_folders(
    reader: &mut impl Read,
    path: &Path,
    header: &BsaHeader,
) -> Result<Vec<FolderRecord>, AssetError> {
    let mut folders = Vec::new();

    for _ in 0..header.folder_count {
        let hash = read_u64(reader, path)?;
        let file_count = read_u32(reader, path)?;
        let _record_offset = read_u32(reader, path)?;

        folders.push(FolderRecord { hash, file_count });
    }

    Ok(folders)
}

fn read_file_blocks(
    reader: &mut impl Read,
    path: &Path,
    header: &BsaHeader,
    folders: &[FolderRecord],
) -> Result<(Vec<Option<String>>, Vec<ParsedFile>), AssetError> {
    let mut names = Vec::new();
    let mut files = Vec::new();
    let mut seen_files = 0u32;

    for (folder_index, folder) in folders.iter().enumerate() {
        let name = read_folder_name(reader, path, header)?;
        names.push(name);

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
        return Err(invalid(path, "file count does not match folder records"));
    }

    Ok((names, files))
}

fn read_folder_name(
    reader: &mut impl Read,
    path: &Path,
    header: &BsaHeader,
) -> Result<Option<String>, AssetError> {
    if !header.folder_names() {
        return Ok(None);
    }

    // The length byte counts the trailing NUL, so a size of one is an empty
    // folder name and a size of zero cannot be terminated.
    let size = u32::from(read_u8(reader, path)?);
    if size == 0 {
        return Err(invalid(path, "zero-length folder name record"));
    }

    let mut bytes = vec![0u8; size as usize];
    read_exact(reader, path, &mut bytes)?;

    let Some((terminator, name)) = bytes.split_last() else {
        return Err(invalid(path, "truncated folder name"));
    };

    if *terminator != 0 {
        return Err(invalid(path, "folder name is not NUL terminated"));
    }

    Ok(Some(normalize_name(path, name)?))
}

fn read_file_name_table(
    reader: &mut BufReader<File>,
    path: &Path,
    header: &BsaHeader,
) -> Result<Vec<String>, AssetError> {
    if !header.file_names() {
        return Ok(Vec::new());
    }

    let position = reader
        .stream_position()
        .map_err(|source| io_error(path, source))?;
    let file_len = reader
        .get_ref()
        .metadata()
        .map_err(|source| io_error(path, source))?
        .len();
    let available = file_len.saturating_sub(position);

    if u64::from(header.file_name_bytes) > available {
        return Err(invalid(path, "file name table runs past end of archive"));
    }

    let mut bytes = vec![0u8; header.file_name_bytes as usize];
    read_exact(reader, path, &mut bytes)?;

    let mut names = Vec::new();
    let mut start = 0usize;

    for (index, byte) in bytes.iter().enumerate() {
        if *byte == 0 {
            names.push(normalize_name(path, &bytes[start..index])?);
            start = index.saturating_add(1);
        }
    }

    if names.len() != header.file_count as usize {
        return Err(invalid(path, "file name count does not match records"));
    }

    Ok(names)
}

fn apply_embedded_names(
    reader: &mut BufReader<File>,
    path: &Path,
    header: &BsaHeader,
    mut files: Vec<ParsedFile>,
) -> Result<Vec<ParsedFile>, AssetError> {
    if !header.embedded_names() {
        return Ok(files);
    }

    for file in &mut files {
        reader
            .seek(SeekFrom::Start(file.payload_offset))
            .map_err(|source| io_error(path, source))?;

        // The embedded name is a bstring: a byte length and that many bytes,
        // with no terminator. Its size is included in the record's size word.
        let name_len = u32::from(read_u8(reader, path)?);
        let prefix_len = name_len.saturating_add(1);

        if file.payload_size < prefix_len {
            return Err(invalid(
                path,
                "embedded name is larger than the file record",
            ));
        }

        file.payload_size = file.payload_size.saturating_sub(prefix_len);
        file.payload_offset = file.payload_offset.saturating_add(u64::from(prefix_len));
    }

    Ok(files)
}

fn validate_folder_name_bytes(
    path: &Path,
    header: &BsaHeader,
    names: &[Option<String>],
) -> Result<(), AssetError> {
    if !header.folder_names() {
        return Ok(());
    }

    let total: u32 = names
        .iter()
        .flatten()
        .map(|name| name.len() as u32 + 1)
        .sum();

    if total != header.folder_name_bytes {
        return Err(invalid(
            path,
            "folder name table length does not match header",
        ));
    }

    Ok(())
}

fn is_compressed(header: &BsaHeader, size_word: u32) -> bool {
    let toggled = size_word & SIZE_COMPRESSION_TOGGLE != 0;

    // The record bit is a toggle, not an absolute flag.
    toggled != header.compressed_default()
}

fn normalize_name(path: &Path, bytes: &[u8]) -> Result<String, AssetError> {
    let text = std::str::from_utf8(bytes).map_err(|_| invalid(path, "name is not UTF-8"))?;

    Ok(text.replace('/', "\\").to_ascii_lowercase())
}
