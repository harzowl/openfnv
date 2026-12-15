//! Image-space record decoding tests.

use super::fields;
use crate::{ImageSpace, ImageSpaceModifier};

fn byte_keys(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

#[test]
fn decodes_a_full_image_space_parameter_block() {
    let mut raw = Vec::new();
    let first: [f32; 15] = std::array::from_fn(|index| index as f32);
    let color_and_alpha = [
        1.1f32, 0.2, 1.1, 1.0, 0.984, 0.568, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0,
    ];
    raw.extend(byte_keys(&first));
    raw.extend(byte_keys(&[0.03, 0.8, 0.2]));
    raw.extend(byte_keys(&[0.5, 0.5, 0.02]));
    raw.extend(byte_keys(&[0.1, 0.2, 0.3, 4.0]));
    raw.extend(byte_keys(&color_and_alpha));
    raw.extend_from_slice(&15u32.to_le_bytes());

    let space = ImageSpace::decode(fields([(b"EDID", b"NVDefaultExterior\0"), (b"DNAM", &raw)]))
        .expect("image space");

    assert_eq!(space.editor_id.as_deref(), Some("NVDefaultExterior"));
    assert_eq!(space.parameters.first, first);
    assert_eq!(space.parameters.second, [0.03, 0.8, 0.2]);
    assert_eq!(space.parameters.third, [0.5, 0.5, 0.02]);
    assert_eq!(space.parameters.fourth, [0.1, 0.2, 0.3, 4.0]);
    assert_eq!(space.parameters.color_and_alpha, color_and_alpha);
    assert_eq!(space.parameters.shader_constants, 15);
}

#[test]
fn shifts_short_image_space_parameter_blocks_like_the_retail_loader() {
    let source: Vec<f32> = (0..33).map(|index| index as f32 + 1.0).collect();
    let raw = byte_keys(&source);
    let space = ImageSpace::decode(fields([(b"DNAM", &raw)])).expect("image space");

    assert_eq!(space.parameters.first[..14], source[..14]);
    assert_eq!(space.parameters.first[14], 1.0);
    assert_eq!(space.parameters.second, [15.0, 16.0, 17.0]);
    assert_eq!(space.parameters.third, [18.0, 19.0, 20.0]);
    assert_eq!(space.parameters.fourth, [21.0, 22.0, 23.0, 24.0]);
    assert_eq!(
        space.parameters.color_and_alpha,
        [
            25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 32.0, 33.0, 0.0, 0.0, 0.0
        ]
    );
    assert_eq!(space.parameters.shader_constants, 0);
}

#[test]
fn decodes_image_space_modifier_rows_and_defaults() {
    let keys = byte_keys(&[0.0, 2.0, 1.0, 4.0]);
    let colors = byte_keys(&[0.0, 0.5, 0.25, 0.75, 1.0]);
    let mut header = vec![0u8; 244];
    header[0] = 1;
    header[4..8].copy_from_slice(&3.0f32.to_le_bytes());

    let modifier = ImageSpaceModifier::decode(fields([
        (b"EDID", b"WeatherIS\0"),
        (b"DNAM", &header),
        (&[13, b'I', b'A', b'D'], &keys),
        (&[20 | 0x40, b'I', b'A', b'D'], &keys),
        (b"TNAM", &colors),
        (b"NAM3", &colors),
    ]))
    .expect("modifier");

    assert_eq!(modifier.editor_id.as_deref(), Some("WeatherIS"));
    assert!(modifier.override_time);
    assert_eq!(modifier.duration, 3.0);
    assert_eq!(modifier.row_at(13, 0, 0.5), 3.0);
    assert_eq!(modifier.row_at(20, 1, 0.5), 3.0);
    assert_eq!(modifier.row_at(0, 0, 0.5), 1.0);
    assert_eq!(modifier.row_at(0, 1, 0.5), 0.0);
    assert_eq!(modifier.tint_at(0.5), [0.5, 0.25, 0.75, 1.0]);
    assert_eq!(modifier.fade_at(0.5), [0.5, 0.25, 0.75, 1.0]);
}
