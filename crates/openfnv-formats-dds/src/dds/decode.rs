//! Base-mip pixel decoding for DDS textures used by CPU composition.

use crate::dds::Dds;
use crate::dds::format::PixelFormat;
use crate::error::{DdsError, Result};

/// Decoded RGBA8 image from one DDS base mip level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    /// Image width in pixels.
    width: u32,

    /// Image height in pixels.
    height: u32,

    /// Row-major interleaved RGBA bytes.
    pixels: Vec<u8>,
}

impl RgbaImage {
    /// Returns the image width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the image height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Returns the interleaved RGBA bytes, four per pixel.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

impl Dds {
    /// Decodes the base mip level into row-major RGBA8 pixels.
    ///
    /// Block formats expand to 8-bit channels without colour-space conversion.
    /// Formats whose pixel layout is not a colour image return
    /// [`DdsError::UnsupportedDecoding`].
    pub fn decode_base_rgba8(&self) -> Result<RgbaImage> {
        let level = self.levels().first().ok_or(DdsError::UnsupportedDecoding)?;
        let bytes = self
            .data()
            .get(level.offset..level.offset + level.size)
            .ok_or(DdsError::Truncated {
                expected: level.offset + level.size,
                actual: self.data().len(),
            })?;
        let width = usize::try_from(level.width).map_err(|_| DdsError::UnsupportedDecoding)?;
        let height = usize::try_from(level.height).map_err(|_| DdsError::UnsupportedDecoding)?;
        let pixel_count = width
            .checked_mul(height)
            .ok_or(DdsError::UnsupportedDecoding)?;
        let mut pixels = vec![0u8; pixel_count * 4];

        match self.format() {
            PixelFormat::Dxt1 => {
                decode_blocks(bytes, 8, width, height, &mut pixels, |block, out| {
                    decode_bc1_block(block, false, out)
                })?
            }
            PixelFormat::Dxt3 => {
                decode_blocks(bytes, 16, width, height, &mut pixels, decode_bc2_block)?
            }
            PixelFormat::Dxt5 => {
                decode_blocks(bytes, 16, width, height, &mut pixels, decode_bc3_block)?
            }
            PixelFormat::Uncompressed { bytes_per_pixel: 3 } => {
                let source = checked_payload(bytes, pixel_count, 3)?;

                for (pixel, destination) in source
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .zip(pixels.as_chunks_mut::<4>().0)
                {
                    destination[0] = pixel[0];
                    destination[1] = pixel[1];
                    destination[2] = pixel[2];
                    destination[3] = 255;
                }
            }
            PixelFormat::Uncompressed { bytes_per_pixel: 4 } => {
                let source = checked_payload(bytes, pixel_count, 4)?;

                pixels.copy_from_slice(source);
            }
            PixelFormat::Ati1 | PixelFormat::Ati2 | PixelFormat::Uncompressed { .. } => {
                return Err(DdsError::UnsupportedDecoding);
            }
        }

        Ok(RgbaImage {
            width: level.width,
            height: level.height,
            pixels,
        })
    }
}

/// Decodes a table of 4x4 blocks into a tightly packed RGBA image.
fn decode_blocks(
    bytes: &[u8],
    block_size: usize,
    width: usize,
    height: usize,
    pixels: &mut [u8],
    decode: impl Fn(&[u8], &mut [[u8; 4]; 16]),
) -> Result<()> {
    let blocks_x = width.div_ceil(4);
    let blocks_y = height.div_ceil(4);
    let required = blocks_x
        .checked_mul(blocks_y)
        .and_then(|count| count.checked_mul(block_size))
        .ok_or(DdsError::UnsupportedDecoding)?;

    require_len(bytes, required)?;

    let mut block_pixels = [[0u8; 4]; 16];

    for block_y in 0..blocks_y {
        for block_x in 0..blocks_x {
            let offset = (block_y * blocks_x + block_x) * block_size;

            decode(&bytes[offset..offset + block_size], &mut block_pixels);
            blit_block(&block_pixels, block_x, block_y, width, height, pixels);
        }
    }

    Ok(())
}

/// Writes one decoded 4x4 block into the destination image, clipping the edge.
fn blit_block(
    block: &[[u8; 4]; 16],
    block_x: usize,
    block_y: usize,
    width: usize,
    height: usize,
    pixels: &mut [u8],
) {
    for pixel_y in 0..4 {
        let y = block_y * 4 + pixel_y;

        if y >= height {
            break;
        }

        for pixel_x in 0..4 {
            let x = block_x * 4 + pixel_x;

            if x >= width {
                break;
            }

            let source = block[pixel_y * 4 + pixel_x];
            let destination = (y * width + x) * 4;

            pixels[destination..destination + 4].copy_from_slice(&source);
        }
    }
}

/// Requires enough bytes for a tightly packed pixel buffer.
fn checked_payload(bytes: &[u8], pixel_count: usize, bytes_per_pixel: usize) -> Result<&[u8]> {
    let required = pixel_count
        .checked_mul(bytes_per_pixel)
        .ok_or(DdsError::UnsupportedDecoding)?;

    require_len(bytes, required)?;

    Ok(&bytes[..required])
}

/// Requires a payload slice to cover at least `required` bytes.
fn require_len(bytes: &[u8], required: usize) -> Result<()> {
    if bytes.len() < required {
        return Err(DdsError::Truncated {
            expected: required,
            actual: bytes.len(),
        });
    }

    Ok(())
}

/// Decodes one BC1 colour block, optionally forcing four-colour interpolation.
fn decode_bc1_block(block: &[u8], four_colour: bool, out: &mut [[u8; 4]; 16]) {
    let color0 = u16::from_le_bytes([block[0], block[1]]);
    let color1 = u16::from_le_bytes([block[2], block[3]]);
    let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let first = rgb565(color0);
    let second = rgb565(color1);
    let mut palette = [[0u8; 4]; 4];

    palette[0] = [first[0], first[1], first[2], 255];
    palette[1] = [second[0], second[1], second[2], 255];

    if color0 > color1 || four_colour {
        let third = mix(first, second, 2, 1, 3);
        let fourth = mix(first, second, 1, 2, 3);

        palette[2] = [third[0], third[1], third[2], 255];
        palette[3] = [fourth[0], fourth[1], fourth[2], 255];
    } else {
        let third = mix(first, second, 1, 1, 2);

        palette[2] = [third[0], third[1], third[2], 255];
        palette[3] = [0, 0, 0, 0];
    }

    for (index, pixel) in out.iter_mut().enumerate() {
        *pixel = palette[((indices >> (index * 2)) & 0x3) as usize];
    }
}

/// Decodes one BC2 colour and explicit-alpha block.
fn decode_bc2_block(block: &[u8], out: &mut [[u8; 4]; 16]) {
    let alpha = u64::from_le_bytes([
        block[0], block[1], block[2], block[3], block[4], block[5], block[6], block[7],
    ]);

    decode_bc1_block(&block[8..16], true, out);

    for (index, pixel) in out.iter_mut().enumerate() {
        let nibble = ((alpha >> (index * 4)) & 0xf) as u8 * 17;

        pixel[3] = nibble;
    }
}

/// Decodes one BC3 colour and interpolated-alpha block.
fn decode_bc3_block(block: &[u8], out: &mut [[u8; 4]; 16]) {
    let alpha0 = block[0];
    let alpha1 = block[1];
    let mut palette = [0u8; 8];

    palette[0] = alpha0;
    palette[1] = alpha1;

    if alpha0 > alpha1 {
        for index in 1..7u16 {
            palette[usize::from(index) + 1] = interpolate(alpha0, alpha1, 7 - index, index, 7);
        }
    } else {
        for index in 1..5u16 {
            palette[usize::from(index) + 1] = interpolate(alpha0, alpha1, 5 - index, index, 5);
        }

        palette[6] = 0;
        palette[7] = 255;
    }

    let mut bits = 0u64;

    for (index, byte) in block[2..8].iter().enumerate() {
        bits |= u64::from(*byte) << (index * 8);
    }

    decode_bc1_block(&block[8..16], true, out);

    for (index, pixel) in out.iter_mut().enumerate() {
        pixel[3] = palette[((bits >> (index * 3)) & 0x7) as usize];
    }
}

/// Expands one RGB565 endpoint to eight-bit components.
fn rgb565(value: u16) -> [u8; 3] {
    let red = ((value >> 11) & 0x1f) as u8;
    let green = ((value >> 5) & 0x3f) as u8;
    let blue = (value & 0x1f) as u8;

    [
        (red << 3) | (red >> 2),
        (green << 2) | (green >> 4),
        (blue << 3) | (blue >> 2),
    ]
}

/// Blends two RGB colours with integer weights.
fn mix(left: [u8; 3], right: [u8; 3], left_weight: u16, right_weight: u16, total: u16) -> [u8; 3] {
    [
        interpolate(left[0], right[0], left_weight, right_weight, total),
        interpolate(left[1], right[1], left_weight, right_weight, total),
        interpolate(left[2], right[2], left_weight, right_weight, total),
    ]
}

/// Blends two eight-bit values with integer weights, rounding to nearest.
fn interpolate(left: u8, right: u8, left_weight: u16, right_weight: u16, total: u16) -> u8 {
    let value = u16::from(left) * left_weight + u16::from(right) * right_weight;

    ((value + total / 2) / total) as u8
}
