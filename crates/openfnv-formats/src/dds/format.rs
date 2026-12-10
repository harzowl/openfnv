use crate::dds::error::DdsError;
use crate::dds::four_cc::FourCc;
use crate::dds::header::PixelFormat;

/// Edge length of one BC block in pixels.
pub(crate) const BLOCK_EDGE: usize = 4;

/// Bytes in one BC1 block.
pub(crate) const BC1_BLOCK_BYTES: usize = 8;

/// Bytes in one BC2 or BC3 block.
pub(crate) const BC23_BLOCK_BYTES: usize = 16;

/// Bytes in one RGBA8 pixel.
pub(crate) const RGBA8_BYTES: usize = 4;

/// Bytes in one RGB8 pixel.
pub(crate) const RGB8_BYTES: usize = 3;

/// Red channel in the low byte of a 32-bit word.
const MASK_RGBA_RED: u32 = 0x0000_00FF;

/// Green channel in the second byte of both common 32-bit layouts.
const MASK_GREEN: u32 = 0x0000_FF00;

/// Blue channel in the third byte of a 32-bit word.
const MASK_RGBA_BLUE: u32 = 0x00FF_0000;

/// Red channel in the third byte of a 32-bit word.
const MASK_BGRA_RED: u32 = 0x00FF_0000;

/// Blue channel in the low byte of a 32-bit word.
const MASK_BGRA_BLUE: u32 = 0x0000_00FF;

/// Alpha channel in the high byte of a 32-bit word.
const MASK_ALPHA: u32 = 0xFF00_0000;

/// Source layout of a DDS texture.
///
/// Compressed variants keep their block layout; uncompressed variants name the
/// byte order of the source pixels. [`crate::dds::DdsImage::decode_rgba8`]
/// normalises every variant to RGBA8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdsFormat {
    /// BC1, formerly DXT1. Eight bytes per 4x4 block.
    Bc1,

    /// BC2, formerly DXT3. Explicit four-bit alpha plus a BC1 colour block.
    Bc2,

    /// BC3, formerly DXT5. Interpolated alpha plus a BC1 colour block.
    Bc3,

    /// Uncompressed R8G8B8A8 byte order.
    Rgba8,

    /// Uncompressed B8G8R8A8 byte order.
    Bgra8,

    /// Uncompressed B8G8R8 byte order.
    Bgr8,

    /// Uncompressed R8G8B8 byte order.
    Rgb8,
}

/// A parsed format plus whether the source carries alpha.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FormatInfo {
    /// Source layout.
    pub(crate) format: DdsFormat,

    /// Whether alpha is meaningful for the source.
    pub(crate) has_alpha: bool,
}

impl DdsFormat {
    /// Classifies a pixel-format block.
    pub(crate) fn from_pixel_format(pixel: &PixelFormat) -> Result<FormatInfo, DdsError> {
        if pixel.has_four_cc() {
            return four_cc_format(pixel.four_cc);
        }

        if pixel.has_rgb() {
            return uncompressed_format(pixel);
        }

        Err(DdsError::UnsupportedPixelFormat)
    }
}

/// Maps the accepted FourCC set to block layouts.
fn four_cc_format(four_cc: FourCc) -> Result<FormatInfo, DdsError> {
    match four_cc {
        FourCc::DXT1 => Ok(FormatInfo {
            format: DdsFormat::Bc1,
            has_alpha: false,
        }),
        FourCc::DXT3 => Ok(FormatInfo {
            format: DdsFormat::Bc2,
            has_alpha: true,
        }),
        FourCc::DXT5 => Ok(FormatInfo {
            format: DdsFormat::Bc3,
            has_alpha: true,
        }),
        FourCc::DXT2 | FourCc::DXT4 => Err(DdsError::PremultipliedAlpha { four_cc }),
        FourCc::DX10 => Err(DdsError::Dx10Header),
        _ => Err(DdsError::UnsupportedFourCc { four_cc }),
    }
}

