//! Errors returned by the typed record decoder.

use openfnv_formats_esm::{EsmError, Signature};

/// A record could not be decoded.
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    /// The container failed to read the record.
    #[error("cannot read the record: {source}")]
    Esm {
        /// The container error.
        #[from]
        source: EsmError,
    },

    /// A fixed-size subrecord has the wrong length.
    #[error("subrecord {signature} has {size} bytes, expected {expected}")]
    WrongSize {
        /// The subrecord signature.
        signature: Signature,

        /// The stored length.
        size: usize,

        /// The length the decoder needs.
        expected: usize,
    },

    /// A text subrecord is not valid UTF-8.
    #[error("subrecord {signature} is not valid UTF-8")]
    InvalidText {
        /// The subrecord signature.
        signature: Signature,
    },

    /// A reference has no `NAME` subrecord.
    #[error("reference has no NAME subrecord")]
    MissingBase,

    /// A reference has no `DATA` subrecord.
    #[error("reference has no DATA subrecord")]
    MissingTransform,
}

/// A result with the typed decoder error.
pub type Result<T> = std::result::Result<T, DataError>;
