use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

use crate::hash::{file_hash, folder_hash};

/// One file in a synthetic archive.
pub(crate) struct FileSpec {
    /// Folder path.
    pub(crate) folder: String,

    /// Root file name.
    pub(crate) name: String,

    /// Uncompressed contents.
    pub(crate) data: Vec<u8>,

    /// Whether the record is compressed.
    pub(crate) compressed: bool,
}

/// Builds a synthetic BSA without game assets.
pub(crate) struct Builder {
    /// Container version.
    pub(crate) version: u32,

    /// Store folder names.
    pub(crate) folder_names: bool,

    /// Store file names.
    pub(crate) file_names: bool,

    /// Archive-wide compression default.
    pub(crate) compressed_default: bool,

    /// Prefix every data block with its full path.
    pub(crate) embedded_names: bool,

    /// Mark the archive as Xbox 360.
    pub(crate) xbox: bool,

    /// Files in insertion order.
    pub(crate) files: Vec<FileSpec>,
}

impl Builder {
    /// Starts a version 0x68 archive with both name tables.
    pub(crate) fn new() -> Self {
        Self {
            version: 0x68,
            folder_names: true,
            file_names: true,
            compressed_default: false,
            embedded_names: false,
            xbox: false,
            files: Vec::new(),
        }
    }

    /// Adds an uncompressed file.
    pub(crate) fn file(self, folder: &str, name: &str, data: &[u8]) -> Self {
        self.with_file(folder, name, data, false)
    }

    /// Adds a compressed file.
    pub(crate) fn compressed_file(self, folder: &str, name: &str, data: &[u8]) -> Self {
        self.with_file(folder, name, data, true)
    }

    fn with_file(mut self, folder: &str, name: &str, data: &[u8], compressed: bool) -> Self {
        self.files.push(FileSpec {
            folder: folder.to_string(),
            name: name.to_string(),
            data: data.to_vec(),
            compressed,
        });
        self
    }

    /// Prefixes every data block with its full path.
    pub(crate) fn embedded_names(mut self) -> Self {
        self.embedded_names = true;
        self
    }

    /// Writes the archive bytes.
    pub(crate) fn write(&self) -> Vec<u8> {
        let folders = self.group_folders();
        let file_names = self.file_name_bytes(&folders);
        let block_size = self.folder_block_size(&folders);
        let records_size = 16 * folders.len();
        let name_start = 36 + records_size + block_size;
        let data_start = name_start + file_names.len();
        let header_folder_name_bytes = folders
            .iter()
            .map(|(name, _)| name.len() + 1)
            .sum::<usize>();
        let mut out = Vec::new();

        self.write_header(
            &mut out,
            &folders,
            header_folder_name_bytes,
            file_names.len(),
        );
        self.write_folder_records(&mut out, &folders, name_start);
        self.write_folder_blocks(&mut out, &folders, data_start);
        out.extend_from_slice(&file_names);
        out.extend_from_slice(&self.data_blocks(&folders));
        out
    }

    fn group_folders(&self) -> Vec<(String, Vec<&FileSpec>)> {
        let mut folders: Vec<(String, Vec<&FileSpec>)> = Vec::new();

        for file in &self.files {
            if let Some((_, files)) = folders.iter_mut().find(|(name, _)| name == &file.folder) {
                files.push(file);
            } else {
                folders.push((file.folder.clone(), vec![file]));
            }
        }

        folders
    }

    fn file_name_bytes(&self, folders: &[(String, Vec<&FileSpec>)]) -> Vec<u8> {
        if !self.file_names {
            return Vec::new();
        }

        let mut bytes = Vec::new();

        for (_, files) in folders {
            for file in files {
                bytes.extend_from_slice(file.name.as_bytes());
                bytes.push(0);
            }
        }

        bytes
    }

    fn folder_block_size(&self, folders: &[(String, Vec<&FileSpec>)]) -> usize {
        folders
            .iter()
            .map(|(name, files)| {
                let name_size = if self.folder_names { name.len() + 2 } else { 0 };
                name_size + 16 * files.len()
            })
            .sum()
    }

    fn data_blocks(&self, folders: &[(String, Vec<&FileSpec>)]) -> Vec<u8> {
        let mut out = Vec::new();

        for (folder, files) in folders {
            for file in files {
                out.extend_from_slice(&self.data_block(folder, file));
            }
        }

        out
    }

    fn data_block(&self, folder: &str, file: &FileSpec) -> Vec<u8> {
        let payload = if file.compressed {
            compress(&file.data)
        } else {
            file.data.clone()
        };

        if !self.embedded_names {
            return payload;
        }

        let path = if folder.is_empty() {
            file.name.clone()
        } else {
            format!("{folder}\\{}", file.name)
        };
        let mut block = vec![path.len() as u8];
        block.extend_from_slice(path.as_bytes());
        block.extend_from_slice(&payload);
        block
    }

    fn write_header(
        &self,
        out: &mut Vec<u8>,
        folders: &[(String, Vec<&FileSpec>)],
        folder_name_bytes: usize,
        file_name_bytes: usize,
    ) {
        out.extend_from_slice(b"BSA\0");
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&0x24u32.to_le_bytes());
        out.extend_from_slice(&self.flags().to_le_bytes());
        out.extend_from_slice(&(folders.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.files.len() as u32).to_le_bytes());
        out.extend_from_slice(&(folder_name_bytes as u32).to_le_bytes());
        out.extend_from_slice(&(file_name_bytes as u32).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
    }

    fn flags(&self) -> u32 {
        let mut flags = 0u32;

        if self.folder_names {
            flags |= 0x1;
        }

        if self.file_names {
            flags |= 0x2;
        }

        if self.compressed_default {
            flags |= 0x4;
        }

        if self.embedded_names {
            flags |= 0x100;
        }

        if self.xbox {
            flags |= 0x40;
        }

        flags
    }

    fn write_folder_records(
        &self,
        out: &mut Vec<u8>,
        folders: &[(String, Vec<&FileSpec>)],
        name_start: usize,
    ) {
        let mut name_offset = name_start;

        for (folder, files) in folders {
            out.extend_from_slice(&folder_hash(folder).to_le_bytes());
            out.extend_from_slice(&(files.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name_offset as u32).to_le_bytes());
            name_offset += files.iter().map(|file| file.name.len() + 1).sum::<usize>();
        }
    }

    fn write_folder_blocks(
        &self,
        out: &mut Vec<u8>,
        folders: &[(String, Vec<&FileSpec>)],
        data_start: usize,
    ) {
        let mut data_offset = data_start;

        for (folder, files) in folders {
            if self.folder_names {
                out.push((folder.len() + 1) as u8);
                out.extend_from_slice(folder.as_bytes());
                out.push(0);
            }

            for file in files {
                let block_len = self.data_block(folder, file).len() as u32;
                let toggle = if file.compressed != self.compressed_default {
                    0x4000_0000
                } else {
                    0
                };
                let hash = file_hash(&file.name).expect("file hash");
                out.extend_from_slice(&hash.to_le_bytes());
                out.extend_from_slice(&(block_len | toggle).to_le_bytes());
                out.extend_from_slice(&(data_offset as u32).to_le_bytes());
                data_offset += block_len as usize;
            }
        }
    }
}

fn compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).expect("compress");

    let compressed = encoder.finish().expect("finish");
    let mut block = Vec::with_capacity(4 + compressed.len());
    block.extend_from_slice(&(data.len() as u32).to_le_bytes());
    block.extend_from_slice(&compressed);
    block
}
