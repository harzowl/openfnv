//! Base and weather image-space resolution and uniform packing.

use bevy::prelude::Vec4;
use openfnv_core::FormId;
use openfnv_data::{
    Cell, ImageSpace, ImageSpaceColorKey, ImageSpaceFloatKey, ImageSpaceModifier, RecordKind,
    Weather,
};
use openfnv_world::{CellHandle, World};

use crate::image_space::bloom::{
    AdaptationState, adaptation_step, adaptation_time, adapted_average, bloom_level_sizes,
    blur_weight, downsample_size,
};
use crate::image_space::post::ImageSpaceUniform;
use crate::image_space::{ImageSpaceLook, ImageSpaceTime};
use crate::sky::sun::Timing;

fn timing() -> Timing {
    Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    }
}

fn base_parameters() -> openfnv_data::ImageSpaceParameterData {
    openfnv_data::ImageSpaceParameterData {
        first: [
            0.9, 7.0, 3.0, 1.5, 1.4, 1.0, 2.0, 0.6, 1.1, 1.0, 1.0, 1.1, 1.5, 1.0, 0.55,
        ],
        second: [0.03, 0.8, 0.2],
        color_and_alpha: [
            1.1,
            0.2,
            1.1,
            1.0,
            0.984_313_7,
            0.568_627_5,
            0.0,
            0.33,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        shader_constants: 15,
        ..openfnv_data::ImageSpaceParameterData::default()
    }
}

fn world_with_base() -> (World, CellHandle) {
    let mut world = World::new();
    let base_form = FormId::from_raw(0x8809d);
    let worldspace = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("worldspace");
    world
        .set_worldspace(
            worldspace,
            openfnv_data::Worldspace {
                image_space: Some(base_form),
                ..openfnv_data::Worldspace::default()
            },
        )
        .expect("worldspace data");

    let base = world
        .add_form(base_form, RecordKind::ImageSpace, 0)
        .expect("base form");
    world
        .set_image_space(
            base,
            ImageSpace {
                editor_id: Some("NVDefaultExterior".to_string()),
                parameters: base_parameters(),
            },
        )
        .expect("base image space");

    let cell_form = world
        .add_form(FormId::from_raw(0x900), RecordKind::Cell, 0)
        .expect("cell form");
    let cell = world
        .add_cell(
            cell_form,
            Cell {
                grid: Some(openfnv_data::CellGrid { x: 0, y: 0 }),
                ..Cell::default()
            },
            Some(worldspace),
        )
        .expect("cell");

    (world, cell)
}

fn generic_modifier(brightness: f32, tint: [f32; 4]) -> ImageSpaceModifier {
    let mut modifier = ImageSpaceModifier {
        tint_keys: vec![ImageSpaceColorKey {
            time: 0.0,
            color: tint,
        }],
        ..ImageSpaceModifier::default()
    };
    modifier.rows[20][0] = vec![
        ImageSpaceFloatKey {
            time: 0.0,
            value: brightness,
        },
        ImageSpaceFloatKey {
            time: 1.0,
            value: 1.1,
        },
    ];
    modifier
}

fn modifier_form(world: &mut World, raw: u32, modifier: ImageSpaceModifier) -> FormId {
    let form = world
        .add_form(FormId::from_raw(raw), RecordKind::ImageSpaceModifier, 0)
        .expect("modifier form");
    world
        .set_image_space_modifier(form, modifier)
        .expect("modifier data");
    FormId::from_raw(raw)
}

fn add_day_modifier(world: &mut World) -> FormId {
    modifier_form(
        world,
        0x810,
        generic_modifier(1.3, [1.0, 0.737_25, 0.050_98, 0.392_16]),
    )
}

fn time_at(hour: f32) -> ImageSpaceTime {
    ImageSpaceTime {
        hour,
        timing: timing(),
        extension: 0.5,
    }
}

fn resolve(world: &World, cell: CellHandle, weather: &Weather, hour: f32) -> ImageSpaceLook {
    ImageSpaceLook::resolve(world, cell, weather, None, 1.0, time_at(hour))
}

pub(super) fn assert_near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-4, "{actual} != {expected}");
}

fn assert_tint(actual: [f32; 4], expected: [f32; 4]) {
    for (index, (left, right)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (left - right).abs() < 2e-3,
            "channel {index}: {left} != {right}"
        );
    }
}

