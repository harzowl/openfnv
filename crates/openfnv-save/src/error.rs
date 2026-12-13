//! Errors returned by the debug save layer.

/// A debug save could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The input ended before the magic.
    #[error("save data has {size} bytes, too short for a header")]
    TooShort {
        /// The stored length.
        size: usize,
    },

    /// The magic did not match.
    #[error("save data has the wrong magic")]
    BadMagic,

    /// The version is not supported.
    #[error("save version {version} is not supported")]
    UnsupportedVersion {
        /// The stored version.
        version: u32,
    },

    /// The record has trailing or missing bytes.
    #[error("save data has {size} bytes, expected 38")]
    WrongLength {
        /// The stored length.
        size: usize,
    },
}

/// A result with the save error.
pub type Result<T> = std::result::Result<T, SaveError>;
