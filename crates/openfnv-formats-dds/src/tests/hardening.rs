//! Allocation, count-limit and mutation tests for the DDS reader.

use super::{four_cc, header, texture, write_u32};
use crate::{Dds, DdsError};

const MAX_MIPMAP_LEVELS: u32 = 32;

fn texture_with_depth(
    width: u32,
    height: u32,
    depth: u32,
    mipmaps: u32,
    format: u32,
    bits: u32,
    payload: usize,
) -> Vec<u8> {
    let mut bytes = header(width, height, depth, mipmaps, format, bits);
    bytes.resize(128 + payload, 0);

    bytes
}

fn level_size(width: u32, height: u32, depth: u32, format: u32, bits: u32) -> usize {
    let width = usize::try_from(width).expect("width fits");
    let height = usize::try_from(height).expect("height fits");
    let depth = usize::try_from(depth).expect("depth fits");
    let blocks = width.div_ceil(4) * height.div_ceil(4);

    match &format.to_le_bytes() {
        b"DXT1" | b"ATI1" => blocks * 8 * depth,
        b"DXT3" | b"DXT5" | b"ATI2" => blocks * 16 * depth,
        _ => width * height * depth * usize::try_from(bits / 8).expect("stride fits"),
    }
}

#[test]
fn rejects_absurd_dimensions_and_depth_with_checked_sizes() {
    let compressed = Dds::from_bytes(texture(u32::MAX, u32::MAX, 1, four_cc(b"DXT5"), 0, 0));
    assert!(matches!(compressed, Err(DdsError::Truncated { .. })));

    let depth = Dds::from_bytes(texture_with_depth(
        u32::MAX,
        u32::MAX,
        u32::MAX,
        1,
        0,
        64,
        0,
    ));
    assert!(matches!(depth, Err(DdsError::Truncated { .. })));

    let uncompressed = Dds::from_bytes(texture(u32::MAX, u32::MAX, 1, 0, 64, 0));
    assert!(matches!(uncompressed, Err(DdsError::Truncated { .. })));
}

#[test]
fn enforces_the_32_level_mip_boundary() {
    let at_limit = Dds::from_bytes(texture(
        1 << 31,
        1,
        MAX_MIPMAP_LEVELS,
        four_cc(b"DXT1"),
        0,
        0,
    ));
    assert!(matches!(at_limit, Err(DdsError::Truncated { .. })));

    let over_limit = Dds::from_bytes(texture(
        1 << 31,
        1,
        MAX_MIPMAP_LEVELS + 1,
        four_cc(b"DXT1"),
        0,
        0,
    ));
    assert!(matches!(
        over_limit,
        Err(DdsError::InvalidMipmapCount { count: 33 })
    ));
}

#[test]
fn preserves_cubemap_faces_and_rejects_dx10_array_headers() {
    let mut cubemap = texture(4, 4, 1, four_cc(b"DXT1"), 0, 8 * 6);
    write_u32(&mut cubemap, 112, 0x0000_fe00);

    let dds = Dds::from_bytes(cubemap).expect("cubemap layout");

    assert_eq!(dds.mipmap_count(), 1);
    assert_eq!(dds.levels()[0].size, 8);
    assert_eq!(dds.data().len(), 48);

    let mut array_header = header(4, 4, 1, 1, four_cc(b"DX10"), 0);
    array_header.extend_from_slice(&[0u8; 20]);
    write_u32(&mut array_header, 140, u32::MAX);

    assert!(matches!(
        Dds::from_bytes(array_header),
        Err(DdsError::UnsupportedFormat { .. })
    ));
}

#[test]
fn rejects_truncation_at_each_mip_boundary() {
    assert!(matches!(
        Dds::from_bytes(vec![0u8; 127]),
        Err(DdsError::TooShort { size: 127 })
    ));

    let first_level_only = Dds::from_bytes(texture(8, 8, 2, four_cc(b"DXT5"), 0, 64));
    assert!(matches!(
        first_level_only,
        Err(DdsError::Truncated {
            expected: 80,
            actual: 64
        })
    ));

    let one_byte_short = Dds::from_bytes(texture(8, 8, 2, four_cc(b"DXT5"), 0, 79));
    assert!(matches!(
        one_byte_short,
        Err(DdsError::Truncated {
            expected: 80,
            actual: 79
        })
    ));

    let exact = Dds::from_bytes(texture(8, 8, 2, four_cc(b"DXT5"), 0, 80));
    assert!(exact.is_ok());
}

#[test]
fn mip_layout_round_trips_for_supported_formats() {
    let cases = [
        (1, 1, 1, 1, b"DXT1", 0),
        (7, 5, 1, 3, b"DXT1", 0),
        (8, 8, 1, 4, b"DXT5", 0),
        (13, 9, 1, 4, b"ATI1", 0),
        (16, 2, 1, 5, b"ATI2", 0),
        (8, 8, 2, 3, b"DXT3", 0),
        (5, 7, 1, 1, b"\0\0\0\0", 32),
    ];

    for (width, height, depth, mipmaps, code, bits) in cases {
        let format = four_cc(code);
        let mut expected_sizes = Vec::new();
        let mut w = width;
        let mut h = height;
        let mut d = depth;
        let mut total = 0usize;

        for _ in 0..mipmaps {
            let size = level_size(w, h, d, format, bits);
            expected_sizes.push(size);
            total += size;
            w = (w / 2).max(1);
            h = (h / 2).max(1);
            d = (d / 2).max(1);
        }

        let bytes = texture_with_depth(width, height, depth, mipmaps, format, bits, total);
        let dds = Dds::from_bytes(bytes).expect("texture");

        assert_eq!(dds.levels().len(), expected_sizes.len());
        assert_eq!(dds.data().len(), total);

        let mut offset = 0usize;

        for (level, expected) in dds.levels().iter().zip(expected_sizes) {
            assert_eq!(level.offset, offset);
            assert_eq!(level.size, expected);
            offset += expected;
        }

        assert_eq!(offset, total);
    }
}

#[test]
fn seeded_mutations_keep_mip_invariants() {
    let base = texture(8, 8, 2, four_cc(b"DXT5"), 0, 80);
    let mut state = 0x9e37_79b9u32;

    for _ in 0..256 {
        let mut bytes = base.clone();

        for _ in 0..2 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);

            let index = state as usize % bytes.len();

            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            bytes[index] ^= (state >> 24) as u8;
        }

        let result = Dds::from_bytes(bytes);

        if let Ok(dds) = result {
            assert!(!dds.levels().is_empty());
            assert!(dds.levels().len() <= MAX_MIPMAP_LEVELS as usize);

            let mut offset = 0usize;

            for level in dds.levels() {
                assert_eq!(level.offset, offset);
                assert!(level.width > 0 && level.height > 0);
                offset = offset.checked_add(level.size).expect("offset");
            }

            assert!(offset <= dds.data().len());
        }
    }
}
