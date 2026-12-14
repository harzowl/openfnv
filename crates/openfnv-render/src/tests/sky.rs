//! Exterior sky colour, fog and image-space tests against retail data.

use super::retail::goodsprings_world;

#[test]
fn resolves_goodsprings_weather_fog_and_tint() {
    let Some((world, _assets, cell)) = goodsprings_world() else {
        return;
    };
    let look = crate::sky::SkyLook::for_cell(&world, cell, 11.0).expect("exterior look");
    let fog = look.fog.expect("weather fog");
    let cell_data = world.cell(cell).expect("cell");
    let space = cell_data.worldspace().expect("worldspace");
    let climate_id = world
        .worldspace_data(space)
        .and_then(|space| space.climate)
        .expect("climate");
    let climate = world.form(climate_id).expect("climate form");
    let spawn = world.entry_spawn(cell).expect("spawn");
    let weather = world
        .weather_at(
            climate,
            space,
            spawn.transform.position.x,
            spawn.transform.position.y,
        )
        .expect("weather");

    assert!((fog.near - weather.fog_data.day_near).abs() < 1e-4);
    assert!((fog.far - weather.fog_data.day_far).abs() < 1e-4);
    assert!(fog.far > fog.near && fog.near > 0.0);
    assert!((look.image_space.tint[3] - 0.392).abs() < 0.01);
}