#[test]
fn daytime_combines_base_and_weather_grade() {
    let (mut world, cell) = world_with_base();
    let day = add_day_modifier(&mut world);
    let weather = Weather {
        image_space_modifiers: [None, Some(day), None, None, Some(day), None],
        ..Weather::default()
    };
    let look = resolve(&world, cell, &weather, 10.0);

    assert_near(look.saturation, 1.1);
    assert_near(look.contrast_pivot, 0.2);
    assert_near(look.contrast, 1.1);
    assert_near(look.brightness, 1.3);
    assert_eq!(look.shader_constants, 15);
    assert_tint(look.tint, [0.992_83, 0.660_2, 0.027_68, 0.392_16]);
}

#[test]
fn night_preserves_weather_contrast_and_tint() {
    let (mut world, cell) = world_with_base();
    let mut modifier = generic_modifier(1.0, [0.215_69, 0.466_67, 0.925_49, 0.627_45]);
    modifier.rows[18][0] = vec![
        ImageSpaceFloatKey {
            time: 0.0,
            value: 1.2,
        },
        ImageSpaceFloatKey {
            time: 1.0,
            value: 1.0,
        },
    ];

    let night = modifier_form(&mut world, 0x811, modifier);
    let weather = Weather {
        image_space_modifiers: [None, None, None, Some(night), None, None],
        ..Weather::default()
    };
    let look = resolve(&world, cell, &weather, 22.0);

    assert_near(look.brightness, 1.0);
    assert_near(look.contrast_pivot, 0.24);
    assert_tint(look.tint, [0.480_6, 0.501_7, 0.606_6, 0.627_45]);
}

#[test]
fn base_lookup_and_missing_slots_keep_the_base_tint() {
    let (world, cell) = world_with_base();
    let base = ImageSpaceLook::for_cell_base(&world, cell);
    let weather = Weather::default();
    let resolved = resolve(&world, cell, &weather, 10.0);

    for look in [base, resolved] {
        assert_near(look.saturation, 1.1);
        assert_near(look.brightness, 1.0);
        assert_tint(look.tint, [0.984_313_7, 0.568_627_5, 0.0, 0.33]);
    }
}

#[test]
fn weather_transition_blends_current_and_previous_slots() {
    let (mut world, cell) = world_with_base();
    let day = add_day_modifier(&mut world);
    let night = modifier_form(
        &mut world,
        0x811,
        generic_modifier(1.0, [0.215_69, 0.466_67, 0.925_49, 0.627_45]),
    );
    let current = Weather {
        image_space_modifiers: [None, Some(day), None, None, Some(day), None],
        ..Weather::default()
    };
    let previous = Weather {
        image_space_modifiers: [None, Some(night), None, None, Some(night), None],
        ..Weather::default()
    };
    let look = ImageSpaceLook::resolve(&world, cell, &current, Some(&previous), 0.5, time_at(10.0));

    assert_near(look.brightness, 1.15);
    assert_near(look.tint[3], 0.509_8);
}

#[test]
fn uniform_carries_display_values_and_flags() {
    let look = ImageSpaceLook {
        saturation: 1.1,
        contrast_pivot: 0.2,
        contrast: 1.1,
        brightness: 1.3,
        tint: [0.215_686_28, 0.466_666_67, 0.925_490_2, 0.627_451],
        fade: [1.0, 1.0, 1.0, 0.0],
        shader_constants: 0x6,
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
        bright_scale: 2.0,
        ..ImageSpaceLook::default()
    };
    let mut graphics = openfnv_settings::Graphics::default();
    let hdr = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(hdr.hdr.y, 1.0);
    assert_near(hdr.bloom.y, 2.0);

    graphics.auto_exposure = false;

    let neither = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(neither.hdr.y, 0.0);
    assert_eq!(neither.bloom.y, 0.0);

    graphics.bloom = true;

    let bloom = ImageSpaceUniform::from_look(look, &graphics);

    assert_eq!(bloom.hdr.y, 0.0);
    assert_near(bloom.bloom.y, 2.0);
}

#[test]
fn resolves_hdr_dimmer_and_ramp_parameters_with_modifiers() {
    let (mut world, cell) = world_with_base();
    let mut modifier = generic_modifier(1.3, [1.0, 0.737_25, 0.050_98, 0.392_16]);
    modifier.rows[8][0] = vec![ImageSpaceFloatKey {
        time: 0.0,
        value: 0.8,
    }];
    modifier.rows[11][0] = vec![ImageSpaceFloatKey {
        time: 0.0,
        value: 1.1,
    }];

    let combined = modifier_form(&mut world, 0x812, modifier);
    let weather = Weather {
        image_space_modifiers: [None, Some(combined), None, None, Some(combined), None],
        ..Weather::default()
    };
    let look = resolve(&world, cell, &weather, 11.0);

    assert_near(look.eye_adapt_speed, 0.9);
    assert_near(look.blur_radius, 7.0);
    assert_near(look.emissive_multiplier, 1.5);
    assert_near(look.target_luminance, 1.4);
    assert_near(look.upper_luminance_clamp, 1.0);
    assert_near(look.bright_scale, 2.0);
    assert_near(look.bright_clamp, 0.6);
    assert_near(look.sky_brightness, 0.88);
    assert_near(look.sunlight_dimmer, 1.21);
    assert_near(look.grass_dimmer, 1.5);
    assert_near(look.tree_dimmer, 1.0);
}

