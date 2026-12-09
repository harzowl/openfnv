use openfnv_formats::dds::{DdsError, DdsImage, FourCc};

use crate::support::{self as builder, DdsBuilder, Masks, RGBA_MASKS};

#[test]
fn rejects_a_truncated_header() {
    let bytes = DdsBuilder::new()
        .payload(&builder::solid_bc1(0xF800))
        .build();
    let error = DdsImage::parse(&bytes[..64]).expect_err("header is truncated");

    assert!(matches!(
        error,
        DdsError::TruncatedHeader {
            needed: 128,
            actual: 64
        }
    ));
}

#[test]
fn rejects_a_bad_magic() {
    let bytes = DdsBuilder::new().bad_magic().build();
    let error = DdsImage::parse(&bytes).expect_err("magic is wrong");

    assert!(matches!(error, DdsError::BadMagic { magic } if magic == *b"XXXX"));
}

#[test]
fn rejects_a_bad_header_size() {
    let bytes = DdsBuilder::new().header_size(123).build();
    let error = DdsImage::parse(&bytes).expect_err("header size is wrong");

    assert!(matches!(error, DdsError::InvalidHeaderSize { size: 123 }));
}

#[test]
fn rejects_missing_required_flags() {
    let bytes = DdsBuilder::new().flags(0x1000).build();
    let error = DdsImage::parse(&bytes).expect_err("required flags are missing");

    assert!(matches!(error, DdsError::MissingFlags { .. }));
}

#[test]
fn rejects_a_bad_pixel_format_size() {
    let bytes = DdsBuilder::new().pixel_format_size(31).build();
    let error = DdsImage::parse(&bytes).expect_err("pixel-format size is wrong");

    assert!(matches!(
        error,
        DdsError::InvalidPixelFormatSize { size: 31 }
    ));
}

#[test]
fn rejects_zero_dimensions() {
    let bytes = DdsBuilder::new().size(0, 4).build();
    let error = DdsImage::parse(&bytes).expect_err("width is zero");

    assert!(matches!(error, DdsError::InvalidDimensions { .. }));
}

#[test]
fn rejects_bad_caps() {
    let bytes = DdsBuilder::new().caps(0).build();
    let error = DdsImage::parse(&bytes).expect_err("caps are incomplete");

    assert!(matches!(error, DdsError::InvalidCaps { .. }));
}

#[test]
fn rejects_an_unknown_four_cc() {
    let bytes = DdsBuilder::new().four_cc(*b"ABCD").build();
    let error = DdsImage::parse(&bytes).expect_err("FourCC is unknown");

    assert!(
        matches!(error, DdsError::UnsupportedFourCc { four_cc } if four_cc.bytes() == *b"ABCD")
    );
}

#[test]
fn rejects_premultiplied_dxt2_and_dxt4() {
    let dxt2 = DdsBuilder::new().four_cc(*b"DXT2").build();
    let dxt4 = DdsBuilder::new().four_cc(*b"DXT4").build();

    let error2 = DdsImage::parse(&dxt2).expect_err("DXT2 is rejected");
    let error4 = DdsImage::parse(&dxt4).expect_err("DXT4 is rejected");

    assert!(matches!(error2, DdsError::PremultipliedAlpha { four_cc } if four_cc == FourCc::DXT2));
    assert!(matches!(error4, DdsError::PremultipliedAlpha { four_cc } if four_cc == FourCc::DXT4));
}

#[test]
fn rejects_dx10_headers() {
    let bytes = DdsBuilder::new().four_cc(*b"DX10").build();
    let error = DdsImage::parse(&bytes).expect_err("DX10 is rejected");

    assert!(matches!(error, DdsError::Dx10Header));
}

#[test]
fn rejects_unsupported_bit_depths_and_masks() {
    let sixteen_bit = DdsBuilder::new().rgb(16, RGBA_MASKS).build();
    let bad_masks = DdsBuilder::new()
        .rgb(
            32,
            Masks {
                red: 0,
                green: 0,
                blue: 0,
                alpha: 0,
            },
        )
        .build();

    let bit_error = DdsImage::parse(&sixteen_bit).expect_err("16-bit is rejected");
    let mask_error = DdsImage::parse(&bad_masks).expect_err("masks are rejected");

    assert!(matches!(
        bit_error,
        DdsError::UnsupportedBitDepth { bits_per_pixel: 16 }
    ));
    assert!(matches!(
        mask_error,
        DdsError::UnsupportedChannelMasks { .. }
    ));
}

#[test]
fn rejects_a_missing_pixel_format_kind() {
    let bytes = DdsBuilder::new().pixel_flags(0).build();
    let error = DdsImage::parse(&bytes).expect_err("pixel format is not RGB or FourCC");

    assert!(matches!(error, DdsError::UnsupportedPixelFormat));
}

#[test]
fn rejects_truncated_payload() {
    let bytes = DdsBuilder::new().size(4, 4).bc1().payload(&[]).build();
    let error = DdsImage::parse(&bytes).expect_err("payload is missing");

    assert!(matches!(
        error,
        DdsError::TruncatedData {
            level: 0,
            expected: 8,
            actual: 0
        }
    ));
}

#[test]
fn rejects_trailing_payload_bytes() {
    let bytes = DdsBuilder::new()
        .size(4, 4)
        .bc1()
        .payload(&[0u8; 9])
        .build();
    let error = DdsImage::parse(&bytes).expect_err("payload is too long");

    assert!(matches!(
        error,
        DdsError::SizeMismatch {
            expected: 8,
            actual: 9
        }
    ));
}

#[test]
fn rejects_a_mip_count_beyond_the_chain() {
    let bytes = DdsBuilder::new().size(4, 4).mips(4).bc1().build();
    let error = DdsImage::parse(&bytes).expect_err("mip count is too large");

    assert!(matches!(
        error,
        DdsError::InvalidMipCount {
            declared: 4,
            limit: 3
        }
    ));
}

#[test]
fn rejects_volume_textures() {
    let bytes = DdsBuilder::new().volume().build();
    let error = DdsImage::parse(&bytes).expect_err("volumes are rejected");

    assert!(matches!(error, DdsError::VolumeTexture));
}

#[test]
fn rejects_incomplete_and_complete_cube_maps() {
    let incomplete = DdsBuilder::new().cube_faces(0x400).build();
    let complete = DdsBuilder::new()
        .cube_faces(builder::all_cube_faces())
        .build();

    let face_error = DdsImage::parse(&incomplete).expect_err("faces are missing");
    let cube_error = DdsImage::parse(&complete).expect_err("cube maps are unsupported");

    assert!(matches!(
        face_error,
        DdsError::IncompleteCubeMap { faces: 0x400 }
    ));
    assert!(matches!(cube_error, DdsError::CubeMap));
}
