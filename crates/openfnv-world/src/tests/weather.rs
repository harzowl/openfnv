//! Climate weather selection.

use openfnv_data::{Climate, ClimateWeather, GameSetting, Global, RecordKind, Weather};

use crate::{FormHandle, WeatherState, World};

use super::{add, cell_value, id};

#[test]
fn selects_the_first_weather_with_positive_weight() {
    let mut world = World::new();
    let climate = add(&mut world, 0x800, RecordKind::Climate);
    let night = add(&mut world, 0x801, RecordKind::Weather);
    let clear = add(&mut world, 0x802, RecordKind::Weather);
    let zero = add(&mut world, 0x803, RecordKind::Global);
    world
        .set_weather(
            night,
            Weather {
                editor_id: Some("Night".to_string()),
                ..Weather::default()
            },
        )
        .expect("night");
    world
        .set_weather(
            clear,
            Weather {
                editor_id: Some("Clear".to_string()),
                ..Weather::default()
            },
        )
        .expect("clear");
    world
        .set_global(
            zero,
            Global {
                editor_id: Some("VNight".to_string()),
                value: 0.0,
            },
        )
        .expect("global");
    world
        .set_climate(
            climate,
            Climate {
                editor_id: Some("Default".to_string()),
                weathers: vec![
                    ClimateWeather {
                        weather: id(0x801),
                        chance: 100,
                        global: Some(id(0x803)),
                    },
                    ClimateWeather {
                        weather: id(0x802),
                        chance: 100,
                        global: None,
                    },
                ],
                ..Climate::default()
            },
        )
        .expect("climate");

    let selected = world.active_weather(climate).expect("weather");

    assert_eq!(selected.editor_id.as_deref(), Some("Clear"));
}

fn region_weather_world() -> (World, FormHandle, FormHandle) {
    let mut world = World::new();
    let space = add(&mut world, 0x7ff, RecordKind::Worldspace);
    let climate = add(&mut world, 0x800, RecordKind::Climate);
    let region = add(&mut world, 0x803, RecordKind::Region);
    let entry = |weather| openfnv_data::ClimateWeather {
        weather,
        chance: 100,
        global: None,
    };

    for (raw, name) in [(0x801, "Climate"), (0x802, "Region")] {
        let form = add(&mut world, raw, RecordKind::Weather);
        world
            .set_weather(
                form,
                Weather {
                    editor_id: Some(name.to_string()),
                    ..Weather::default()
                },
            )
            .expect("weather");
    }

    world
        .set_climate(
            climate,
            Climate {
                weathers: vec![entry(id(0x801))],
                ..Climate::default()
            },
        )
        .expect("climate");
    world
        .set_region(
            region,
            openfnv_data::Region {
                worldspace: Some(id(0x7ff)),
                shapes: vec![openfnv_data::RegionShape {
                    edge_falloff: 0,
                    points: vec![
                        openfnv_data::RegionPoint { x: 0.0, y: 0.0 },
                        openfnv_data::RegionPoint { x: 10.0, y: 0.0 },
                        openfnv_data::RegionPoint { x: 10.0, y: 10.0 },
                        openfnv_data::RegionPoint { x: 0.0, y: 10.0 },
                    ],
                }],
                weathers: vec![entry(id(0x802))],
                ..openfnv_data::Region::default()
            },
        )
        .expect("region");

    (world, space, climate)
}

#[test]
fn region_weather_overrides_the_climate() {
    let (world, space, climate) = region_weather_world();
    let inside = world.weather_at(climate, space, 5.0, 5.0).expect("inside");
    assert_eq!(inside.editor_id.as_deref(), Some("Region"));

    let outside = world
        .weather_at(climate, space, 20.0, 5.0)
        .expect("outside");
    assert_eq!(outside.editor_id.as_deref(), Some("Climate"));
}

#[test]
fn finds_a_float_game_setting_by_editor_id() {
    let mut world = World::new();
    let setting = add(&mut world, 0x804, RecordKind::GameSetting);
    world
        .set_game_setting(
            setting,
            GameSetting {
                editor_id: Some("fSunXExtreme".to_string()),
                data: 800.0f32.to_le_bytes().to_vec(),
            },
        )
        .expect("setting");

    assert_eq!(world.game_setting_float("fSunXExtreme"), Some(800.0));
    assert_eq!(world.game_setting_float("fMissing"), None);
}

#[test]
fn finds_an_integer_game_setting_by_editor_id() {
    let mut world = World::new();
    let setting = add(&mut world, 0x805, RecordKind::GameSetting);
    world
        .set_game_setting(
            setting,
            GameSetting {
                editor_id: Some("iActivatePickLength".to_string()),
                data: 150i32.to_le_bytes().to_vec(),
            },
        )
        .expect("setting");

    assert_eq!(world.game_setting_int("iActivatePickLength"), Some(150));
    assert_eq!(world.game_setting_int("iMissing"), None);
}

