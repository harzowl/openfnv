//! Errors returned by the OpenFNV save layer.

use std::path::PathBuf;

/// An OpenFNV save could not be read, built or written.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The input ended before the magic.
    #[error("save data has {size} bytes, too short for a header")]
    TooShort {
        /// Length of the input, in bytes.
        size: usize,
    },

    /// The magic did not match.
    #[error("save data has the wrong magic")]
    BadMagic,

    /// Written by a version this reader does not understand.
    #[error("save version {version} is not supported")]
    UnsupportedVersion {
        /// Version found in the file, to compare against the supported one.
        version: u32,
    },

    /// A field or section is truncated, invalid or followed by trailing bytes.
    #[error("save data at byte {offset} is malformed: {reason}")]
    Malformed {
        /// Byte offset where parsing failed.
        offset: usize,

        /// Static description of the failed invariant.
        reason: &'static str,
    },

    /// The file could not be read or written.
    #[error("cannot access {path:?}: {source}")]
    Io {
        /// Path included in the error message.
        path: PathBuf,

        /// Preserves the operating-system cause for callers.
        #[source]
        source: std::io::Error,
    },
}

impl SaveError {
    /// Builds a malformed-data error at one byte offset.
    pub(crate) fn malformed(offset: usize, reason: &'static str) -> Self {
        Self::Malformed { offset, reason }
    }
}

/// Result type for reading and writing OpenFNV saves.
pub type Result<T> = std::result::Result<T, SaveError>;
