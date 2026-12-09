/// One file to place in a synthetic archive.
pub(crate) struct FileSpec {
    /// Lower-case folder path.
    pub(crate) folder: String,

    /// Lower-case root file name.
    pub(crate) name: String,

    /// Uncompressed contents.
    pub(crate) data: Vec<u8>,

    /// Whether this file is compressed.
    pub(crate) compressed: bool,

    /// Write a hash that does not match the name.
    pub(crate) corrupt_hash: bool,
}

/// A synthetic archive and its writer options.
pub(crate) struct ArchiveSpec {
    /// Container version.
    pub(crate) version: u32,

    /// Include folder names.
    pub(crate) folder_names: bool,

    /// Include file names.
    pub(crate) file_names: bool,

    /// Compress files by default.
    pub(crate) compress_default: bool,

    /// Prefix data blocks with the full path.
    pub(crate) embedded_names: bool,

    /// Mark the archive as Xbox 360.
    pub(crate) xbox: bool,

    /// Files in insertion order.
    pub(crate) files: Vec<FileSpec>,
}

impl ArchiveSpec {
    /// Starts an archive with both name tables and no default compression.
    pub(crate) fn new() -> Self {
        Self {
            version: 0x68,
            folder_names: true,
            file_names: true,
            compress_default: false,
            embedded_names: false,
            xbox: false,
            files: Vec::new(),
        }
    }

    /// Adds an uncompressed file.
    pub(crate) fn file(self, folder: &str, name: &str, data: &[u8]) -> Self {
        self.with_file(folder, name, data, false, false)
    }

    /// Adds a compressed file.
    pub(crate) fn compressed_file(self, folder: &str, name: &str, data: &[u8]) -> Self {
        self.with_file(folder, name, data, true, false)
    }

    /// Adds a file whose stored hash is wrong.
    pub(crate) fn corrupt_file(self, folder: &str, name: &str, data: &[u8]) -> Self {
        self.with_file(folder, name, data, false, true)
    }

    fn with_file(
        mut self,
        folder: &str,
        name: &str,
        data: &[u8],
        compressed: bool,
        corrupt_hash: bool,
    ) -> Self {
        self.files.push(FileSpec {
            folder: folder.to_string(),
            name: name.to_string(),
            data: data.to_vec(),
            compressed,
            corrupt_hash,
        });
        self
    }
}
