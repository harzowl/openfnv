//! Retail model fade-distance tests.

use openfnv_core::Position;
use openfnv_settings::{Lod, LodFades};

use crate::scene::fade::{
    AlphaFade, FadeRange, HANDOVER_FADE_IN_SECONDS, HANDOVER_FADE_OUT_SECONDS, ModelFade,
    ModelRadius, SceneFade, fade_visibility, target_fade,
};

/// Returns settings with simple unit multipliers for distance tests.
fn unit_lod() -> Lod {
    Lod {
        fades: LodFades {
            bound_radius_multiplier: 1.0,
            fade_out_percent: 0.5,
            minimum_near_distance: 0.0,
            object_fade_multiplier: 1.0,
            fade_in_seconds: 1.0,
            fade_out_seconds: 1.0,
            ..LodFades::default()
        },
        ..Lod::default()
    }
}

#[test]
fn fade_range_uses_model_radius_loaded_window_cap_and_minimum_near() {
    let lod = Lod::default();

    assert_eq!(
        FadeRange::from_radius(100.0, 5, &lod),
        FadeRange::new(600.0, 1000.0)
    );
    assert_eq!(
        FadeRange::from_radius(40.0, 5, &lod),
        FadeRange::new(500.0, 1000.0)
    );

    let range = FadeRange::from_radius(1000.0, 5, &lod);

    assert!((range.near - 4315.2).abs() < 0.01);
    assert!((range.far - 7192.0).abs() < 0.01);
}

#[test]
fn fade_distance_depends_on_the_category_multiplier() {
    let lod = Lod {
        fades: LodFades {
            object_fade_multiplier: 5.0,
            item_fade_multiplier: 3.0,
            actor_fade_multiplier: 6.0,
            ..LodFades::default()
        },
        ..Lod::default()
    };
    let camera = Position::from_xz(0.0, 0.0);
    let model = Position::from_xz(4800.0, 0.0);

    let object = target_fade(
        model,
        100.0,
        lod.fades.object_fade_multiplier,
        camera,
        5,
        &lod,
    );
    let item = target_fade(
        model,
        100.0,
        lod.fades.item_fade_multiplier,
        camera,
        5,
        &lod,
    );
    let actor = target_fade(
        model,
        100.0,
        lod.fades.actor_fade_multiplier,
        camera,
        5,
        &lod,
    );

    assert!((object - 0.1).abs() < 1e-5);
    assert_eq!(item, 0.0);
    assert!((actor - 0.5).abs() < 1e-5);
}

#[test]
fn small_models_snap_with_retail_hysteresis() {
    let lod = Lod::default();
    let mut fade = SceneFade::new(
        ModelFade {
            center: Position::ZERO,
            radius: ModelRadius::new(100.0),
        },
        lod.fades.object_fade_multiplier,
    );

    for (x, current, faded_in) in [
        (10_000.0, 1.0, true),
        (12_000.0, 1.0, true),
        (13_500.0, 0.0, false),
        (12_000.0, 0.0, false),
        (10_000.0, 1.0, true),
    ] {
        fade.advance(Position::from_xz(x, 0.0), 5, &lod, 0.016);
        assert_eq!(
            (fade.state.current, fade.state.faded_in),
            (current, faded_in),
            "x={x}"
        );
    }
}

/// Builds one large model fade tracker for the supplied LOD thresholds.
fn large_model_fade(lod: &Lod) -> SceneFade {
    SceneFade::new(
        ModelFade {
            center: Position::ZERO,
            radius: ModelRadius::new(1000.0),
        },
        lod.fades.object_fade_multiplier,
    )
}