#[test]
fn goodsprings_day_image_space_has_hdr_and_dimmer_values() {
    let Some((world, _assets, cell)) = super::retail::goodsprings_world() else {
        return;
    };
    let look = crate::sky::SkyLook::for_cell(&world, cell, 11.0).expect("exterior look");
    let is = look.image_space;

    assert_near(is.target_luminance, 1.4);
    assert_near(is.upper_luminance_clamp, 1.0);
    assert_near(is.bright_scale, 2.0);
    assert_near(is.bright_clamp, 0.6);
    assert_near(is.blur_radius, 7.0);
    assert_near(is.sky_brightness, 0.88);
    assert_near(is.sunlight_dimmer, 1.21);
    assert_near(is.emissive_multiplier, 1.5);

    let uniform = ImageSpaceUniform::from_look(is, &openfnv_settings::Graphics::default());

    assert_near(uniform.bloom.x, 0.6);
    assert_near(uniform.bloom.y, 2.0);
    assert_near(uniform.bloom.z, 7.0);
    assert_near(uniform.bloom.w, 1.0);
    assert_near(uniform.hdr.x, 1.4);
    assert_eq!(uniform.hdr.y, 1.0);
    assert_near(uniform.hdr.z, 0.9);
    assert_eq!(uniform.hdr.w, 0.0);
}

#[test]
fn bloom_chain_sizes_match_the_retail_downsample_chain() {
    assert_eq!(
        bloom_level_sizes(1920, 1080),
        [(480, 270), (120, 67), (30, 16), (7, 4)]
    );
    assert_eq!(downsample_size(3, 2), (1, 1));
    assert_eq!(downsample_size(1, 1080), (1, 270));
}

#[test]
fn bloom_blur_weights_are_normalized_and_symmetric() {
    let radius = 6.0;
    let center = blur_weight(0.0, radius);
    let outer = blur_weight(radius, radius);

    assert!((center - 0.137_022_8).abs() < 1e-6, "{center}");
    assert!((outer - 0.018_544_0).abs() < 1e-6, "{outer}");
    assert!((blur_weight(-3.0, radius) - blur_weight(3.0, radius)).abs() < 1e-6);

    let total: f32 = (-6..=6).map(|tap| blur_weight(tap as f32, radius)).sum();

    assert!((total - 1.0).abs() < 1e-5, "{total}");
}

#[test]
fn eye_adaptation_and_average_clamp_follow_the_recorded_values() {
    assert!((adaptation_time(0.016) - 0.24).abs() < 1e-6);
    assert_eq!(adaptation_time(0.25), 1.0);
    assert_eq!(adaptation_time(0.0), 0.0);
    assert_eq!(adaptation_time(-1.0), -1.0);

    let step = adaptation_step(0.9, adaptation_time(0.016));

    assert!((step - 0.024_969_5).abs() < 1e-5, "{step}");
    assert_eq!(adaptation_step(0.9, 0.0), 0.0);
    assert_eq!(adaptation_step(0.9, -1.0), 1.0);

    let corners = [[0.612, 0.624, 0.639]; 4];
    let average = adapted_average(corners, [9.0; 3], 0.9, -1.0, 1.0);

    assert!((average[0] - 0.565_253).abs() < 1e-5, "{average:?}");
    assert!((average[1] - 0.576_337).abs() < 1e-5, "{average:?}");
    assert!((average[2] - 0.590_191).abs() < 1e-5, "{average:?}");

    let mut adapted = [0.0; 3];
    let step = adaptation_time(1.0 / 60.0);
    let target = [[0.4; 3]; 4];

    for _ in 0..60 {
        adapted = adapted_average(target, adapted, 0.9, step, 1.0);
    }

    assert!(adapted[0] > 0.3, "{adapted:?}");
    assert!(adapted[0] < 0.4, "{adapted:?}");
}

#[test]
fn eye_adaptation_persists_until_the_session_ends() {
    let mut state = AdaptationState::default();

    assert_eq!(state.frame_seconds(false, 1.0 / 60.0), -1.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), -1.0);

    let eased = adaptation_time(1.0 / 60.0);

    assert!(eased > 0.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), eased);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), eased);

    assert_eq!(state.frame_seconds(false, 1.0 / 60.0), -1.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), -1.0);
}
