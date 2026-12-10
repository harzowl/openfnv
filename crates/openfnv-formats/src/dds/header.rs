use crate::dds::error::DdsError;
use crate::dds::four_cc::FourCc;

/// Bytes occupied by the magic plus the fixed header.
pub(crate) const FILE_HEADER_BYTES: usize = 128;

/// `dwSize` of the fixed header, excluding the magic.
const HEADER_STRUCT_BYTES: u32 = 124;

/// `dwSize` of the pixel-format block.
const PIXEL_FORMAT_BYTES: u32 = 32;

/// Width of a numeric header field.
const WORD_BYTES: usize = 4;

/// Magic width.
const MAGIC_BYTES: usize = 4;

/// Reserved `dwReserved1` words between the level fields and pixel format.
const RESERVED_WORDS: usize = 11;

/// Magic in little-endian file order.
const MAGIC: [u8; MAGIC_BYTES] = *b"DDS ";

/// Magic after a byte swap, as written by big-endian tools.
const MAGIC_SWAPPED: [u8; MAGIC_BYTES] = *b" SDD";

/// The file has caps.
const FLAG_CAPS: u32 = 0x1;

/// The file declares a height.
const FLAG_HEIGHT: u32 = 0x2;

/// The file declares a width.
const FLAG_WIDTH: u32 = 0x4;

/// The file carries a pixel format.
const FLAG_PIXEL_FORMAT: u32 = 0x1000;

/// Flags the reader requires before trusting the dimensions and format.
const REQUIRED_FLAGS: u32 = FLAG_CAPS | FLAG_HEIGHT | FLAG_WIDTH | FLAG_PIXEL_FORMAT;

/// Caps advertises a complex resource, such as a cube map or mip chain.
const CAPS_COMPLEX: u32 = 0x8;

/// Caps advertises a texture.
const CAPS_TEXTURE: u32 = 0x1000;

/// Caps advertises mip levels.
const CAPS_MIPMAP: u32 = 0x40_0000;

/// Caps2 marks a volume texture.
const CAPS2_VOLUME: u32 = 0x20_0000;

/// Caps2 marks a cube map.
const CAPS2_CUBEMAP: u32 = 0x200;

/// All six cube-face bits together.
const CUBE_FACE_MASK: u32 = 0xFC00;

/// Pixel format carries a FourCC instead of channel masks.
pub(crate) const PIXEL_FLAG_FOUR_CC: u32 = 0x4;

/// Pixel format carries uncompressed RGB channel masks.
pub(crate) const PIXEL_FLAG_RGB: u32 = 0x40;

/// Byte order of the numeric header fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ByteOrder {
    /// Normal DDS file order.
    Little,

    /// Byte-swapped header from a big-endian writer.
    Big,
}

/// A parsed pixel-format block.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PixelFormat {
    /// Pixel-format flags.
    pub(crate) flags: u32,

    /// FourCC, zero when the format is uncompressed.
    pub(crate) four_cc: FourCc,

    /// Bits per pixel for uncompressed layouts.
    pub(crate) bits_per_pixel: u32,

    /// Red channel mask.
    pub(crate) red_mask: u32,

    /// Green channel mask.
    pub(crate) green_mask: u32,

    /// Blue channel mask.
    pub(crate) blue_mask: u32,

    /// Alpha channel mask, zero when absent.
    pub(crate) alpha_mask: u32,
}

impl PixelFormat {
    /// Returns whether the format is identified by a FourCC.
    pub(crate) const fn has_four_cc(&self) -> bool {
        self.flags & PIXEL_FLAG_FOUR_CC != 0
    }

    /// Returns whether the format is uncompressed RGB with channel masks.
    pub(crate) const fn has_rgb(&self) -> bool {
        self.flags & PIXEL_FLAG_RGB != 0
    }

    /// Reads the fixed pixel-format block.
    fn read(reader: &mut HeaderReader<'_>) -> Result<Self, DdsError> {
        let size = reader.u32()?;

        if size != PIXEL_FORMAT_BYTES {
            return Err(DdsError::InvalidPixelFormatSize { size });
        }

        Ok(Self {
            flags: reader.u32()?,
            four_cc: FourCc::from_raw(reader.u32()?),
            bits_per_pixel: reader.u32()?,
            red_mask: reader.u32()?,
            green_mask: reader.u32()?,
            blue_mask: reader.u32()?,
            alpha_mask: reader.u32()?,
        })
    }
}

/// The header fields the decoder needs after validation.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DdsHeader {
    /// Base-level width.
    pub(crate) width: u32,

    /// Base-level height.
    pub(crate) height: u32,

    /// Declared mip count, used only when caps advertise a chain.
    pub(crate) mip_count: u32,

    /// Resource caps.
    pub(crate) caps: u32,

    /// Pixel format.
    pub(crate) pixel_format: PixelFormat,
}

impl DdsHeader {
    /// Parses and validates the fixed header.
    ///
    /// The magic may be little-endian or byte-swapped. The rest of the header
    /// follows the detected byte order.
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, DdsError> {
        if bytes.len() < FILE_HEADER_BYTES {
            return Err(DdsError::TruncatedHeader {
                needed: FILE_HEADER_BYTES,
                actual: bytes.len(),
            });
        }

        let magic = read_magic(bytes)?;
        let order = detect_order(magic)?;
        let body = bytes.get(MAGIC_BYTES..).ok_or(DdsError::TruncatedHeader {
            needed: FILE_HEADER_BYTES,
            actual: bytes.len(),
        })?;
        let mut reader = HeaderReader::new(body, order);

        let size = reader.u32()?;

        if size != HEADER_STRUCT_BYTES {
            return Err(DdsError::InvalidHeaderSize { size });
        }

        let flags = reader.u32()?;
        validate_flags(flags)?;

        let height = reader.u32()?;
        let width = reader.u32()?;
        let _pitch = reader.u32()?;
        let _depth = reader.u32()?;
        let mip_count = reader.u32()?;
        reader.skip(RESERVED_WORDS * WORD_BYTES)?;

        let pixel_format = PixelFormat::read(&mut reader)?;
        let caps = reader.u32()?;
        let caps2 = reader.u32()?;
        let _caps3 = reader.u32()?;
        let _caps4 = reader.u32()?;
        let _reserved2 = reader.u32()?;

        validate_dimensions(width, height)?;
        validate_caps(caps)?;
        validate_caps2(caps2)?;

        Ok(Self {
            width,
            height,
            mip_count,
            caps,
            pixel_format,
        })
    }

