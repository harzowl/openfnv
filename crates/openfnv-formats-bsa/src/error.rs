//! Errors returned by the BSA reader and archive-path parser.

use std::io;
use std::path::{Path, PathBuf};

/// A BSA archive could not be read.
#[derive(Debug, thiserror::Error)]
pub enum BsaError {
    /// Reading the archive failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// The archive header or a table is malformed.
    #[error("invalid BSA {path}: {reason}")]
    Invalid {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Why the archive is invalid.
        reason: &'static str,
    },

    /// The archive version is newer than this reader supports.
    #[error("unsupported BSA version {version:#x} in {path}")]
    UnsupportedVersion {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Header version that exceeded the supported reader.
        version: u32,
    },

    /// Xbox 360 archives use a different byte order.
    #[error("Xbox 360 BSA is not supported: {path}")]
    Xbox {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,
    },

    /// A requested path is not present.
    #[error("file not found in BSA: {path}")]
    NotFound {
        /// Requested canonical path.
        path: String,
    },

    /// A compressed payload is not a valid zlib stream.
    #[error("cannot decompress {path}: {source}")]
    Decompress {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Underlying zlib error.
        #[source]
        source: io::Error,
    },

    /// A decompressed payload has the wrong length.
    #[error("size mismatch in {path}: expected {expected}, got {actual}")]
    SizeMismatch {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Declared uncompressed size.
        expected: u64,

        /// Actual decompressed size.
        actual: u64,
    },

    /// A compressed entry declares an output larger than the reader allows.
    #[error("compressed entry in {path} declares {expected} bytes, limit {limit}")]
    DecompressedTooLarge {
        /// Archive file that failed; used in the diagnostic.
        path: PathBuf,

        /// Uncompressed size word stored before the zlib stream.
        expected: u64,

        /// Maximum decompressed size the reader accepts.
        limit: u64,
    },
}

impl BsaError {
    /// Builds an invalid-archive error carrying the archive path and one reason.
    pub(crate) fn invalid(path: &Path, reason: &'static str) -> Self {
        Self::Invalid {
            path: path.to_path_buf(),
            reason,
        }
    }
}
