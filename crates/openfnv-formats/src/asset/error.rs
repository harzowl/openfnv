use std::io;
use std::path::PathBuf;

use crate::asset::path::PathError;

/// An I/O, format, or decompression failure in the asset layer.
///
/// Missing files are not errors; [`crate::asset::AssetSource::open`] returns
/// `Ok(None)` for those.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// Reading a loose file or archive failed.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// File or directory that failed.
        path: PathBuf,

        /// Underlying operating-system error.
        #[source]
        source: io::Error,
    },

    /// A path could not be normalised.
    #[error("invalid asset path: {source}")]
    Path {
        /// The path error.
        #[from]
        source: PathError,
    },

    /// An archive header or record was malformed.
    #[error("invalid archive at {path}: {reason}")]
    InvalidArchive {
        /// Archive that failed to parse.
        path: PathBuf,

        /// Short reason suitable for a log line.
        reason: &'static str,
    },

    /// The archive version is newer than this reader supports.
    #[error("unsupported archive version {version} at {path}")]
    UnsupportedVersion {
        /// Archive that was rejected.
        path: PathBuf,

        /// Version field from the header.
        version: u32,
    },

    /// Xbox 360 archives use swapped numbers and hashes.
    #[error("Xbox 360 archive at {path} is not supported")]
    UnsupportedXbox {
        /// Archive that was rejected.
        path: PathBuf,
    },

    /// A compressed stream could not be read.
    #[error("decompression failed at {path}: {source}")]
    Decompression {
        /// Archive containing the stream.
        path: PathBuf,

        /// Underlying zlib error.
        #[source]
        source: io::Error,
    },

    /// A stream expanded to a size different from its header.
    #[error("decompressed size mismatch at {path}: expected {expected}, got {actual}")]
    SizeMismatch {
        /// Archive containing the stream.
        path: PathBuf,

        /// Size recorded in the data block.
        expected: u64,

        /// Size produced by the decoder.
        actual: u64,
    },
}
