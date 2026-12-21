//! The DDS header parser and mip layout.

pub(crate) mod format;

use std::path::Path;
use std::sync::Arc;

use crate::dds::format::PixelFormat;
use crate::error::{DdsError, Result};

/// The fixed 128-byte header that precedes the mip payload.
const HEADER_SIZE: usize = 128;

/// Header size word; DDS mandates 124, which excludes the four-byte magic.
const HEADER_SIZE_FIELD: u32 = 124;

/// Four-byte file signature; a different value is rejected before any field is
/// read.
const MAGIC: [u8; 4] = *b"DDS ";

/// Pixel-format block size word; DDS mandates 32 bytes.
const PIXEL_FORMAT_SIZE: u32 = 32;

/// Maximum mip levels a `u32` width or height can describe.
///
/// Each level halves the dimensions down to one, so the largest possible
/// dimension yields at most 32 levels. Header validation clamps the level
/// count to this bound before the level table is allocated.
const MAX_MIPMAP_LEVELS: u32 = 32;

/// One mip level's byte range inside the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MipLevel {
    /// Level width in pixels; each level halves the previous one, stopping at
    /// one.
    pub width: u32,

    /// Level height in pixels, clamped to at least one after halving.
    pub height: u32,

    /// Byte offset from the start of the payload returned by [`Dds::data`].
    pub offset: usize,

    /// Stored length for this level, including block padding at the edges.
    pub size: usize,
}

/// Base dimensions and mip count decoded from a DDS header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TextureDimensions {
    /// Base mip width from the header.
    width: u32,

    /// Base mip height from the header.
    height: u32,

    /// Texture depth, or one for a 2D texture.
    depth: u32,

    /// Mip-level count after treating a zero header value as one.
    mipmap_count: u32,
}

/// Shared DDS file bytes including the fixed header.
struct DdsData {
    /// Raw file bytes, header first.
    bytes: Arc<[u8]>,
}

impl DdsData {
    /// Returns the payload bytes after the fixed header.
    fn payload(&self) -> &[u8] {
        &self.bytes[HEADER_SIZE..]
    }
}

/// Parsed DDS header and payload, with every mip offset precomputed.
pub struct Dds {
    /// Decoded header fields.
    header: Header,

    /// Each level's offset and stored size inside `data`.
    levels: Vec<MipLevel>,

    /// Shared DDS file bytes, including the fixed header.
    data: DdsData,
}

impl Dds {
    /// Reads the file into memory; the parsed texture owns the bytes after the
    /// header.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| DdsError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        Self::from_bytes(bytes)
    }

    /// Splits the header from the payload and checks that the payload covers
    /// every computed mip level.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::from_shared_bytes(Arc::from(bytes))
    }

    /// Parses a DDS from shared bytes without copying the payload.
    pub fn from_shared_bytes(bytes: Arc<[u8]>) -> Result<Self> {
        let header = Header::parse(&bytes)?;
        let payload = bytes
            .get(HEADER_SIZE..)
            .ok_or(DdsError::TooShort { size: bytes.len() })?;
        let layout = mip_levels(&header)?;

        if payload.len() < layout.payload_size {
            return Err(DdsError::Truncated {
                expected: layout.payload_size,
                actual: payload.len(),
            });
        }

        Ok(Self {
            header,
            levels: layout.levels,
            data: DdsData { bytes },
        })
    }

    /// Width of mip level 0; block formats round it up to whole 4x4 blocks when
    /// sizing levels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.header.dimensions.width
    }

    /// Height of mip level 0, rounded up to whole 4x4 blocks for block formats.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.header.dimensions.height
    }

    /// Depth of mip level 0; a zero in the header is normalised to one.
    #[must_use]
    pub const fn depth(&self) -> u32 {
        self.header.dimensions.depth
    }

    /// Number of mip levels after treating a zero header count as one.
    #[must_use]
    pub const fn mipmap_count(&self) -> u32 {
        self.header.dimensions.mipmap_count
    }

    /// Pixel encoding derived from the four-character code, or from the bit
    /// count for uncompressed data.
    #[must_use]
    pub const fn format(&self) -> PixelFormat {
        self.header.format
    }

    /// Mip levels in file order, base level first.
    #[must_use]
    pub fn levels(&self) -> &[MipLevel] {
        &self.levels
    }

    /// Bytes after the header; trailing bytes past the declared mips are kept.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        self.data.payload()
    }
}

