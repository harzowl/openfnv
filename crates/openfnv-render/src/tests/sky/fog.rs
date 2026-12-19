//! Retail distance-fog curve and shader consistency tests.

/// Returns the retail fog fraction for one distance.
fn fog_fraction(distance: f32, near: f32, far: f32, power: f32) -> f32 {
    let span = (far - near).max(1e-4);
    let clarity = ((far - distance) / span)
        .clamp(0.0, 1.0)
        .powf(power.max(0.0));

    1.0 - clarity
}

#[test]
fn fog_power_applies_to_remaining_clarity_not_fog_amount() {
    let near = 2_000.0;
    let far = 200_000.0;
    let power = 0.35;

    assert_eq!(fog_fraction(near, near, far, power), 0.0);
    assert_eq!(fog_fraction(far, near, far, power), 1.0);
    assert!(
        fog_fraction(10_000.0, near, far, power) < 0.02,
        "fog ramps sharply near the near plane"
    );
    assert!(fog_fraction(50_000.0, near, far, power) > 0.08);
    assert!(fog_fraction(100_000.0, near, far, power) > 0.2);
}

#[test]
fn every_world_shader_uses_the_retail_fog_curve() {
    for (name, source) in [
        ("world", include_str!("../../material/world.wesl")),
        ("terrain", include_str!("../../terrain/terrain.wesl")),
        ("terrain lod", include_str!("../../terrain_lod/land.wesl")),
        (
            "precipitation",
            include_str!("../../precipitation/precipitation.wesl"),
        ),
    ] {
        assert!(
            source.contains("clamp((fog.be.y - distance) / span, 0.0, 1.0)"),
            "{name} does not measure remaining clarity from far"
        );
        assert!(
            source.contains("let clarity = pow("),
            "{name} does not raise clarity to the fog power"
        );
        assert!(
            source.contains("1.0 - clarity"),
            "{name} does not blend by the complement of clarity"
        );
        assert!(
            !source.contains("clamp((distance - fog.be.x) / span"),
            "{name} still raises the fog amount instead of clarity"
        );
    }
}
