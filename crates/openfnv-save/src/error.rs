//! Errors returned by the OpenFNV save layer.

use std::path::PathBuf;

/// An OpenFNV save could not be read, built or written.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The input ended before the magic and version header.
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

    /// The save exceeds the bounded input limit.
    #[error("save data has {size} bytes, exceeding the limit")]
    TooLarge {
        /// Length of the input, in bytes.
        size: usize,
    },

    /// The header, payload or restored state failed validation.
    #[error("save data is malformed: {reason}")]
    Malformed {
        /// Description of the failed invariant.
        reason: String,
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
    /// Builds a malformed-data error from a static description.
    pub(crate) fn malformed(reason: impl Into<String>) -> Self {
        Self::Malformed {
            reason: reason.into(),
        }
    }
}

/// Result type for reading and writing OpenFNV saves.
pub type Result<T> = std::result::Result<T, SaveError>;
