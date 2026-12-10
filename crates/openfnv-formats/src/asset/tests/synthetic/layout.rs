use std::fs;
use std::io::Write;
use std::path::Path;

use flate2::Compression;
use flate2::write::ZlibEncoder;

use crate::asset::hash::{file_hash, folder_hash};

use super::spec::{ArchiveSpec, FileSpec};

/// Header size for the 0x67/0x68 layout.
const HEADER_SIZE: usize = 0x24;

/// One folder or file record.
const RECORD_SIZE: usize = 16;

/// Archive-wide folder-name flag.
const FLAG_FOLDER_NAMES: u32 = 0x1;

/// Archive-wide file-name flag.
const FLAG_FILE_NAMES: u32 = 0x2;

/// Archive-wide compressed-by-default flag.
const FLAG_COMPRESSED: u32 = 0x4;

/// Archive-wide Xbox 360 flag.
const FLAG_XBOX: u32 = 0x40;

/// Archive-wide embedded-name flag.
const FLAG_EMBEDDED_NAMES: u32 = 0x100;

/// Per-record compression toggle.
const SIZE_COMPRESSION_TOGGLE: u32 = 0x4000_0000;

/// A folder group used while laying out records.
struct FolderGroup {
    /// Lower-case folder path.
    name: String,

    /// Indices into [`ArchiveSpec::files`], sorted by file hash.
    files: Vec<usize>,
}

/// Where one file payload goes.
struct Placement {
    /// Hash written into the file record.
    hash: u64,

    /// On-disk payload bytes, including embedded names and compression headers.
    stored_size: u32,

    /// Absolute offset of the payload.
    data_offset: u32,
}

/// Writes a synthetic archive to `path`.
pub(crate) fn write(path: &Path, spec: &ArchiveSpec) {
    let bytes = build(spec);
    fs::write(path, bytes).expect("write synthetic archive");
}

fn build(spec: &ArchiveSpec) -> Vec<u8> {
    let groups = group_folders(spec);
    let folder_name_bytes = folder_name_bytes(spec, &groups);
    let file_name_bytes = file_name_bytes(spec, &groups);
    let blocks_start = HEADER_SIZE + RECORD_SIZE * groups.len();
    let block_sizes: Vec<usize> = groups
        .iter()
        .map(|group| folder_block_size(spec, group))
        .collect();
    let names_start = blocks_start + block_sizes.iter().sum::<usize>();
    let data_start = names_start + file_name_bytes;
    let placements = place_files(spec, &groups, data_start);

    let mut out = Vec::new();
    write_header(spec, &groups, folder_name_bytes, file_name_bytes, &mut out);
    write_folder_records(&groups, blocks_start, &block_sizes, &mut out);
    write_blocks(spec, &groups, &placements, &mut out);
    write_file_names(spec, &groups, &mut out);
    write_file_data(spec, &groups, &mut out);
    out
}

fn group_folders(spec: &ArchiveSpec) -> Vec<FolderGroup> {
    let mut groups: Vec<FolderGroup> = Vec::new();

    for (index, file) in spec.files.iter().enumerate() {
        if let Some(group) = groups.iter_mut().find(|group| group.name == file.folder) {
            group.files.push(index);
        } else {
            groups.push(FolderGroup {
                name: file.folder.clone(),
                files: vec![index],
            });
        }
    }

    groups.sort_by_key(|group| folder_hash(&group.name));

    for group in &mut groups {
        group
            .files
            .sort_by_key(|index| file_hash(&spec.files[*index].name).unwrap_or(0));
    }

    groups
}

fn folder_name_bytes(spec: &ArchiveSpec, groups: &[FolderGroup]) -> usize {
    if !spec.folder_names {
        return 0;
    }

    groups.iter().map(|group| group.name.len() + 1).sum()
}

fn file_name_bytes(spec: &ArchiveSpec, groups: &[FolderGroup]) -> usize {
    if !spec.file_names {
        return 0;
    }

    groups
        .iter()
        .flat_map(|group| &group.files)
        .map(|index| spec.files[*index].name.len() + 1)
        .sum()
}

fn folder_block_size(spec: &ArchiveSpec, group: &FolderGroup) -> usize {
    let name_size = if spec.folder_names {
        // Length byte, name bytes, and the NUL terminator.
        group.name.len() + 2
    } else {
        0
    };

    name_size + RECORD_SIZE * group.files.len()
}

fn place_files(spec: &ArchiveSpec, groups: &[FolderGroup], data_start: usize) -> Vec<Placement> {
    let mut placements: Vec<Placement> = spec
        .files
        .iter()
        .map(|_| Placement {
            hash: 0,
            stored_size: 0,
            data_offset: 0,
        })
        .collect();
    let mut offset = data_start;

    for group in groups {
        for index in &group.files {
            let file = &spec.files[*index];
            let embedded = embedded_path_size(spec, group, file);
            let payload = payload_size(file);
            let stored_size = embedded + payload;
            let hash = if file.corrupt_hash {
                file_hash(&file.name).unwrap_or(0) ^ 0xFFFF_FFFF
            } else {
                file_hash(&file.name).unwrap_or(0)
            };

            placements[*index] = Placement {
                hash,
                stored_size: to_u32(stored_size),
                data_offset: to_u32(offset),
            };

            offset += stored_size;
        }
    }

    placements
}

