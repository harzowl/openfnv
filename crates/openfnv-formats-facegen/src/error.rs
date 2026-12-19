//! Errors reported while decoding FaceGen morph files.

use thiserror::Error;

/// Result alias for FaceGen file readers.
pub type Result<T> = std::result::Result<T, FaceGenError>;

/// Why a FaceGen sidecar could not be parsed.
#[derive(Debug, Error)]
pub enum FaceGenError {
    /// The leading magic bytes did not identify the expected file type.
    #[error("FaceGen file expected magic {expected}, found {found}")]
    BadMagic {
        /// Required eight-byte magic string.
        expected: &'static str,

        /// Printable representation of the found bytes.
        found: String,
    },

    /// The file ended before a declared field or table.
    #[error("FaceGen file truncated at offset {offset} while reading {field}")]
    Truncated {
        /// Byte offset where reading failed.
        offset: usize,

        /// Field or table being read.
        field: &'static str,
    },

    /// A count, size or value was outside the format bounds.
    #[error("FaceGen file declares invalid data: {detail}")]
    InvalidData {
        /// Explanation of the rejected value.
        detail: String,
    },
}
