//! Errors returned by the typed record decoder.

use openfnv_formats_esm::{EsmError, Signature};

/// A record could not be decoded.
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    /// The container failed to read the record.
    #[error("cannot read the record: {source}")]
    Esm {
        /// Parser failure that aborted decoding.
        #[from]
        source: EsmError,
    },

    /// A fixed-size subrecord has the wrong length.
    #[error("subrecord {signature} {mismatch}")]
    WrongSize {
        /// Signature named in the error message.
        signature: Signature,

        /// Observed and required data lengths.
        mismatch: SizeMismatch,
    },

    /// A text subrecord is not valid UTF-8.
    #[error("subrecord {signature} is not valid UTF-8")]
    InvalidText {
        /// Signature named in the error message.
        signature: Signature,
    },

    /// A reference has no `NAME` subrecord.
    #[error("reference has no NAME subrecord")]
    MissingBase,

    /// A reference has no `DATA` subrecord.
    #[error("reference has no DATA subrecord")]
    MissingTransform,

    /// A script record has no `SCHR` subrecord.
    #[error("script has no SCHR subrecord")]
    MissingScriptHeader,

    /// A landscape layer names a quadrant outside `0..3`.
    #[error("landscape quadrant {quadrant} is outside 0..3")]
    InvalidQuadrant {
        /// Quadrant byte copied from the malformed `ATXT` layer.
        ///
        /// Valid values are zero through three; the stored value is kept so the
        /// error can report it.
        quadrant: u8,
    },

    /// A landscape weight names a vertex outside one quadrant.
    #[error("landscape weight vertex {vertex} is outside one quadrant")]
    InvalidWeight {
        /// Vertex index copied from the malformed `VTXT` weight.
        ///
        /// Valid indices address a sample inside one quadrant; the stored value
        /// is kept so the error can report it.
        vertex: u16,
    },
}

/// Observed and required byte lengths for one fixed-size subrecord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeMismatch {
    /// Payload length found, in bytes.
    pub size: usize,

    /// Length the decoder requires, in bytes.
    pub expected: usize,
}

impl std::fmt::Display for SizeMismatch {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "has {} bytes, expected {}",
            self.size, self.expected
        )
    }
}

impl DataError {
    /// Builds one wrong-size subrecord diagnostic.
    #[must_use]
    pub(crate) fn wrong_size(signature: Signature, size: usize, expected: usize) -> Self {
        Self::WrongSize {
            signature,
            mismatch: SizeMismatch { size, expected },
        }
    }
}

/// Result type for every typed record decoder.
pub type Result<T> = std::result::Result<T, DataError>;
