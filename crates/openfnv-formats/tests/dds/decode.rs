use openfnv_formats::dds::{DdsFormat, DdsImage};

use crate::support::{
    self as builder, BGR_MASKS, BGRA_MASKS, DdsBuilder, Masks, RGB_MASKS, RGBA_MASKS,
};

fn parse(bytes: &[u8]) -> DdsImage {
    DdsImage::parse(bytes).expect("synthetic DDS should parse")
}

fn decode_first_level(bytes: &[u8]) -> Vec<u8> {
    let image = parse(bytes);
    let levels = image.decode_rgba8();

    levels[0].data.clone()
}

fn first_row_alpha(bytes: &[u8]) -> Vec<u8> {
    decode_first_level(bytes)
        .chunks_exact(4)
        .take(4)
        .map(|pixel| pixel[3])
        .collect()
}

fn alpha_selectors() -> [u8; 16] {
    let mut selectors = [0u8; 16];
    selectors[1] = 1;
    selectors[2] = 2;
    selectors[3] = 7;
    selectors
}

#[test]
fn decodes_bc1_four_colour_blocks() {
    let bytes = builder::bc1_texture(0xF800, 0x001F, 0xE4);
    let decoded = decode_first_level(&bytes);
    let first_row = [
        255, 0, 0, 255, 0, 0, 255, 255, 170, 0, 85, 255, 85, 0, 170, 255,
    ];

    assert_eq!(&decoded[..16], &first_row[..]);
    assert_eq!(&decoded[16..20], &[255, 0, 0, 255]);
    assert_eq!(decoded.len(), 64);
}

#[test]
fn decodes_bc1_transparent_mode() {
    let bytes = builder::bc1_texture(0x001F, 0xF800, 0xE4);
    let decoded = decode_first_level(&bytes);
    let first_row = [0, 0, 255, 255, 255, 0, 0, 255, 127, 0, 127, 255, 0, 0, 0, 0];

    assert_eq!(&decoded[..16], &first_row[..]);
}

#[test]
fn decodes_bc2_explicit_alpha() {
    let alpha = [0x0F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
    let bytes = builder::bc2_texture(alpha, 0xFFFF, 0xFFFF, 0);
    let decoded = decode_first_level(&bytes);
    let first_row = [
        255, 255, 255, 255, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255, 255,
    ];

    assert_eq!(&decoded[..16], &first_row[..]);
}

#[test]
fn decodes_bc3_six_step_alpha() {
    let bytes = builder::bc3_texture([255, 0], alpha_selectors(), 0xFFFF, 0xFFFF, 0);

    assert_eq!(first_row_alpha(&bytes), [255, 0, 218, 36]);
    assert_eq!(&decode_first_level(&bytes)[..3], &[255, 255, 255]);
}

#[test]
fn decodes_bc3_four_step_alpha() {
    let bytes = builder::bc3_texture([0, 255], alpha_selectors(), 0xFFFF, 0xFFFF, 0);

    assert_eq!(first_row_alpha(&bytes), [0, 255, 51, 255]);
}

#[test]
fn averages_alpha_for_a_specular_mask() {
    let payload = [10u8, 20, 30, 40, 50, 60, 70, 80];
    let bytes = builder::uncompressed_texture(2, 1, 32, RGBA_MASKS, &payload);

    let image = parse(&bytes);
    assert!((image.alpha_mean().expect("alpha is present") - 60.0 / 255.0).abs() < 1e-6);
}

#[test]
fn a_colour_format_has_no_alpha_mean() {
    let bytes = builder::bc1_texture(0xF800, 0x001F, 0xE4);

    assert_eq!(parse(&bytes).alpha_mean(), None);
}

#[test]
fn decodes_uncompressed_rgba8() {
    let payload = [
        10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160,
    ];
    let bytes = builder::uncompressed_texture(2, 2, 32, RGBA_MASKS, &payload);

    assert_eq!(decode_first_level(&bytes), payload);
}

#[test]
fn decodes_uncompressed_bgra8_without_alpha() {
    let masks = Masks {
        alpha: 0,
        ..BGRA_MASKS
    };
    let payload = [30u8, 20, 10, 0, 60, 50, 40, 0];
    let bytes = builder::uncompressed_texture(2, 1, 32, masks, &payload);

    assert_eq!(
        decode_first_level(&bytes),
        [10, 20, 30, 255, 40, 50, 60, 255]
    );
}

#[test]
fn decodes_uncompressed_24_bit_bgr() {
    let payload = [30u8, 20, 10, 60, 50, 40];
    let bytes = builder::uncompressed_texture(2, 1, 24, BGR_MASKS, &payload);
    let image = parse(&bytes);

    assert_eq!(image.format, DdsFormat::Bgr8);
    assert_eq!(
        image.decode_rgba8()[0].data,
        [10, 20, 30, 255, 40, 50, 60, 255]
    );
}

#[test]
fn decodes_uncompressed_24_bit_rgb() {
    let payload = [10u8, 20, 30, 40, 50, 60];
    let bytes = builder::uncompressed_texture(2, 1, 24, RGB_MASKS, &payload);
    let image = parse(&bytes);

    assert_eq!(image.format, DdsFormat::Rgb8);
    assert_eq!(
        image.decode_rgba8()[0].data,
        [10, 20, 30, 255, 40, 50, 60, 255]
    );
}

#[test]
fn leaves_colour_space_to_the_caller() {
    let payload = [128u8, 64, 32, 16];
    let bytes = builder::uncompressed_texture(1, 1, 32, RGBA_MASKS, &payload);

    // No gamma curve is applied: 128 stays 128 and alpha stays linear.
    assert_eq!(decode_first_level(&bytes), payload);
}

#[test]
fn decodes_every_mip_level() {
    let bytes = builder::bc1_mip_texture();
    let image = parse(&bytes);
    let decoded = image.decode_rgba8();
    let lengths: Vec<usize> = decoded.iter().map(|level| level.data.len()).collect();

    assert_eq!(lengths, [64, 16, 4]);
    assert_eq!(&decoded[0].data[..4], &[255, 0, 0, 255]);
    assert_eq!(&decoded[1].data[..4], &[0, 255, 0, 255]);
    assert_eq!(&decoded[2].data[..4], &[0, 0, 255, 255]);
}

#[test]
fn decodes_partial_edge_blocks() {
    let payload = builder::bc1_block(0xF800, 0x001F, 0xE4);
    let bytes = DdsBuilder::new().size(3, 2).bc1().payload(&payload).build();
    let decoded = decode_first_level(&bytes);
    let expected = [
        255, 0, 0, 255, 0, 0, 255, 255, 170, 0, 85, 255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0,
        255,
    ];

    assert_eq!(decoded.len(), 24);
    assert_eq!(decoded, expected);
}
