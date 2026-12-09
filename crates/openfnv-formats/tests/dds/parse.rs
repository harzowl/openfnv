use openfnv_formats::dds::{DdsFormat, DdsImage};

use crate::support::{self as builder, BGRA_MASKS, DdsBuilder, Masks, RGBA_MASKS};

#[test]
fn parses_a_bc1_texture() {
    let payload = builder::bc1_block(0xF800, 0x001F, 0);
    let bytes = builder::bc1_texture(0xF800, 0x001F, 0);
    let image = DdsImage::parse(&bytes).expect("valid DDS should parse");

    assert_eq!(image.width, 4);
    assert_eq!(image.height, 4);
    assert_eq!(image.format, DdsFormat::Bc1);
    assert!(!image.has_alpha);
    assert_eq!(image.levels.len(), 1);
    assert_eq!(image.levels[0].width, 4);
    assert_eq!(image.levels[0].height, 4);
    assert_eq!(image.levels[0].data, payload);
}

#[test]
fn parses_a_byte_swapped_header() {
    let payload = builder::bc1_block(0xF800, 0x001F, 0);
    let bytes = DdsBuilder::new()
        .size(2, 2)
        .bc1()
        .payload(&payload)
        .big_endian()
        .build();
    let image = DdsImage::parse(&bytes).expect("byte-swapped DDS should parse");

    assert_eq!(image.width, 2);
    assert_eq!(image.height, 2);
    assert_eq!(image.format, DdsFormat::Bc1);
}

#[test]
fn keeps_the_mip_chain() {
    let bytes = builder::bc1_mip_texture();
    let image = DdsImage::parse(&bytes).expect("mip chain should parse");
    let dimensions: Vec<(u32, u32)> = image
        .levels
        .iter()
        .map(|level| (level.width, level.height))
        .collect();
    let lengths: Vec<usize> = image.levels.iter().map(|level| level.data.len()).collect();

    assert_eq!(dimensions, [(4, 4), (2, 2), (1, 1)]);
    assert_eq!(lengths, [8, 8, 8]);
}

#[test]
fn treats_one_declared_mip_as_a_single_level() {
    let payload = builder::solid_bc1(0xF800);
    let bytes = DdsBuilder::new()
        .size(4, 4)
        .mips(1)
        .bc1()
        .payload(&payload)
        .build();
    let image = DdsImage::parse(&bytes).expect("single level should parse");

    assert_eq!(image.levels.len(), 1);
}

#[test]
fn classifies_uncompressed_alpha() {
    let with_alpha = builder::uncompressed_texture(1, 1, 32, RGBA_MASKS, &[1, 2, 3, 4]);
    let without_alpha = builder::uncompressed_texture(
        1,
        1,
        32,
        Masks {
            alpha: 0,
            ..BGRA_MASKS
        },
        &[4, 3, 2, 0],
    );
    let opaque = DdsImage::parse(&with_alpha).expect("RGBA should parse");
    let no_alpha = DdsImage::parse(&without_alpha).expect("BGRX should parse");

    assert_eq!(opaque.format, DdsFormat::Rgba8);
    assert!(opaque.has_alpha);
    assert_eq!(no_alpha.format, DdsFormat::Bgra8);
    assert!(!no_alpha.has_alpha);
}
