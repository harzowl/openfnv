//! Errors reported while parsing and sampling KF data.

use thiserror::Error;

/// Result alias for KF operations.
pub type Result<T> = std::result::Result<T, KfError>;

/// Why a KF or NIF animation container could not be parsed.
#[derive(Debug, Error)]
pub enum KfError {
    /// The file exceeded the bounded read limit.
    #[error("animation file is larger than {limit} bytes")]
    TooLarge {
        /// Maximum accepted byte count.
        limit: usize,
    },

    /// The surrounding NIF container failed validation or parsing.
    #[error("animation container could not be read: {detail}")]
    Container {
        /// Parser error text reported by the NIF reader.
        detail: String,
    },

    /// A block body ended before the required field.
    #[error("unexpected end of {block} at offset {offset}")]
    UnexpectedEof {
        /// Block type being read.
        block: &'static str,

        /// Byte offset in the block body.
        offset: usize,
    },

    /// A required block reference was absent or out of range.
    #[error("invalid block reference in {block}")]
    InvalidReference {
        /// Block type containing the reference.
        block: &'static str,
    },

    /// No controller sequence root was present.
    #[error("animation file has no NiControllerSequence root")]
    MissingSequence,

    /// A string index did not resolve in the string table.
    #[error("invalid string index {index}")]
    InvalidString {
        /// Index into the NIF string table.
        index: u32,
    },
}
