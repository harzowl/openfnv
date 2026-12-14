//! Errors returned by the debug save layer.

use std::path::PathBuf;

/// A debug save could not be read or written.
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

    /// The record has trailing or missing bytes.
    #[error("save data has {size} bytes, expected 38")]
    WrongLength {
        /// Length of the input, in bytes.
        size: usize,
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

/// Result type for reading and writing debug saves.
pub type Result<T> = std::result::Result<T, SaveError>;
