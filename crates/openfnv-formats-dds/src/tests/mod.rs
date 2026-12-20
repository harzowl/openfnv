//! Synthetic and retail DDS tests.

mod decode;
mod hardening;

use openfnv_formats_bsa::Archive;

use crate::{Dds, DdsError, PixelFormat};

fn four_cc(value: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*value)
}

fn write_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn header(width: u32, height: u32, depth: u32, mipmaps: u32, format: u32, bits: u32) -> Vec<u8> {
    let mut bytes = vec![0u8; 128];

    bytes[..4].copy_from_slice(b"DDS ");
    write_u32(&mut bytes, 4, 124);
    write_u32(&mut bytes, 12, height);
    write_u32(&mut bytes, 16, width);
    write_u32(&mut bytes, 24, depth);
    write_u32(&mut bytes, 28, mipmaps);
    write_u32(&mut bytes, 76, 32);
    write_u32(&mut bytes, 84, format);
    write_u32(&mut bytes, 88, bits);

    bytes
}

fn texture(
    width: u32,
    height: u32,
    mipmaps: u32,
    format: u32,
    bits: u32,
    payload: usize,
) -> Vec<u8> {
    let mut bytes = header(width, height, 1, mipmaps, format, bits);
    bytes.resize(128 + payload, 0);

    bytes
}

#[test]
fn parses_a_dxt1_texture() {
    let dds = Dds::from_bytes(texture(4, 4, 1, four_cc(b"DXT1"), 0, 8)).expect("dds");

    assert_eq!(dds.width(), 4);
    assert_eq!(dds.height(), 4);
    assert_eq!(dds.depth(), 1);
    assert_eq!(dds.mipmap_count(), 1);
    assert_eq!(dds.format(), PixelFormat::Dxt1);
    assert_eq!(
        dds.levels(),
        [crate::MipLevel {
            width: 4,
            height: 4,
            offset: 0,
            size: 8
        }]
    );
}

#[test]
fn parses_dxt5_mip_offsets() {
    let dds = Dds::from_bytes(texture(8, 8, 2, four_cc(b"DXT5"), 0, 80)).expect("dds");

    assert_eq!(dds.mipmap_count(), 2);
    assert_eq!(dds.levels()[0].size, 64);
    assert_eq!(dds.levels()[1].size, 16);
    assert_eq!(dds.levels()[1].offset, 64);
    assert_eq!(dds.levels()[1].width, 4);
    assert_eq!(dds.levels()[1].height, 4);
}

#[test]
fn parses_an_uncompressed_texture() {
    let dds = Dds::from_bytes(texture(2, 2, 1, 0, 32, 16)).expect("dds");

    assert_eq!(
        dds.format(),
        PixelFormat::Uncompressed { bytes_per_pixel: 4 }
    );
    assert_eq!(dds.levels()[0].size, 16);
}

#[test]
fn recognises_the_other_block_formats() {
    for (code, format) in [
        (b"DXT3", PixelFormat::Dxt3),
        (b"ATI1", PixelFormat::Ati1),
        (b"ATI2", PixelFormat::Ati2),
    ] {
        let dds = Dds::from_bytes(texture(4, 4, 1, four_cc(code), 0, 16)).expect("dds");

        assert_eq!(dds.format(), format);
    }
}

#[test]
fn rejects_a_missing_magic() {
    let mut bytes = texture(4, 4, 1, four_cc(b"DXT1"), 0, 8);
    bytes[0] = b'X';

    assert!(matches!(
        Dds::from_bytes(bytes),
        Err(DdsError::MissingMagic)
    ));
}

#[test]
fn rejects_a_short_header() {
    assert!(matches!(
        Dds::from_bytes(vec![0; 64]),
        Err(DdsError::TooShort { .. })
    ));
}

#[test]
fn rejects_a_bad_header_size() {
    let mut bytes = texture(4, 4, 1, four_cc(b"DXT1"), 0, 8);
    write_u32(&mut bytes, 4, 100);

    assert!(matches!(
        Dds::from_bytes(bytes),
        Err(DdsError::InvalidHeaderSize { .. })
    ));
}

#[test]
fn rejects_a_bad_pixel_format_size() {
    let mut bytes = texture(4, 4, 1, four_cc(b"DXT1"), 0, 8);
    write_u32(&mut bytes, 76, 24);

    assert!(matches!(
        Dds::from_bytes(bytes),
        Err(DdsError::InvalidPixelFormatSize { .. })
    ));
}

#[test]
fn rejects_a_zero_dimension() {
    assert!(matches!(
        Dds::from_bytes(texture(0, 4, 1, four_cc(b"DXT1"), 0, 8)),
        Err(DdsError::ZeroDimension)
    ));
}

#[test]
fn rejects_an_unsupported_format() {
    assert!(matches!(
        Dds::from_bytes(texture(4, 4, 1, four_cc(b"DX10"), 0, 8)),
        Err(DdsError::UnsupportedFormat { .. })
    ));
}

#[test]
fn rejects_an_invalid_uncompressed_bit_count() {
    assert!(matches!(
        Dds::from_bytes(texture(4, 4, 1, 0, 7, 8)),
        Err(DdsError::InvalidBitCount { .. })
    ));
}

#[test]
fn accepts_mips_below_the_shorter_dimension() {
    assert!(Dds::from_bytes(texture(8, 4, 4, four_cc(b"DXT1"), 0, 40)).is_ok());
}

#[test]
fn rejects_too_many_mips() {
    assert!(matches!(
        Dds::from_bytes(texture(4, 4, 10, four_cc(b"DXT1"), 0, 8)),
        Err(DdsError::InvalidMipmapCount { .. })
    ));
}

#[test]
fn rejects_a_truncated_payload() {
    assert!(matches!(
        Dds::from_bytes(texture(4, 4, 1, four_cc(b"DXT1"), 0, 7)),
        Err(DdsError::Truncated { .. })
    ));
}

#[test]
fn reads_a_real_texture_from_the_retail_archive() {
    let Some(path) = openfnv_test_support::game_data_file("Fallout - Textures.bsa") else {
        return;
    };
    let archive = Archive::open(&path).expect("open archive");
    let path = archive
        .list_all()
        .into_iter()
        .find(|entry| entry.as_str().ends_with(".dds"))
        .expect("texture");
    let bytes = archive.read(&path).expect("read texture");
    let dds = Dds::from_bytes(bytes).expect("parse texture");

    assert!(dds.width() > 0);
    assert!(dds.height() > 0);
    assert!(!dds.levels().is_empty());
    assert!(dds.data().len() >= dds.levels()[0].size);
}
