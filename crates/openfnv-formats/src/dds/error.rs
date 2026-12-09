use crate::dds::four_cc::FourCc;

/// A malformed, truncated, or unsupported DDS file.
///
/// Header problems are reported before pixel-format support, so a file with
/// both a bad header and an unsupported format gets the header error.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DdsError {
    /// The file is too short to hold the magic and the 124-byte header.
    #[error("DDS header needs {needed} bytes, found {actual}")]
    TruncatedHeader {
        /// Minimum header length.
        needed: usize,

        /// Bytes actually available.
        actual: usize,
    },

    /// The four magic bytes are neither `DDS ` nor its byte-swapped form.
    #[error("bad DDS magic {magic:?}")]
    BadMagic {
        /// The four bytes found instead.
        magic: [u8; 4],
    },

    /// `dwSize` is not 124.
    #[error("DDS header size is {size}, expected 124")]
    InvalidHeaderSize {
        /// The declared header size.
        size: u32,
    },

    /// `dwFlags` is missing a required bit.
    #[error("DDS flags {flags:#010X} are missing required bits {missing:#010X}")]
    MissingFlags {
        /// The flags found.
        flags: u32,

        /// The required bits that were absent.
        missing: u32,
    },

    /// One dimension is zero.
    #[error("DDS dimensions are {width}x{height}, both must be non-zero")]
    InvalidDimensions {
        /// Declared width.
        width: u32,

        /// Declared height.
        height: u32,
    },

    /// `dwCaps` describes neither a complex chain nor a mipmapped texture.
    #[error("DDS caps {caps:#010X} do not describe a texture or mip chain")]
    InvalidCaps {
        /// The caps found.
        caps: u32,
    },

    /// The pixel-format block is not the fixed 32-byte structure.
    #[error("DDS pixel format size is {size}, expected 32")]
    InvalidPixelFormatSize {
        /// The declared pixel-format size.
        size: u32,
    },

    /// The pixel format is neither a known FourCC nor an RGB layout.
    #[error("DDS pixel format is neither a FourCC nor RGB")]
    UnsupportedPixelFormat,

    /// A FourCC outside the accepted set.
    #[error("DDS FourCC {four_cc} is not supported")]
    UnsupportedFourCc {
        /// The rejected code.
        four_cc: FourCc,
    },

    /// DXT2 or DXT4, whose colour data is already premultiplied by alpha.
    #[error("DDS premultiplied-alpha format {four_cc} is not supported")]
    PremultipliedAlpha {
        /// The rejected code.
        four_cc: FourCc,
    },

    /// The DX10 extended header is outside the D3D9-era subset.
    #[error("DDS DX10 extended headers are not supported")]
    Dx10Header,

    /// An uncompressed bit depth this reader does not decode.
    #[error("DDS bit depth {bits_per_pixel} is not supported")]
    UnsupportedBitDepth {
        /// Bits per pixel from the pixel format.
        bits_per_pixel: u32,
    },

    /// An uncompressed channel layout this reader does not decode.
    #[error(
        "DDS channel masks are not supported: R={red:#010X} G={green:#010X} B={blue:#010X} A={alpha:#010X}"
    )]
    UnsupportedChannelMasks {
        /// Red mask.
        red: u32,

        /// Green mask.
        green: u32,

        /// Blue mask.
        blue: u32,

        /// Alpha mask, zero when the layout has no alpha.
        alpha: u32,
    },

    /// A volume texture cannot be represented as a 2D level chain.
    #[error("DDS volume textures are not supported")]
    VolumeTexture,

    /// A cube-map header without all six faces.
    #[error("DDS cube map has face bits {faces:#010X}, expected all six")]
    IncompleteCubeMap {
        /// The face bits found.
        faces: u32,
    },

    /// A complete cube map, which the 2D level model cannot hold.
    #[error("DDS cube maps are not supported")]
    CubeMap,

    /// The declared mip count exceeds the dimensions' natural chain length.
    #[error("DDS declares {declared} mip levels, limit is {limit}")]
    InvalidMipCount {
        /// Count from the header.
        declared: u32,

        /// Longest chain the dimensions can produce.
        limit: u32,
    },

    /// The payload ends before a declared level is complete.
    #[error("DDS level {level} needs {expected} payload bytes, found {actual}")]
    TruncatedData {
        /// Zero-based level index.
        level: usize,

        /// Bytes needed through the end of the level.
        expected: usize,

        /// Bytes available.
        actual: usize,
    },

    /// The payload length does not match the level table.
    #[error("DDS payload is {actual} bytes, expected {expected}")]
    SizeMismatch {
        /// Bytes implied by the header and dimensions.
        expected: usize,

        /// Bytes present after the header.
        actual: usize,
    },

    /// A level size does not fit in `usize`.
    #[error("DDS level size overflows at {width}x{height}")]
    SizeOverflow {
        /// Level width.
        width: u32,

        /// Level height.
        height: u32,
    },
}