#[test]
fn large_models_snap_on_first_sight_and_fade_on_later_changes() {
    let lod = Lod {
        fades: LodFades {
            object_fade_multiplier: 15.0,
            ..unit_lod().fades
        },
        ..unit_lod()
    };
    let mut fade = large_model_fade(&lod);

    let near = Position::from_xz(0.0, 0.0);
    let far = Position::from_xz(16_000.0, 0.0);

    fade.advance(near, 5, &lod, 0.25);
    assert_eq!((fade.state.current, fade.state.faded_in), (1.0, true));

    fade.advance(far, 5, &lod, 0.25);
    assert!((fade.state.current - 0.9).abs() < 1e-6);
    assert!(fade.state.faded_in);

    for _ in 0..9 {
        fade.advance(far, 5, &lod, 0.25);
    }

    assert_eq!((fade.state.current, fade.state.faded_in), (0.0, false));

    fade.advance(near, 5, &lod, 0.25);
    assert!((fade.state.current - 0.1).abs() < 1e-6);
    assert!(!fade.state.faded_in);

    for _ in 0..9 {
        fade.advance(near, 5, &lod, 0.25);
    }

    assert_eq!((fade.state.current, fade.state.faded_in), (1.0, true));
}

#[test]
fn newly_spawned_large_model_is_fully_visible_on_first_frame() {
    let lod = Lod::default();
    let mut fade = large_model_fade(&lod);

    fade.advance(Position::ZERO, 5, &lod, 1.0 / 60.0);

    assert_eq!((fade.state.current, fade.state.faded_in), (1.0, true));
}

#[test]
fn world_material_fade_scales_alpha_and_switches_to_blend() {
    use bevy::color::Alpha;
    use bevy::pbr::Material as _;
    use bevy::prelude::{AlphaMode, StandardMaterial};

    use crate::material::world::{CoverageMode, WorldAlphaPolicy, WorldMaterial};

    let policy = WorldAlphaPolicy {
        behavior: crate::material::world::WorldAlphaBehavior {
            blend: false,
            alpha_test: None,
        },
        coverage: CoverageMode::Off,
    };
    let mut material = WorldMaterial::new(StandardMaterial::default(), policy);

    assert_eq!(material.alpha_mode(), AlphaMode::Opaque);

    material.set_fade_alpha(0.5);

    assert_eq!(material.alpha_mode(), AlphaMode::Blend);
    assert_eq!(material.fade_alpha(), 0.5);
    assert_eq!(material.base().base_color.alpha(), 0.5);

    material.set_chunk_fade_alpha(0.5);

    assert_eq!(material.chunk_fade_alpha(), 0.5);
    assert_eq!(material.base().base_color.alpha(), 0.25);

    material.set_chunk_fade_alpha(1.0);
    assert_eq!(material.base().base_color.alpha(), 0.5);

    material.set_fade_alpha(1.0);

    assert_eq!(material.alpha_mode(), AlphaMode::Opaque);
    assert_eq!(material.base().base_color.alpha(), 1.0);
}

#[test]
fn fade_visibility_inherits_the_chunk_root() {
    use bevy::prelude::Visibility;

    assert_eq!(fade_visibility(true), Visibility::Inherited);
    assert_eq!(fade_visibility(false), Visibility::Hidden);
}

#[test]
fn handover_alpha_fades_in_and_out_over_short_durations() {
    let mut fade = AlphaFade::hidden();

    fade.set_target(1.0);
    assert!(fade.advance(0.1));
    assert!((fade.alpha() - 0.1 / HANDOVER_FADE_IN_SECONDS).abs() < 1e-5);
    assert!(fade.advance(10.0));
    assert_eq!(fade.alpha(), 1.0);
    assert!(!fade.is_active());
    assert!(!fade.advance(10.0));

    fade.set_target(0.0);
    assert!(fade.advance(0.1));
    assert!((fade.alpha() - (1.0 - 0.1 / HANDOVER_FADE_OUT_SECONDS)).abs() < 1e-5);
    assert!(fade.advance(10.0));
    assert_eq!(fade.alpha(), 0.0);
    assert!(fade.is_hidden());
}