/// Header fields decoded from the fixed 128-byte DDS header.
///
/// Width, height, depth, mip count and pixel format are validated before mip
/// byte ranges are computed.
struct Header {
    /// Base dimensions and mip count from the header.
    dimensions: TextureDimensions,

    /// Encoding decoded from the pixel-format four-character code at `0x54`.
    format: PixelFormat,
}

impl Header {
    /// Reads the fixed fields and normalises a zero depth or mip count.
    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_SIZE {
            return Err(DdsError::TooShort { size: bytes.len() });
        }

        if bytes.get(..4) != Some(MAGIC.as_slice()) {
            return Err(DdsError::MissingMagic);
        }

        let header_size = u32_at(bytes, 4);

        if header_size != HEADER_SIZE_FIELD {
            return Err(DdsError::InvalidHeaderSize { size: header_size });
        }

        let pixel_format_size = u32_at(bytes, 76);

        if pixel_format_size != PIXEL_FORMAT_SIZE {
            return Err(DdsError::InvalidPixelFormatSize {
                size: pixel_format_size,
            });
        }

        let width = u32_at(bytes, 16);
        let height = u32_at(bytes, 12);

        if width == 0 || height == 0 {
            return Err(DdsError::ZeroDimension);
        }

        let depth = u32_at(bytes, 24).max(1);
        let mipmap_count = u32_at(bytes, 28).max(1);
        let max_levels = MAX_MIPMAP_LEVELS - width.max(height).leading_zeros();

        if mipmap_count > max_levels {
            return Err(DdsError::InvalidMipmapCount {
                count: mipmap_count,
            });
        }

        let dimensions = TextureDimensions {
            width,
            height,
            depth,
            mipmap_count,
        };

        let four_cc = u32_at(bytes, 84);
        let four_cc_bytes = four_cc.to_le_bytes();
        let format = match &four_cc_bytes {
            b"DXT1" => PixelFormat::Dxt1,
            b"DXT3" => PixelFormat::Dxt3,
            b"DXT5" => PixelFormat::Dxt5,
            b"ATI1" => PixelFormat::Ati1,
            b"ATI2" => PixelFormat::Ati2,
            b"\0\0\0\0" => {
                let bits = u32_at(bytes, 88);

                if bits == 0 || !bits.is_multiple_of(8) || bits > 64 {
                    return Err(DdsError::InvalidBitCount { bits });
                }

                PixelFormat::Uncompressed {
                    bytes_per_pixel: (bits / 8) as u8,
                }
            }
            _ => return Err(DdsError::UnsupportedFormat { four_cc }),
        };

        Ok(Self { dimensions, format })
    }
}

/// Computed mip-level ranges and their total payload byte requirement.
struct MipLayout {
    /// Each mip level in file order, base level first.
    levels: Vec<MipLevel>,

    /// Cumulative byte size of all levels, checked against the payload length.
    payload_size: usize,
}

/// Computes the mip offsets and sizes and returns them with the payload total.
///
/// Level sizes use checked 64-bit arithmetic, and the cumulative offset is
/// checked in `usize`, so an absurd width, height or depth fails as truncated
/// instead of overflowing into a small allocation or total.
fn mip_levels(header: &Header) -> Result<MipLayout> {
    let dimensions = header.dimensions;
    let mut levels = Vec::with_capacity(dimensions.mipmap_count as usize);
    let mut width = dimensions.width;
    let mut height = dimensions.height;
    let mut depth = dimensions.depth;
    let mut offset = 0usize;

    for _ in 0..dimensions.mipmap_count {
        let size = header
            .format
            .level_size(width, height, depth)
            .ok_or(DdsError::Truncated {
                expected: usize::MAX,
                actual: 0,
            })?;
        let size = usize::try_from(size).map_err(|_| DdsError::Truncated {
            expected: usize::MAX,
            actual: 0,
        })?;

        levels.push(MipLevel {
            width,
            height,
            offset,
            size,
        });
        offset = offset.checked_add(size).ok_or(DdsError::Truncated {
            expected: usize::MAX,
            actual: 0,
        })?;
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        depth = (depth / 2).max(1);
    }

    Ok(MipLayout {
        levels,
        payload_size: offset,
    })
}

/// Reads a little-endian `u32` from the header.
fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    let mut value = [0u8; 4];

    if let Some(raw) = bytes.get(offset..offset + 4) {
        value.copy_from_slice(raw);
    }

    u32::from_le_bytes(value)
}