fn embedded_path_size(spec: &ArchiveSpec, group: &FolderGroup, file: &FileSpec) -> usize {
    if !spec.embedded_names {
        return 0;
    }

    let path_len = if group.name.is_empty() {
        file.name.len()
    } else {
        group.name.len() + 1 + file.name.len()
    };

    // bstring length byte plus the name bytes.
    path_len + 1
}

fn payload_size(file: &FileSpec) -> usize {
    if file.compressed {
        // Compressed blocks always carry a four-byte uncompressed size.
        4 + compress(&file.data).len()
    } else {
        file.data.len()
    }
}

fn write_header(
    spec: &ArchiveSpec,
    groups: &[FolderGroup],
    folder_name_bytes: usize,
    file_name_bytes: usize,
    out: &mut Vec<u8>,
) {
    out.extend_from_slice(b"BSA\0");
    push_u32(out, spec.version);
    push_u32(out, to_u32(HEADER_SIZE));
    push_u32(out, archive_flags(spec));
    push_u32(out, to_u32(groups.len()));
    push_u32(out, to_u32(spec.files.len()));
    push_u32(out, to_u32(folder_name_bytes));
    push_u32(out, to_u32(file_name_bytes));
    push_u16(out, 0);
    push_u16(out, 0);
}

fn write_folder_records(
    groups: &[FolderGroup],
    blocks_start: usize,
    block_sizes: &[usize],
    out: &mut Vec<u8>,
) {
    let mut block_offset = blocks_start;

    for (group, block_size) in groups.iter().zip(block_sizes) {
        push_u64(out, folder_hash(&group.name));
        push_u32(out, to_u32(group.files.len()));
        push_u32(out, to_u32(block_offset));

        block_offset += block_size;
    }
}

fn write_blocks(
    spec: &ArchiveSpec,
    groups: &[FolderGroup],
    placements: &[Placement],
    out: &mut Vec<u8>,
) {
    for group in groups {
        if spec.folder_names {
            // bzstring length includes the NUL terminator.
            out.push(to_u8(group.name.len() + 1));
            out.extend_from_slice(group.name.as_bytes());
            out.push(0);
        }

        for index in &group.files {
            let placement = &placements[*index];
            push_u64(out, placement.hash);
            push_u32(out, size_word(spec, &spec.files[*index], placement));
            push_u32(out, placement.data_offset);
        }
    }
}

fn size_word(spec: &ArchiveSpec, file: &FileSpec, placement: &Placement) -> u32 {
    let toggle = file.compressed != spec.compress_default;

    if toggle {
        placement.stored_size | SIZE_COMPRESSION_TOGGLE
    } else {
        placement.stored_size
    }
}

fn write_file_names(spec: &ArchiveSpec, groups: &[FolderGroup], out: &mut Vec<u8>) {
    if !spec.file_names {
        return;
    }

    for group in groups {
        for index in &group.files {
            out.extend_from_slice(spec.files[*index].name.as_bytes());
            out.push(0);
        }
    }
}

fn write_file_data(spec: &ArchiveSpec, groups: &[FolderGroup], out: &mut Vec<u8>) {
    for group in groups {
        for index in &group.files {
            write_one_file_data(spec, group, &spec.files[*index], out);
        }
    }
}

fn write_one_file_data(
    spec: &ArchiveSpec,
    group: &FolderGroup,
    file: &FileSpec,
    out: &mut Vec<u8>,
) {
    if spec.embedded_names {
        out.push(to_u8(embedded_path_len(group, file)));
        out.extend_from_slice(embedded_path(group, file).as_bytes());
    }

    if file.compressed {
        push_u32(out, to_u32(file.data.len()));
        out.extend_from_slice(&compress(&file.data));
    } else {
        out.extend_from_slice(&file.data);
    }
}

fn embedded_path(group: &FolderGroup, file: &FileSpec) -> String {
    if group.name.is_empty() {
        file.name.clone()
    } else {
        format!("{}\\{}", group.name, file.name)
    }
}

fn embedded_path_len(group: &FolderGroup, file: &FileSpec) -> usize {
    if group.name.is_empty() {
        file.name.len()
    } else {
        group.name.len() + 1 + file.name.len()
    }
}

fn archive_flags(spec: &ArchiveSpec) -> u32 {
    let mut flags = 0;

    if spec.folder_names {
        flags |= FLAG_FOLDER_NAMES;
    }

    if spec.file_names {
        flags |= FLAG_FILE_NAMES;
    }

    if spec.compress_default {
        flags |= FLAG_COMPRESSED;
    }

    if spec.embedded_names {
        flags |= FLAG_EMBEDDED_NAMES;
    }

    if spec.xbox {
        flags |= FLAG_XBOX;
    }

    flags
}

fn compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).expect("compress test data");
    encoder.finish().expect("finish test compression")
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn to_u8(value: usize) -> u8 {
    u8::try_from(value).expect("test value fits in a byte")
}

fn to_u32(value: usize) -> u32 {
    u32::try_from(value).expect("test value fits in a word")
}
