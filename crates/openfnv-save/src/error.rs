//! Errors returned while reading or writing a save.

use std::path::PathBuf;

/// A `.fos` save could not be read, built or written.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The magic did not match the Fallout 3/New Vegas save prefix.
    #[error("save data has the wrong magic")]
    BadMagic,

    /// The header version is not the supported 1.4.0.525 container version.
    #[error("save version {version:#x} is not supported")]
    UnsupportedVersion {
        /// Version found in the header.
        version: u32,
    },

    /// The minor version does not select the supported change-form layout.
    #[error("save minor version {version} is not supported")]
    UnsupportedMinorVersion {
        /// Minor version found in the file.
        version: u8,
    },

    /// The input ended before a required value.
    #[error("save data has {size} bytes, too short for the required header")]
    TooShort {
        /// Declared input size in bytes.
        size: usize,
    },

    /// A value or section failed validation.
    #[error("save data at byte {offset:#x} is malformed: {message}")]
    Malformed {
        /// Byte offset where validation failed.
        offset: usize,

        /// What was expected or missing.
        message: String,
    },

    /// The save lacks a required location or player record.
    #[error("save data has no {field}")]
    MissingData {
        /// Missing domain section.
        field: &'static str,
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
    /// Builds a malformed-value error at a byte offset.
    pub(crate) fn malformed(offset: usize, message: impl Into<String>) -> Self {
        Self::Malformed {
            offset,
            message: message.into(),
        }
    }
}

/// Result type for save operations.
pub type Result<T> = std::result::Result<T, SaveError>;