#[test]
fn weighted_selection_follows_chance_and_global_weights() {
    let mut world = World::new();
    let first = add(&mut world, 0x810, RecordKind::Weather);
    let second = add(&mut world, 0x811, RecordKind::Weather);
    let chance_global = add(&mut world, 0x812, RecordKind::Global);
    world
        .set_global(
            chance_global,
            Global {
                editor_id: Some("Chance".to_string()),
                value: 300.0,
            },
        )
        .expect("global");

    let entries = [
        ClimateWeather {
            weather: id(0x810),
            chance: 100,
            global: None,
        },
        ClimateWeather {
            weather: id(0x811),
            chance: 1,
            global: Some(id(0x812)),
        },
    ];

    assert_eq!(world.weighted_weather(&entries, 0), Some(first));
    assert_eq!(world.weighted_weather(&entries, 99), Some(first));
    assert_eq!(world.weighted_weather(&entries, 100), Some(second));
    assert_eq!(world.weighted_weather(&entries, 399), Some(second));
    assert_eq!(world.weighted_weather(&entries, 400), Some(first));
}

fn state_world() -> (World, FormHandle, FormHandle, FormHandle) {
    let mut world = World::new();
    let climate = add(&mut world, 0x820, RecordKind::Climate);
    let clear = add(&mut world, 0x821, RecordKind::Weather);
    let storm = add(&mut world, 0x822, RecordKind::Weather);
    world
        .set_weather(
            clear,
            Weather {
                editor_id: Some("Clear".to_string()),
                weather_data: [0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                ..Weather::default()
            },
        )
        .expect("clear");
    world
        .set_weather(
            storm,
            Weather {
                editor_id: Some("Storm".to_string()),
                weather_data: [0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                ..Weather::default()
            },
        )
        .expect("storm");
    world
        .set_climate(
            climate,
            Climate {
                weathers: vec![ClimateWeather {
                    weather: id(0x821),
                    chance: 100,
                    global: None,
                }],
                ..Climate::default()
            },
        )
        .expect("climate");

    (world, climate, clear, storm)
}

#[test]
fn weather_state_keeps_previous_weather_until_transition_finishes() {
    let (mut world, climate, clear, storm) = state_world();
    let mut state = WeatherState::with_seed(1);

    state.update(&world, climate, None, None, None, 10.0);
    assert_eq!(
        state.frame(),
        crate::WeatherFrame {
            current: Some(clear),
            previous: None,
            percent: 1.0,
            flash: 0.0,
        }
    );

    // Clearing the cached Default makes the next update roll the new climate
    // list and transition from the current weather.
    state.clear_override();

    let climate_form = world.climate_data(climate).expect("climate").clone();
    let mut list = climate_form;
    list.weathers[0].weather = id(0x822);
    world.set_climate(climate, list).expect("climate");
    state.update(&world, climate, None, None, None, 11.0);
    assert_eq!(
        state.frame(),
        crate::WeatherFrame {
            current: Some(storm),
            previous: Some(clear),
            percent: 0.0,
            flash: 0.0,
        }
    );

    // Storm's spread byte 128 yields 0.01 + 128/255 * 0.24 hours.

    let duration = 0.01 + 128.0 / 255.0 * 0.24;
    state.update(&world, climate, None, None, None, 11.0 + duration * 0.5);
    assert_eq!(state.frame().previous, Some(clear));
    assert!((state.frame().percent - 0.5).abs() < 1e-4);

    state.update(&world, climate, None, None, None, 11.0 + duration + 0.01);
    assert_eq!(
        state.frame(),
        crate::WeatherFrame {
            current: Some(storm),
            previous: None,
            percent: 1.0,
            flash: 0.0,
        }
    );
}

fn current_weather_name<'a>(world: &'a World, state: &WeatherState) -> Option<&'a str> {
    state
        .frame()
        .current
        .and_then(|form| world.weather_data(form))
        .and_then(|weather| weather.editor_id.as_deref())
}

#[test]
fn weather_state_prefers_region_and_forced_weather() {
    let (world, space, climate) = region_weather_world();
    let mut state = WeatherState::with_seed(7);

    state.update(&world, climate, None, Some(space), Some([5.0, 5.0]), 10.0);

    assert_eq!(current_weather_name(&world, &state), Some("Region"));

    let forced = world.form(id(0x801)).expect("forced form");
    state.force_weather(&world, forced, true, 10.5);
    state.update(&world, climate, None, Some(space), Some([5.0, 5.0]), 10.5);

    assert_eq!(current_weather_name(&world, &state), Some("Climate"));
    assert_eq!(state.override_weather(), Some(forced));
}

#[test]
fn weather_state_uses_the_cells_region_list() {
    let (mut world, space, climate) = region_weather_world();
    let listed = world.form(id(0x803)).expect("listed region form");
    let mut unlisted_data = world.region_data(listed).expect("listed region").clone();
    unlisted_data.editor_id = Some("Unlisted".to_string());
    unlisted_data.weather_override = true;
    unlisted_data.weather_priority = 100;

    let unlisted = add(&mut world, 0x804, RecordKind::Region);

    world
        .set_region(unlisted, unlisted_data)
        .expect("unlisted region");

    let mut cell_data = cell_value(0, 0);
    cell_data.regions = vec![id(0x803)];

    let cell_form = add(&mut world, 0x900, RecordKind::Cell);
    let cell = world
        .add_cell(cell_form, cell_data, Some(space))
        .expect("cell");

    let mut state = WeatherState::with_seed(7);
    state.update(
        &world,
        climate,
        Some(cell),
        Some(space),
        Some([5.0, 5.0]),
        10.0,
    );

    assert_eq!(current_weather_name(&world, &state), Some("Region"));
}
