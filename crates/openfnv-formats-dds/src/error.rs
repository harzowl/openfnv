//! Errors returned by the DDS reader.

use std::io;
use std::path::PathBuf;

/// A DDS texture could not be read.
#[derive(Debug, thiserror::Error)]
pub enum DdsError {
    /// Reading the file failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Texture path used in the error message.
        path: PathBuf,

        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// The file is shorter than the fixed header.
    #[error("DDS file is {size} bytes, shorter than the 128-byte header")]
    TooShort {
        /// The file's length.
        size: usize,
    },

    /// The magic is not `DDS `.
    #[error("missing DDS magic")]
    MissingMagic,

    /// The header size field does not match the fixed 124-byte layout.
    ///
    /// The stored value excludes the four-byte `DDS ` file signature and must
    /// equal the sum of the remaining header fields.
    #[error("DDS header size is {size}, expected 124")]
    InvalidHeaderSize {
        /// The stored header size.
        size: u32,
    },

    /// The pixel format block has an unexpected size.
    #[error("DDS pixel-format size is {size}, expected 32")]
    InvalidPixelFormatSize {
        /// The stored pixel-format size.
        size: u32,
    },

    /// A width or height in the header is zero.
    ///
    /// Zero-sized textures cannot produce valid mip dimensions or payload
    /// ranges, so the parser rejects them immediately.
    #[error("DDS dimension is zero")]
    ZeroDimension,

    /// The pixel format is not supported.
    #[error("unsupported DDS format {four_cc:#010x}")]
    UnsupportedFormat {
        /// The stored four-character code.
        four_cc: u32,
    },

    /// An uncompressed format has an impossible bit count.
    #[error("DDS uncompressed bit count is {bits}, expected a positive multiple of 8")]
    InvalidBitCount {
        /// Bit count stored in the pixel-format block.
        ///
        /// Must be a positive multiple of eight and no greater than 64 for
        /// uncompressed pixels.
        bits: u32,
    },

    /// The declared mip count cannot describe the dimensions.
    #[error("DDS declares {count} mip levels, more than the dimensions allow")]
    InvalidMipmapCount {
        /// The declared mip count.
        count: u32,
    },

    /// The pixel layout cannot be decoded as RGBA8.
    #[error("DDS pixel decoding is not supported for this format")]
    UnsupportedDecoding,

    /// The payload is shorter than the mip levels require.
    #[error("DDS payload is {actual} bytes, mip levels need {expected}")]
    Truncated {
        /// The required payload size.
        expected: usize,

        /// The stored payload size.
        actual: usize,
    },
}

/// Result alias so reader signatures name only the texture error.
pub type Result<T> = std::result::Result<T, DdsError>;
