//! Synthetic base-mip decoding tests.

use super::{Dds, DdsError, four_cc, header, texture};
use crate::RgbaImage;

/// Builds one DDS containing a single compressed block format payload.
fn block_texture(width: u32, height: u32, format: &[u8; 4], payload: Vec<u8>) -> Vec<u8> {
    let mut bytes = header(width, height, 1, 1, four_cc(format), 0);
    bytes.extend_from_slice(&payload);

    bytes
}

/// Builds one 4x4 BC colour block with endpoint and selector words.
fn color_block(color0: u16, color1: u16, indices: u32) -> [u8; 8] {
    let mut block = [0u8; 8];
    block[..2].copy_from_slice(&color0.to_le_bytes());
    block[2..4].copy_from_slice(&color1.to_le_bytes());
    block[4..].copy_from_slice(&indices.to_le_bytes());

    block
}

/// Decodes one 4x4 block format texture and returns its RGBA8 base image.
fn decode_block(format: &[u8; 4], payload: Vec<u8>) -> RgbaImage {
    Dds::from_bytes(block_texture(4, 4, format, payload))
        .expect("dds")
        .decode_base_rgba8()
        .expect("decode")
}

#[test]
fn decodes_dxt1_blocks_into_rgba_pixels() {
    let image = decode_block(b"DXT1", color_block(0xf800, 0x001f, 0).to_vec());

    assert_eq!((image.width(), image.height()), (4, 4));
    assert_eq!(&image.pixels()[..4], &[255, 0, 0, 255]);
    assert_eq!(&image.pixels()[60..64], &[255, 0, 0, 255]);
}

#[test]
fn decodes_dxt1_three_colour_mode_transparency() {
    let image = decode_block(b"DXT1", color_block(0x001f, 0xf800, u32::MAX).to_vec());

    assert_eq!(&image.pixels()[..4], &[0, 0, 0, 0]);
}

#[test]
fn decodes_dxt1_odd_dimensions_without_copying_padding() {
    let payload = [
        color_block(0x07e0, 0x0000, 0),
        color_block(0x001f, 0x0000, 0),
    ]
    .concat();
    let image = Dds::from_bytes(block_texture(5, 3, b"DXT1", payload))
        .expect("dds")
        .decode_base_rgba8()
        .expect("decode");

    assert_eq!((image.width(), image.height()), (5, 3));
    assert_eq!(image.pixels().len(), 5 * 3 * 4);
    assert_eq!(&image.pixels()[..4], &[0, 255, 0, 255]);
    assert_eq!(&image.pixels()[4 * 4..4 * 4 + 4], &[0, 0, 255, 255]);
}

#[test]
fn decodes_dxt3_explicit_alpha_and_dxt5_interpolated_alpha() {
    let color = color_block(0xf800, 0x001f, 0);
    let mut explicit = vec![0u8; 8];
    explicit[0] = 0x10;
    explicit.extend_from_slice(&color);

    let image = decode_block(b"DXT3", explicit);

    assert_eq!(&image.pixels()[..4], &[255, 0, 0, 0]);
    assert_eq!(&image.pixels()[4..8], &[255, 0, 0, 17]);

    let mut interpolated = vec![100u8, 10];
    interpolated.extend_from_slice(&[2, 0, 0, 0, 0, 0]);
    interpolated.extend_from_slice(&color);

    let image = decode_block(b"DXT5", interpolated);

    assert_eq!(&image.pixels()[..4], &[255, 0, 0, 87]);
}

#[test]
fn decodes_uncompressed_three_and_four_byte_pixels() {
    let image = Dds::from_bytes(texture_with_payload(2, 1, 0, 24, &[1, 2, 3, 4, 5, 6]))
        .expect("dds")
        .decode_base_rgba8()
        .expect("decode");

    assert_eq!(image.pixels(), &[1, 2, 3, 255, 4, 5, 6, 255]);

    let image = Dds::from_bytes(texture_with_payload(1, 1, 0, 32, &[7, 8, 9, 10]))
        .expect("dds")
        .decode_base_rgba8()
        .expect("decode");

    assert_eq!(image.pixels(), &[7, 8, 9, 10]);
}

#[test]
fn rejects_decoding_unsupported_pixel_layouts() {
    let dds = Dds::from_bytes(texture(4, 4, 1, four_cc(b"ATI1"), 0, 8)).expect("dds");

    assert!(matches!(
        dds.decode_base_rgba8(),
        Err(DdsError::UnsupportedDecoding)
    ));
}

/// Builds one DDS header plus raw payload bytes.
fn texture_with_payload(
    width: u32,
    height: u32,
    format: u32,
    bits: u32,
    payload: &[u8],
) -> Vec<u8> {
    let mut bytes = header(width, height, 1, 1, format, bits);
    bytes.extend_from_slice(payload);

    bytes
}
