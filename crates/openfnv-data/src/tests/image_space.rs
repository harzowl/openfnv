//! Image-space record decoding tests.

use super::fields;
use openfnv_core::{Rgba, Seconds};

use crate::{ImageSpace, ImageSpaceColumn, ImageSpaceModifier};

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

    let parameters = space.parameters;
    assert_eq!(parameters.first.eye_adapt_speed, first[0]);
    assert_eq!(parameters.first.blur_radius, first[1]);
    assert_eq!(parameters.first.reserved_first, first[2]);
    assert_eq!(parameters.first.emissive_multiplier, first[3]);
    assert_eq!(parameters.first.reserved_last, first[14]);
    assert_eq!(parameters.second.first, 0.03);
    assert_eq!(parameters.second.second, 0.8);
    assert_eq!(parameters.second.third, 0.2);
    assert_eq!(parameters.third.first, 0.5);
    assert_eq!(parameters.third.second, 0.5);
    assert_eq!(parameters.third.third, 0.02);
    assert_eq!(parameters.fourth.first, 0.1);
    assert_eq!(parameters.fourth.fourth, 4.0);
    assert_eq!(parameters.color_and_alpha.saturation, color_and_alpha[0]);
    assert_eq!(
        parameters.color_and_alpha.contrast_pivot,
        color_and_alpha[1]
    );
    assert_eq!(parameters.color_and_alpha.contrast, color_and_alpha[2]);
    assert_eq!(parameters.color_and_alpha.brightness, color_and_alpha[3]);
    assert_eq!(parameters.color_and_alpha.tint_red, color_and_alpha[4]);
    assert_eq!(parameters.color_and_alpha.tint_alpha, color_and_alpha[7]);
    assert_eq!(parameters.color_and_alpha.fade_red, color_and_alpha[8]);
    assert_eq!(parameters.color_and_alpha.fade_alpha, color_and_alpha[11]);
    assert_eq!(parameters.shader_constants, 15);
}

#[test]
fn shifts_short_image_space_parameter_blocks_like_the_retail_loader() {
    let source: Vec<f32> = (0..33).map(|index| index as f32 + 1.0).collect();
    let raw = byte_keys(&source);
    let space = ImageSpace::decode(fields([(b"DNAM", &raw)])).expect("image space");

    let parameters = space.parameters;
    assert_eq!(parameters.first.eye_adapt_speed, source[0]);
    assert_eq!(parameters.first.blur_radius, source[1]);
    assert_eq!(parameters.first.reserved_first, source[2]);
    assert_eq!(parameters.first.tree_dimmer, source[13]);
    assert_eq!(parameters.first.reserved_last, 1.0);
    assert_eq!(
        (
            parameters.second.first,
            parameters.second.second,
            parameters.second.third
        ),
        (15.0, 16.0, 17.0)
    );
    assert_eq!(
        (
            parameters.third.first,
            parameters.third.second,
            parameters.third.third
        ),
        (18.0, 19.0, 20.0)
    );
    assert_eq!(
        (
            parameters.fourth.first,
            parameters.fourth.second,
            parameters.fourth.third,
            parameters.fourth.fourth
        ),
        (21.0, 22.0, 23.0, 24.0)
    );
    assert_eq!(parameters.color_and_alpha.saturation, 25.0);
    assert_eq!(parameters.color_and_alpha.brightness, 28.0);
    assert_eq!(parameters.color_and_alpha.tint_red, 29.0);
    assert_eq!(parameters.color_and_alpha.tint_green, 30.0);
    assert_eq!(parameters.color_and_alpha.tint_blue, 31.0);
    assert_eq!(parameters.color_and_alpha.tint_alpha, 32.0);
    assert_eq!(parameters.color_and_alpha.fade_red, 33.0);
    assert_eq!(parameters.color_and_alpha.fade_alpha, 0.0);
    assert_eq!(parameters.shader_constants, 0);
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
    assert_eq!(
        modifier.row_at(13, ImageSpaceColumn::Multiply, Seconds::new(0.5)),
        3.0
    );
    assert_eq!(
        modifier.row_at(20, ImageSpaceColumn::Add, Seconds::new(0.5)),
        3.0
    );
    assert_eq!(
        modifier.row_at(0, ImageSpaceColumn::Multiply, Seconds::new(0.5)),
        1.0
    );
    assert_eq!(
        modifier.row_at(0, ImageSpaceColumn::Add, Seconds::new(0.5)),
        0.0
    );
    assert_eq!(
        modifier.tint_at(Seconds::new(0.5)),
        Rgba::new(0.5, 0.25, 0.75, 1.0)
    );
    assert_eq!(
        modifier.fade_at(Seconds::new(0.5)),
        Rgba::new(0.5, 0.25, 0.75, 1.0)
    );
}
