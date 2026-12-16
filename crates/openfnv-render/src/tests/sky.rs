//! Exterior sky colour, fog, image-space and star tests against retail data.

use openfnv_data::Weather;
use openfnv_world::{CellHandle, World};

use super::retail::goodsprings_world;

fn goodsprings_weather(world: &World, cell: CellHandle) -> &Weather {
    let cell_data = world.cell(cell).expect("cell");
    let space = cell_data.worldspace().expect("worldspace");
    let climate_id = world
        .worldspace_data(space)
        .and_then(|space| space.climate)
        .expect("climate");
    let climate = world.form(climate_id).expect("climate form");
    let spawn = world.entry_spawn(cell).expect("spawn");

    world
        .weather_at_cell(
            cell,
            climate,
            space,
            spawn.transform.position.x,
            spawn.transform.position.y,
        )
        .expect("weather")
}

fn goodsprings_case(hour: f32) -> Option<(crate::sky::SkyLook, Weather)> {
    let (world, _assets, cell) = goodsprings_world()?;
    let look = crate::sky::SkyLook::for_cell(&world, cell, hour)?;
    let weather = goodsprings_weather(&world, cell).clone();

    Some((look, weather))
}

#[test]
fn resolves_goodsprings_weather_fog_and_tint() {
    let Some((look, weather)) = goodsprings_case(11.0) else {
        return;
    };
    let fog = look.fog.expect("weather fog");

    assert!((fog.near - weather.fog_data.day_near).abs() < 1e-4);
    assert!((fog.far - weather.fog_data.day_far).abs() < 1e-4);
    assert!(fog.far > fog.near && fog.near > 0.0);

    let is = look.image_space;
    assert!((is.tint[3] - 0.392).abs() < 0.01);
    assert!((is.saturation - 1.1).abs() < 1e-4, "{is:?}");
    assert!((is.contrast_pivot - 0.2).abs() < 1e-4, "{is:?}");
    assert!((is.contrast - 1.1).abs() < 1e-4, "{is:?}");
    assert!((is.brightness - 1.3).abs() < 1e-4, "{is:?}");
    assert_eq!(is.shader_constants, 15, "{is:?}");
    assert!((is.tint[0] - 0.992_83).abs() < 1e-3, "{is:?}");
    assert!((is.tint[1] - 0.660_2).abs() < 1e-3, "{is:?}");
    assert!((is.tint[2] - 0.027_68).abs() < 1e-3, "{is:?}");
}

#[test]
fn resolves_goodsprings_night_image_space() {
    let Some((look, _)) = goodsprings_case(22.0) else {
        return;
    };
    let is = look.image_space;

    assert!((is.brightness - 1.0).abs() < 1e-4, "{is:?}");
    assert!((is.contrast_pivot - 0.24).abs() < 1e-4, "{is:?}");
    assert!((is.tint[3] - 0.62745).abs() < 1e-4, "{is:?}");
    assert!((is.tint[0] - 0.4806).abs() < 2e-3, "{is:?}");
    assert!((is.tint[1] - 0.5017).abs() < 2e-3, "{is:?}");
    assert!((is.tint[2] - 0.6066).abs() < 2e-3, "{is:?}");
}

#[test]
fn resolves_goodsprings_night_stars() {
    let Some((look, weather)) = goodsprings_case(22.0) else {
        return;
    };
    let stars = &look.stars_look;
    let night = weather.stars.values[3].to_array();

    assert_eq!(stars.model.as_deref(), Some("Sky\\Stars.nif"));
    assert_eq!(stars.alpha, 1.0);

    for (value, byte) in stars.tint.iter().zip(night) {
        assert!((value - f32::from(byte) / 255.0).abs() < 1e-6);
    }
}

#[test]
fn resolves_goodsprings_default_masser_and_moon_textures() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let look = crate::sky::SkyLook::for_cell(&world, cell, 22.0).expect("exterior look");
    let masser = look.moons_look.masser.as_ref().expect("Masser");

    assert!(look.moons_look.secunda.is_none());
    assert_eq!(masser.size, 85.0);
    assert_eq!(masser.phase, 0);
    assert_eq!(
        masser.texture.as_deref(),
        Some("Textures\\Sky\\Masser_full.dds")
    );
    assert_eq!(masser.alpha, 1.0);
    assert_eq!(masser.shadow_alpha, 1.0);
    assert!(
        assets
            .read_archive_path(masser.shadow_texture.as_str())
            .is_some()
    );

    for phase in [0, 1, 2, 3, 5, 6, 7] {
        let path = crate::sky::moons::phase_texture(crate::sky::moons::MoonKind::Masser, phase)
            .expect("phase texture");
        assert!(assets.read_archive_path(&path).is_some(), "missing {path}");
    }
}

#[test]
fn goodsprings_day_scales_sky_and_sunlight_by_image_space() {
    let Some((look, _)) = goodsprings_case(11.0) else {
        return;
    };
    let brightness = look.image_space.sky_brightness;
    let dimmer = look.image_space.sunlight_dimmer;

    assert!((brightness - 0.88).abs() < 1e-4, "{brightness}");
    assert!((dimmer - 1.21).abs() < 1e-4, "{dimmer}");

    for (scaled, raw) in look.sunlight().iter().zip(look.sky.sunlight) {
        assert!(
            (scaled - raw * dimmer).abs() < 1e-5,
            "{scaled} != {raw} * {dimmer}"
        );
    }

    let dome = look.sky.dome_color([0.0, 0.0, 1.0, 1.0]);
    let scaled = crate::color::scale_color(dome, brightness);

    for channel in 0..3 {
        assert!((scaled[channel] - dome[channel] * brightness).abs() < 1e-6);
    }

    assert!((scaled[3] - 1.0).abs() < 1e-6);
}