    /// Returns the number of levels to read.
    ///
    /// A count of one means no mips even when caps claim a chain. A count is
    /// used only when caps mark the resource complex and mipmapped.
    pub(crate) fn level_count(&self) -> Result<u32, DdsError> {
        let claims_mips = self.caps & CAPS_COMPLEX != 0 && self.caps & CAPS_MIPMAP != 0;

        if !claims_mips || self.mip_count <= 1 {
            return Ok(1);
        }

        let limit = max_level_count(self.width, self.height);

        if self.mip_count > limit {
            return Err(DdsError::InvalidMipCount {
                declared: self.mip_count,
                limit,
            });
        }

        Ok(self.mip_count)
    }
}

/// Reads the four magic bytes.
fn read_magic(bytes: &[u8]) -> Result<[u8; MAGIC_BYTES], DdsError> {
    let slice = bytes.get(..MAGIC_BYTES).ok_or(DdsError::TruncatedHeader {
        needed: FILE_HEADER_BYTES,
        actual: bytes.len(),
    })?;

    slice.try_into().map_err(|_| DdsError::TruncatedHeader {
        needed: FILE_HEADER_BYTES,
        actual: bytes.len(),
    })
}

/// Detects the header byte order from the magic.
fn detect_order(magic: [u8; MAGIC_BYTES]) -> Result<ByteOrder, DdsError> {
    if magic == MAGIC {
        Ok(ByteOrder::Little)
    } else if magic == MAGIC_SWAPPED {
        Ok(ByteOrder::Big)
    } else {
        Err(DdsError::BadMagic { magic })
    }
}

/// Reads the header fields in the detected byte order.
struct HeaderReader<'a> {
    /// Header bytes after the magic.
    bytes: &'a [u8],

    /// Next unread byte.
    position: usize,

    /// Numeric byte order.
    order: ByteOrder,
}

impl<'a> HeaderReader<'a> {
    /// Starts at the first field after the magic.
    const fn new(bytes: &'a [u8], order: ByteOrder) -> Self {
        Self {
            bytes,
            position: 0,
            order,
        }
    }

    /// Reads one 32-bit field.
    fn u32(&mut self) -> Result<u32, DdsError> {
        let end = self
            .position
            .checked_add(WORD_BYTES)
            .ok_or_else(|| self.truncated())?;
        let slice = self
            .bytes
            .get(self.position..end)
            .ok_or_else(|| self.truncated())?;
        let array: [u8; WORD_BYTES] = slice.try_into().map_err(|_| self.truncated())?;

        self.position = end;

        Ok(match self.order {
            ByteOrder::Little => u32::from_le_bytes(array),
            ByteOrder::Big => u32::from_be_bytes(array),
        })
    }

    /// Skips a fixed number of bytes.
    fn skip(&mut self, count: usize) -> Result<(), DdsError> {
        let end = self
            .position
            .checked_add(count)
            .ok_or_else(|| self.truncated())?;

        if end > self.bytes.len() {
            return Err(self.truncated());
        }

        self.position = end;

        Ok(())
    }

    /// Builds the truncation error for this reader.
    fn truncated(&self) -> DdsError {
        DdsError::TruncatedHeader {
            needed: FILE_HEADER_BYTES,
            actual: self.bytes.len().saturating_add(MAGIC_BYTES),
        }
    }
}

/// Rejects a header missing a required flag.
fn validate_flags(flags: u32) -> Result<(), DdsError> {
    let missing = REQUIRED_FLAGS & !flags;

    if missing != 0 {
        return Err(DdsError::MissingFlags { flags, missing });
    }

    Ok(())
}

/// Rejects a zero dimension.
fn validate_dimensions(width: u32, height: u32) -> Result<(), DdsError> {
    if width == 0 || height == 0 {
        return Err(DdsError::InvalidDimensions { width, height });
    }

    Ok(())
}

/// Requires the complex bit, or both the texture and mipmap bits.
fn validate_caps(caps: u32) -> Result<(), DdsError> {
    let complex = caps & CAPS_COMPLEX != 0;
    let textured_mips = caps & CAPS_TEXTURE != 0 && caps & CAPS_MIPMAP != 0;

    if complex || textured_mips {
        Ok(())
    } else {
        Err(DdsError::InvalidCaps { caps })
    }
}

/// Rejects volumes and cube maps.
fn validate_caps2(caps2: u32) -> Result<(), DdsError> {
    if caps2 & CAPS2_VOLUME != 0 {
        return Err(DdsError::VolumeTexture);
    }

    if caps2 & CAPS2_CUBEMAP == 0 {
        return Ok(());
    }

    let faces = caps2 & CUBE_FACE_MASK;

    if faces != CUBE_FACE_MASK {
        return Err(DdsError::IncompleteCubeMap { faces });
    }

    Err(DdsError::CubeMap)
}

/// Longest mip chain the dimensions can produce.
fn max_level_count(width: u32, height: u32) -> u32 {
    u32::BITS - width.max(height).leading_zeros()
}
