//! Debug HDR override and exposure bound tests.

use crate::image_space::ImageSpaceLook;
use crate::image_space::bloom::hdr_exposure;
use crate::image_space::post::ImageSpaceUniform;
use crate::tests::image_space::assert_near;

#[test]
fn debug_hdr_sliders_override_the_final_uniform() {
    let look = ImageSpaceLook::default();
    let graphics = openfnv_settings::Graphics::default();
    let mut debug = openfnv_settings::Debug::default();
    let base = ImageSpaceUniform::from_look_with_debug(look, &graphics, &debug);

    assert_near(base.hdr.x, 1.0);
    assert_near(base.exposure.x, 0.5);
    assert_near(base.exposure.y, 2.0);

    debug.hdr_override = true;
    debug.hdr_target_luminance = 1.8;
    debug.hdr_upper_luminance_clamp = 1.4;
    debug.hdr_eye_adapt_speed = 0.7;
    debug.hdr_bright_clamp = 0.4;
    debug.hdr_bright_scale = 2.5;
    debug.hdr_blur_radius = 5.0;
    debug.hdr_min_exposure = 0.3;
    debug.hdr_max_exposure = 3.0;

    let overridden = ImageSpaceUniform::from_look_with_debug(look, &graphics, &debug);

    assert_near(overridden.hdr.x, 1.8);
    assert_near(overridden.hdr.z, 0.7);
    assert_near(overridden.bloom.x, 0.4);
    assert_near(overridden.bloom.y, 2.5);
    assert_near(overridden.bloom.z, 5.0);
    assert_near(overridden.bloom.w, 1.4);
    assert_near(overridden.exposure.x, 0.3);
    assert_near(overridden.exposure.y, 3.0);
}

#[test]
fn exposure_bounds_clamp_minimum_and_order_maximum() {
    let look = ImageSpaceLook::default();
    let graphics = openfnv_settings::Graphics::default();
    let mut debug = openfnv_settings::Debug {
        hdr_override: true,
        hdr_min_exposure: -1.0,
        hdr_max_exposure: 0.2,
        ..openfnv_settings::Debug::default()
    };

    let uniform = ImageSpaceUniform::from_look_with_debug(look, &graphics, &debug);

    assert_near(uniform.exposure.x, 0.01);
    assert_near(uniform.exposure.y, 0.2);

    debug.hdr_min_exposure = 3.0;
    debug.hdr_max_exposure = 0.3;

    let ordered = ImageSpaceUniform::from_look_with_debug(look, &graphics, &debug);

    assert_near(ordered.exposure.x, 3.0);
    assert_near(ordered.exposure.y, 3.0);
}

#[test]
fn hdr_exposure_brightens_dark_views_and_darkens_bright_views() {
    assert!((hdr_exposure(0.35, 1.4) - 2.0).abs() < 1e-6);
    assert!((hdr_exposure(0.7, 1.4) - 2.0).abs() < 1e-6);
    assert!((hdr_exposure(1.0, 1.4) - 1.4).abs() < 1e-6);
    assert!((hdr_exposure(1.4, 1.4) - 1.0).abs() < 1e-6);
    assert!((hdr_exposure(1.75, 1.4) - 0.8).abs() < 1e-6);
    assert!((hdr_exposure(100.0, 1.4) - 0.5).abs() < 1e-6);
}
