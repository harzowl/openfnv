//! Image-space uniform packing tests.

use bevy::prelude::Vec4;
use openfnv_core::Rgba;

use super::assert_near;
use crate::image_space::ImageSpaceLook;
use crate::image_space::post::ImageSpaceUniform;

#[test]
fn uniform_carries_display_values_and_flags() {
    let look = ImageSpaceLook {
        grade: crate::image_space::ImageSpaceGrade {
            saturation: 1.1,
            contrast_pivot: 0.2,
            contrast: 1.1,
            brightness: 1.3,
        },
        color: crate::image_space::ImageSpaceColor {
            tint: Rgba::new(0.215_686_28, 0.466_666_67, 0.925_490_2, 0.627_451),
            fade: Rgba::transparent_white(),
            ..crate::image_space::ImageSpaceColor::default()
        },
        lighting: crate::image_space::ImageSpaceLighting {
            shader_constants: 0x6,
            ..crate::image_space::ImageSpaceLighting::default()
        },
        ..ImageSpaceLook::default()
    };

    let uniform = ImageSpaceUniform::from_look(look, &openfnv_settings::Graphics::default());

    assert!((uniform.tint.x - 0.215_686_28).abs() < 1e-6);
    assert!((uniform.tint.y - 0.466_666_67).abs() < 1e-6);
    assert!((uniform.tint.z - 0.925_490_2).abs() < 1e-6);
    assert_eq!(uniform.cinematic, Vec4::new(1.1, 0.2, 1.1, 1.3));
    assert_eq!(uniform.enables, Vec4::new(0.0, 1.0, 1.0, 0.0));
    assert_eq!(uniform.bloom, Vec4::new(0.225, 2.25, 7.0, 1.0));
    assert_eq!(uniform.hdr, Vec4::new(1.0, 1.0, 0.5, 0.0));
}

#[test]
fn uniform_switches_follow_graphics_settings() {
    let look = ImageSpaceLook {
        bloom: crate::image_space::ImageSpaceBloom {
            bright_scale: 2.0,
            ..crate::image_space::ImageSpaceBloom::default()
        },
        ..ImageSpaceLook::default()
    };
    let mut graphics = openfnv_settings::Graphics::default();
    let hdr = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(hdr.hdr.y, 1.0);
    assert_near(hdr.bloom.y, 2.0);

    graphics.effects.auto_exposure = false;

    let neither = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(neither.hdr.y, 0.0);
    assert_eq!(neither.bloom.y, 0.0);

    graphics.effects.bloom = true;

    let bloom = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(bloom.hdr.y, 0.0);
    assert_near(bloom.bloom.y, 2.0);
}
