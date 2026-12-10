//! Typed errors raised while decoding a `LAND` record.

use thiserror::Error;

use crate::FormId;
use crate::esm::{FormatError, Signature};

/// The result type used by terrain decoding.
pub type Result<T> = std::result::Result<T, TerrainError>;

/// A malformed or unsupported `LAND` payload.
#[derive(Debug, Error)]
pub enum TerrainError {
    /// A fixed-size subrecord has the wrong length.
    #[error("{signature} is {actual} bytes, expected {expected}")]
    BadSubrecordSize {
        /// The subrecord signature.
        signature: Signature,

        /// The required length.
        expected: usize,

        /// The length found in the record.
        actual: usize,
    },

    /// A `VTXT` payload is not a whole number of eight-byte entries.
    #[error("VTXT is {actual} bytes, expected a multiple of {entry}")]
    BadVertexWeightSize {
        /// The length found in the record.
        actual: usize,

        /// The length of one weight entry.
        entry: usize,
    },

    /// A texture layer names a quadrant outside 0..3.
    #[error("landscape quadrant {quadrant} is outside 0..={max}")]
    InvalidQuadrant {
        /// The raw quadrant byte.
        quadrant: u8,

        /// The highest valid quadrant index.
        max: u8,
    },

    /// An `ATXT` layer index is outside the six additional layers.
    #[error("landscape alpha layer {layer} is outside 0..={max}")]
    InvalidLayer {
        /// The raw layer index.
        layer: i16,

        /// The highest valid layer index.
        max: i16,
    },

    /// A `VTXT` entry points outside its quadrant's 17x17 grid.
    #[error("VTXT position {position} is outside 0..{limit}")]
    InvalidWeightPosition {
        /// The raw vertex position.
        position: u16,

        /// The number of samples in one quadrant.
        limit: usize,
    },

    /// A FormID names a record that is not a `LAND`.
    #[error("record {form_id:?} is {signature}, not LAND")]
    NotLandscape {
        /// The record's file-local FormID.
        form_id: FormId,

        /// The record signature found instead.
        signature: Signature,
    },

    /// A `DLODSettings` payload is shorter than its fixed header.
    #[error("DLODSettings is {actual} bytes, expected 24")]
    BadLodSettingsSize {
        /// The length found in the file.
        actual: usize,
    },

    /// The underlying plugin reader failed.
    #[error(transparent)]
    Format {
        /// The reader error.
        #[from]
        source: FormatError,
    },
}
