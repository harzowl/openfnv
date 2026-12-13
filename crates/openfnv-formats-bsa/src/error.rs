//! Errors returned by the BSA reader and archive-path parser.

use std::io;
use std::path::{Path, PathBuf};

/// A BSA archive could not be read.
#[derive(Debug, thiserror::Error)]
pub enum BsaError {
    /// Reading the archive failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Archive path.
        path: PathBuf,

        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// The archive header or a table is malformed.
    #[error("invalid BSA {path}: {reason}")]
    Invalid {
        /// Archive path.
        path: PathBuf,

        /// Why the archive is invalid.
        reason: &'static str,
    },

    /// The archive version is newer than this reader supports.
    #[error("unsupported BSA version {version:#x} in {path}")]
    UnsupportedVersion {
        /// Archive path.
        path: PathBuf,

        /// Version from the header.
        version: u32,
    },

    /// Xbox 360 archives use a different byte order.
    #[error("Xbox 360 BSA is not supported: {path}")]
    Xbox {
        /// Archive path.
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
        /// Archive path.
        path: PathBuf,

        /// Underlying zlib error.
        #[source]
        source: io::Error,
    },

    /// A decompressed payload has the wrong length.
    #[error("size mismatch in {path}: expected {expected}, got {actual}")]
    SizeMismatch {
        /// Archive path.
        path: PathBuf,

        /// Declared uncompressed size.
        expected: u64,

        /// Actual decompressed size.
        actual: u64,
    },
}

/// Builds an [`BsaError::Invalid`].
pub(crate) fn invalid(path: &Path, reason: &'static str) -> BsaError {
    BsaError::Invalid {
        path: path.to_path_buf(),
        reason,
    }
}
