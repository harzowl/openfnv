use super::*;

#[test]
fn keeps_sort_bias_and_selects_the_blend_mode() {
    let base = SkyBillboardMaterial::new(
        Color::srgb(0.5, 0.5, 0.5),
        None,
        SkyBlendMode::Alpha,
        -1_500_000.0,
    );
    let glare = SkyBillboardMaterial::new(
        Color::srgb(0.5, 0.5, 0.5),
        None,
        SkyBlendMode::DisplayAdditive,
        -500_000.0,
    );
    let moon = SkyBillboardMaterial::new(
        Color::srgb(0.5, 0.5, 0.5),
        None,
        SkyBlendMode::HdrAdditive,
        -1_300_000.0,
    );
    let hdr = SkyBillboardMaterial::new(
        Color::srgb(0.5, 0.5, 0.5),
        None,
        SkyBlendMode::HdrAdditive,
        -1_200_000.0,
    );

    assert_eq!(base.alpha_mode(), AlphaMode::Blend);
    assert_eq!(base.depth_bias(), -1_500_000.0);
    assert_eq!(base.uniform.mode.x, 0.0);
    assert_eq!(base.uniform.mode.y, 0.0);
    assert!((base.uniform.base_color.x - 0.214_041_14).abs() < 1e-6);
    assert_eq!(glare.alpha_mode(), AlphaMode::Add);
    assert_eq!(glare.depth_bias(), -500_000.0);
    assert_eq!(glare.uniform.mode.x, 1.0);
    assert_eq!(glare.uniform.mode.y, 1.0);
    assert_eq!(glare.uniform.mode.z, 0.0);
    assert_eq!(moon.alpha_mode(), AlphaMode::Add);
    assert_eq!(moon.uniform.mode.x, 1.0);
    assert_eq!(moon.uniform.mode.y, 0.0);
    assert_eq!(moon.uniform.mode.z, 1.0);
    assert_eq!(hdr.alpha_mode(), AlphaMode::Add);
    assert_eq!(hdr.uniform.mode.x, 1.0);
    assert_eq!(hdr.uniform.mode.z, 1.0);
    assert!((hdr.uniform.mode.w - 1.0).abs() < 1e-6);
    assert!((moon.uniform.mode.w - 1.0).abs() < 1e-6);
    assert!((base.uniform.mode.w - 1.0).abs() < 1e-6);
}

#[test]
fn applies_the_resolved_sky_brightness() {
    let mut material = SkyBillboardMaterial::new(
        Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
        None,
        SkyBlendMode::HdrAdditive,
        -1_200_000.0,
    );

    material.set_sky_brightness(0.88);

    assert!((material.uniform.mode.w - 0.88).abs() < 1e-6);
}

#[test]
fn updates_the_linear_tint() {
    let mut material = SkyBillboardMaterial::new(
        Color::linear_rgba(0.0, 0.0, 0.0, 0.0),
        None,
        SkyBlendMode::Alpha,
        0.0,
    );

    material.set_base_color(Color::srgba(1.0, 0.5, 0.0, 0.25));

    assert!((material.uniform.base_color.x - 1.0).abs() < 1e-6);
    assert!((material.uniform.base_color.y - 0.214_041_14).abs() < 1e-6);
    assert!(material.uniform.base_color.z.abs() < 1e-6);
    assert!((material.uniform.base_color.w - 0.25).abs() < 1e-6);
}