/// Classifies an uncompressed RGB layout from its bit depth and masks.
fn uncompressed_format(pixel: &PixelFormat) -> Result<FormatInfo, DdsError> {
    let bits = pixel.bits_per_pixel;

    if bits != 24 && bits != 32 {
        return Err(DdsError::UnsupportedBitDepth {
            bits_per_pixel: bits,
        });
    }

    let alpha_valid = pixel.alpha_mask == 0 || pixel.alpha_mask == MASK_ALPHA;

    if bits == 32 && alpha_valid {
        let has_alpha = pixel.alpha_mask == MASK_ALPHA;

        if channels_match(pixel, MASK_RGBA_RED, MASK_RGBA_BLUE) {
            return Ok(FormatInfo {
                format: DdsFormat::Rgba8,
                has_alpha,
            });
        }

        if channels_match(pixel, MASK_BGRA_RED, MASK_BGRA_BLUE) {
            return Ok(FormatInfo {
                format: DdsFormat::Bgra8,
                has_alpha,
            });
        }
    }

    if bits == 24 && pixel.alpha_mask == 0 {
        if channels_match(pixel, MASK_BGRA_RED, MASK_BGRA_BLUE) {
            return Ok(FormatInfo {
                format: DdsFormat::Bgr8,
                has_alpha: false,
            });
        }

        if channels_match(pixel, MASK_RGBA_RED, MASK_RGBA_BLUE) {
            return Ok(FormatInfo {
                format: DdsFormat::Rgb8,
                has_alpha: false,
            });
        }
    }

    Err(DdsError::UnsupportedChannelMasks {
        red: pixel.red_mask,
        green: pixel.green_mask,
        blue: pixel.blue_mask,
        alpha: pixel.alpha_mask,
    })
}

/// Returns whether the red, green, and blue masks match one byte layout.
fn channels_match(pixel: &PixelFormat, red: u32, blue: u32) -> bool {
    pixel.red_mask == red && pixel.green_mask == MASK_GREEN && pixel.blue_mask == blue
}

/// Returns the packed byte length of one level.
pub(crate) fn level_size(format: DdsFormat, width: u32, height: u32) -> Result<usize, DdsError> {
    match format {
        DdsFormat::Bc1 => block_level_size(width, height, BC1_BLOCK_BYTES),
        DdsFormat::Bc2 | DdsFormat::Bc3 => block_level_size(width, height, BC23_BLOCK_BYTES),
        DdsFormat::Rgba8 | DdsFormat::Bgra8 => pixel_level_size(width, height, RGBA8_BYTES),
        DdsFormat::Bgr8 | DdsFormat::Rgb8 => pixel_level_size(width, height, RGB8_BYTES),
    }
}

/// Returns the byte length of a block-compressed level.
fn block_level_size(width: u32, height: u32, block_bytes: usize) -> Result<usize, DdsError> {
    let blocks_x = block_count(width).ok_or(DdsError::SizeOverflow { width, height })?;
    let blocks_y = block_count(height).ok_or(DdsError::SizeOverflow { width, height })?;
    let blocks = blocks_x
        .checked_mul(blocks_y)
        .ok_or(DdsError::SizeOverflow { width, height })?;

    blocks
        .checked_mul(block_bytes)
        .ok_or(DdsError::SizeOverflow { width, height })
}

/// Returns the number of blocks along one axis, with a floor of one.
fn block_count(size: u32) -> Option<usize> {
    usize::try_from(size.div_ceil(BLOCK_EDGE as u32)).ok()
}

/// Returns the byte length of an uncompressed level.
fn pixel_level_size(width: u32, height: u32, bytes_per_pixel: usize) -> Result<usize, DdsError> {
    let pixel_width =
        usize::try_from(width).map_err(|_| DdsError::SizeOverflow { width, height })?;
    let pixel_height =
        usize::try_from(height).map_err(|_| DdsError::SizeOverflow { width, height })?;

    pixel_width
        .checked_mul(pixel_height)
        .and_then(|pixels| pixels.checked_mul(bytes_per_pixel))
        .ok_or(DdsError::SizeOverflow { width, height })
}
