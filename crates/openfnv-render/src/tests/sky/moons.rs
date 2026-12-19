//! Moon phase, visibility, position and climate flag tests.

use std::f32::consts::PI;

use bevy::math::Quat;
use openfnv_data::{Climate, ClimateTiming};
use openfnv_world::World;

use crate::sky::celestial::moons::{
    FadeAngles, MOON_SHADOW_TEXTURE, MoonKind, MoonsLook, moon_phase, moon_position,
    moon_shadow_visibility, moon_visibility, phase_texture,
};

fn climate(flags: u8) -> Climate {
    Climate {
        timing: Some(ClimateTiming {
            sunrise_begin: 36,
            sunrise_end: 48,
            sunset_begin: 108,
            sunset_end: 120,
            volatility: 0,
            moons_and_phase: flags,
        }),
        ..Climate::default()
    }
}

#[test]
fn moon_phases_divide_days_and_skip_the_new_moon_texture() {
    assert_eq!(moon_phase(0, 3), 0);
    assert_eq!(moon_phase(2, 3), 0);
    assert_eq!(moon_phase(3, 3), 1);
    assert_eq!(moon_phase(12, 3), 4);
    assert_eq!(moon_phase(23, 3), 7);
    assert_eq!(moon_phase(24, 3), 0);
    assert_eq!(
        phase_texture(MoonKind::Masser, 0),
        Some("Textures\\Sky\\Masser_full.dds")
    );
    assert_eq!(phase_texture(MoonKind::Masser, 4), None);
    assert_eq!(
        phase_texture(MoonKind::Secunda, 7),
        Some("Textures\\Sky\\Secunda_three_wax.dds")
    );
}

#[test]
fn moon_visibility_and_shadow_use_fade_and_early_fade_angles() {
    let fade = FadeAngles::new(35.0, 20.0);
    let shadow_fade = FadeAngles::new(20.0, 19.5);

    assert_eq!(moon_visibility(10.0, fade), 0.0);
    assert_eq!(moon_visibility(20.0, fade), 0.0);
    assert!((moon_visibility(27.5, fade) - 0.5).abs() < 1e-6);
    assert_eq!(moon_visibility(60.0, fade), 1.0);
    assert_eq!(moon_visibility(145.0, fade), 1.0);
    assert!((moon_visibility(152.5, fade) - 0.5).abs() < 1e-6);
    assert_eq!(moon_visibility(170.0, fade), 0.0);
    assert!((moon_shadow_visibility(19.75, shadow_fade) - 0.5).abs() < 1e-6);
    assert_eq!(moon_shadow_visibility(60.0, shadow_fade), 1.0);
    assert!((moon_shadow_visibility(160.25, shadow_fade) - 0.5).abs() < 1e-6);
}

#[test]
fn moon_position_advances_with_hour_and_day() {
    assert_eq!(moon_position(0.25, 0.0, 0), 90.0);
    assert_eq!(moon_position(0.25, 6.0, 0), 180.0);
    assert_eq!(moon_position(0.25, 0.0, 1), 90.0);
    assert!((moon_position(0.3, 0.0, 1) - 162.0).abs() < 1e-4);
}

#[test]
fn climate_flags_enable_masser_only_by_default() {
    let world = World::new();
    let look = MoonsLook::resolve(&world, &climate(0x83), 0.0, 0, 1.0);
    let masser = look.masser.expect("Masser");

    assert!(look.secunda.is_none());
    assert_eq!(masser.kind, MoonKind::Masser);
    assert_eq!(masser.phase, 0);
    assert_eq!(masser.size, 94.0);
    assert_eq!(masser.texture, Some("Textures\\Sky\\Masser_full.dds"));
    assert_eq!(masser.shadow_texture, MOON_SHADOW_TEXTURE);

    let expected_rotation =
        Quat::from_rotation_x(PI / 2.0) * Quat::from_rotation_y(-35.0f32.to_radians());

    for (actual, expected) in masser
        .rotation
        .to_array()
        .into_iter()
        .zip(expected_rotation.to_array())
    {
        assert!((actual - expected).abs() < 1e-6, "{actual} vs {expected}");
    }

    assert_eq!(masser.alpha, 1.0);
}

#[test]
fn both_moons_share_phase_and_shadow_alpha_is_capped_by_stars() {
    let world = World::new();
    let look = MoonsLook::resolve(&world, &climate(0xc2), 0.0, 2, 0.25);
    let masser = look.masser.expect("Masser");
    let secunda = look.secunda.expect("Secunda");

    assert_eq!(masser.phase, 1);
    assert_eq!(secunda.phase, 1);
    assert_eq!(
        secunda.texture,
        Some("Textures\\Sky\\Secunda_three_wan.dds")
    );
    assert_eq!(masser.shadow_alpha, 0.25);
    assert_eq!(secunda.size, 40.0);

    let later = MoonsLook::resolve(&world, &climate(0xc2), 12.0, 2, 0.25);
    let secunda = later.secunda.expect("Secunda");
    assert_eq!(secunda.shadow_alpha, 0.25);
}
