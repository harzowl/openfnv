use super::*;

#[test]
fn stars_fade_in_after_sunset_midpoint_and_out_before_sunrise_midpoint() {
    let timing = Timing::from_climate(&Climate::default());

    assert_eq!(fade_alpha(12.0, timing, 0.5), 0.0);
    assert_eq!(fade_alpha(18.0, timing, 0.5), 0.0);
    assert_eq!(fade_alpha(19.25, timing, 0.5), 0.0);
    assert!((fade_alpha(19.875, timing, 0.5) - 0.5).abs() < 1e-6);
    assert_eq!(fade_alpha(21.0, timing, 0.5), 1.0);
    assert_eq!(fade_alpha(3.0, timing, 0.5), 1.0);
    assert!((fade_alpha(6.125, timing, 0.5) - 0.5).abs() < 1e-6);
    assert_eq!(fade_alpha(6.75, timing, 0.5), 0.0);
    assert_eq!(fade_alpha(7.0, timing, 0.5), 0.0);
}

#[test]
fn stars_use_far_plane_additive_billboard_material() {
    use bevy::pbr::Material;

    let material = billboard::SkyBillboardMaterial::new(
        Color::linear_rgba(1.0, 1.0, 1.0, 0.0),
        None,
        billboard::SkyBlendMode::HdrAdditive,
        STAR_DEPTH_BIAS,
    );

    assert_eq!(material.alpha_mode(), AlphaMode::Add);
    assert_eq!(material.depth_bias(), STAR_DEPTH_BIAS);

    let shader = include_str!("../../../dome/billboard.wesl");
    assert!(shader.contains("out.depth = 0.0;"));
}

#[test]
fn stars_rotation_uses_configured_axis_and_period() {
    let world = World::new();
    let initial = rotation(&world, 0.0, 2);

    assert_eq!(initial.axis, openfnv_core::Direction::new(0.0, 0.0, 1.0));
    assert!((initial.angle.value() - std::f32::consts::PI).abs() < 1e-6);

    let later = rotation(&world, 12.0, 2);
    assert!((later.angle.value() - TAU * 2.5 / 4.0).abs() < 1e-6);
}
