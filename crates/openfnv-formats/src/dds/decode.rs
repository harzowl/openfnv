use crate::dds::bc::{BLOCK_PIXELS, Rgba, decode_bc1_block, decode_bc2_block, decode_bc3_block};
use crate::dds::format::{
    BC1_BLOCK_BYTES, BC23_BLOCK_BYTES, BLOCK_EDGE, DdsFormat, RGB8_BYTES, RGBA8_BYTES,
};
use crate::dds::image::DdsLevel;

/// Byte offset of alpha in RGBA8 output.
const RGBA_ALPHA_INDEX: usize = 3;

/// Decodes one level to tightly packed RGBA8.
pub(crate) fn decode_level(format: DdsFormat, has_alpha: bool, level: &DdsLevel) -> Vec<u8> {
    match format {
        DdsFormat::Bc1 | DdsFormat::Bc2 | DdsFormat::Bc3 => decode_compressed(format, level),
        DdsFormat::Rgba8 | DdsFormat::Bgra8 | DdsFormat::Bgr8 | DdsFormat::Rgb8 => {
            decode_uncompressed(format, has_alpha, level)
        }
    }
}

/// Decodes a BC1, BC2, or BC3 level.
fn decode_compressed(format: DdsFormat, level: &DdsLevel) -> Vec<u8> {
    let block_bytes = match format {
        DdsFormat::Bc1 => BC1_BLOCK_BYTES,
        DdsFormat::Bc2 | DdsFormat::Bc3 => BC23_BLOCK_BYTES,
        _ => return empty_level(level),
    };
    let blocks_x = level.width.div_ceil(BLOCK_EDGE as u32) as usize;
    let blocks_y = level.height.div_ceil(BLOCK_EDGE as u32) as usize;
    let mut output = empty_level(level);

    for block_y in 0..blocks_y {
        for block_x in 0..blocks_x {
            let offset = (block_y * blocks_x + block_x) * block_bytes;
            let Some(block) = level.data.get(offset..offset + block_bytes) else {
                continue;
            };
            let pixels = match format {
                DdsFormat::Bc1 => decode_bc1_block(block),
                DdsFormat::Bc2 => decode_bc2_block(block),
                _ => decode_bc3_block(block),
            };

            write_block(
                &mut output,
                level.width,
                level.height,
                block_x,
                block_y,
                &pixels,
            );
        }
    }

    output
}

/// Decodes an uncompressed level through its byte order.
fn decode_uncompressed(format: DdsFormat, has_alpha: bool, level: &DdsLevel) -> Vec<u8> {
    let bytes_per_pixel = match format {
        DdsFormat::Rgba8 | DdsFormat::Bgra8 => RGBA8_BYTES,
        DdsFormat::Bgr8 | DdsFormat::Rgb8 => RGB8_BYTES,
        _ => return empty_level(level),
    };
    let mut output = empty_level(level);

    for (pixel, target) in output.chunks_exact_mut(RGBA8_BYTES).enumerate() {
        let offset = pixel * bytes_per_pixel;
        let Some(source) = level.data.get(offset..offset + bytes_per_pixel) else {
            continue;
        };
        let (red, green, blue) = if matches!(format, DdsFormat::Bgra8 | DdsFormat::Bgr8) {
            (source[2], source[1], source[0])
        } else {
            (source[0], source[1], source[2])
        };
        let alpha = if has_alpha {
            source.get(RGBA_ALPHA_INDEX).copied().unwrap_or(u8::MAX)
        } else {
            u8::MAX
        };

        target.copy_from_slice(&[red, green, blue, alpha]);
    }

    output
}

/// Returns a zero-filled RGBA8 buffer for one level.
fn empty_level(level: &DdsLevel) -> Vec<u8> {
    let pixels = level.width as usize * level.height as usize;

    vec![0u8; pixels * RGBA8_BYTES]
}

/// Writes one decoded block into the level buffer, clipping partial edges.
fn write_block(
    output: &mut [u8],
    level_width: u32,
    level_height: u32,
    block_x: usize,
    block_y: usize,
    pixels: &[Rgba; BLOCK_PIXELS],
) {
    let width = level_width as usize;
    let height = level_height as usize;

    for row in 0..BLOCK_EDGE {
        let y = block_y * BLOCK_EDGE + row;

        if y >= height {
            continue;
        }

        for column in 0..BLOCK_EDGE {
            let x = block_x * BLOCK_EDGE + column;

            if x >= width {
                continue;
            }

            let pixel = pixels[row * BLOCK_EDGE + column];
            let offset = (y * width + x) * RGBA8_BYTES;
            let Some(target) = output.get_mut(offset..offset + RGBA8_BYTES) else {
                continue;
            };

            target.copy_from_slice(&[pixel.red, pixel.green, pixel.blue, pixel.alpha]);
        }
    }
}
