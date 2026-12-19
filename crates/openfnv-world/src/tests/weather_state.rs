//! Persistent weather state selection and transition tests.

use openfnv_core::{GameTime, Position};
use openfnv_data::{Climate, ClimateWeather, Named, RecordKind, Weather, Worldspace};

use crate::{CellHandle, FormHandle, SkyMode, WeatherFrame, WeatherState, World};

use super::weather::{named_weather, region_weather_world};
use super::{add, cell_value, id};

fn state_world() -> (World, FormHandle, FormHandle, FormHandle) {
    let mut world = World::new();
    let climate = add(&mut world, 0x820, RecordKind::Climate);
    let clear = add(&mut world, 0x821, RecordKind::Weather);
    let storm = add(&mut world, 0x822, RecordKind::Weather);
    let clear_data = openfnv_data::WeatherData::default().with_transition_spread(255);
    let storm_data = openfnv_data::WeatherData::default().with_transition_spread(128);

    for (form, name, weather_data) in [(clear, "Clear", clear_data), (storm, "Storm", storm_data)] {
        world
            .set_weather(
                form,
                Weather {
                    editor_id: Some(name.to_owned()),
                    weather_data,
                    ..Weather::default()
                },
            )
            .expect("weather");
    }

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

fn climate_for(world: &mut World, raw: u32, weather: u32) -> FormHandle {
    let form = add(world, raw, RecordKind::Climate);
    world
        .set_climate(
            form,
            Climate {
                weathers: vec![ClimateWeather {
                    weather: id(weather),
                    chance: 100,
                    global: None,
                }],
                ..Climate::default()
            },
        )
        .expect("climate");

    form
}

fn climate_space(world: &mut World, raw: u32, climate: u32) -> FormHandle {
    let space = add(world, raw, RecordKind::Worldspace);
    world
        .set_worldspace(
            space,
            Worldspace {
                climate: Some(id(climate)),
                ..Worldspace::default()
            },
        )
        .expect("worldspace");

    space
}

fn region_cell(world: &mut World, space: FormHandle, raw: u32, region: u32) -> CellHandle {
    let mut data = cell_value(0, 0);
    data.regions = vec![id(region)];

    let form = add(world, raw, RecordKind::Cell);

    world.add_cell(form, data, Some(space)).expect("cell")
}

fn tick(state: &mut WeatherState, world: &World, climate: FormHandle, hour: f32) {
    state.update(world, climate, None, None, None, GameTime::from_hours(hour));
}

fn tick_region(
    state: &mut WeatherState,
    world: &World,
    climate: FormHandle,
    space: FormHandle,
    x: f32,
    hour: f32,
) {
    state.update(
        world,
        climate,
        None,
        Some(space),
        Some(Position::new(x, 5.0, 0.0)),
        GameTime::from_hours(hour),
    );
}

fn begin_region_cell(
    state: &mut WeatherState,
    world: &World,
    cell: CellHandle,
    space: FormHandle,
    hour: f32,
) {
    state.enter_cell(world, cell, Some(space), Position::new(5.0, 5.0, 0.0));
    state.update_mode(world, SkyMode::Exterior, GameTime::from_hours(hour));
}

fn current_weather_name<'a>(world: &'a World, state: &WeatherState) -> Option<&'a str> {
    state
        .frame()
        .current
        .and_then(|form| world.weather_data(form))
        .and_then(|weather| weather.editor_id.as_deref())
}

fn assert_weather(state: &WeatherState, current: FormHandle, previous: Option<FormHandle>) {
    let frame = state.frame();

    assert_eq!(frame.current, Some(current));
    assert_eq!(frame.previous, previous);
}

#[test]
fn weather_state_keeps_previous_weather_until_transition_finishes() {
    let (world, climate, clear, storm) = state_world();
    let mut state = WeatherState::with_seed(1);

    tick(&mut state, &world, climate, 10.0);
    assert_eq!(
        state.frame(),
        WeatherFrame {
            current: Some(clear),
            previous: None,
            percent: 1.0,
            flash: 0.0,
        }
    );

    state.set_weather(&world, storm, false, GameTime::from_hours(11.0));
    tick(&mut state, &world, climate, 11.0);
    assert_weather(&state, storm, Some(clear));
    assert_eq!(state.frame().percent, 0.0);

    let duration = 0.01 + 128.0 / 255.0 * 0.24;
    tick(&mut state, &world, climate, 11.0 + duration * 0.5);
    assert_eq!(state.frame().previous, Some(clear));
    assert!((state.frame().percent - 0.5).abs() < 1e-4);

    tick(&mut state, &world, climate, 11.0 + duration + 0.01);
    assert_weather(&state, storm, None);
    assert_eq!(state.frame().percent, 1.0);
}

#[test]
fn weather_state_prefers_region_and_forced_weather() {
    let (world, space, climate) = region_weather_world();
    let mut state = WeatherState::with_seed(7);
    tick_region(&mut state, &world, climate, space, 5.0, 10.0);
    assert_eq!(current_weather_name(&world, &state), Some("Region"));

    let forced = world.form(id(0x801)).expect("forced form");
    state.force_weather(&world, forced, true, GameTime::from_hours(10.5));
    tick_region(&mut state, &world, climate, space, 5.0, 10.5);

    assert_eq!(current_weather_name(&world, &state), Some("Climate"));
    assert_eq!(state.override_weather(), Some(forced));
    assert_eq!(state.region(), None);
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
    world.set_region(unlisted, unlisted_data).expect("region");

    let cell = region_cell(&mut world, space, 0x900, 0x803);
    let mut state = WeatherState::with_seed(7);
    begin_region_cell(&mut state, &world, cell, space, 10.0);
    assert_eq!(current_weather_name(&world, &state), Some("Region"));
    assert_eq!(state.region(), Some(listed));

    state.update(
        &world,
        climate,
        Some(cell),
        Some(space),
        Some(Position::new(20.0, 5.0, 0.0)),
        GameTime::from_hours(10.1),
    );
    assert_eq!(current_weather_name(&world, &state), Some("Region"));
    assert_eq!(state.region(), Some(listed));
}

#[test]
fn forcing_clears_the_region_until_the_next_cell_entry() {
    let (mut world, space, _) = region_weather_world();
    let cell = region_cell(&mut world, space, 0x902, 0x803);
    let clear = world.form(id(0x801)).expect("clear form");
    let region = world.form(id(0x803)).expect("region form");
    let mut state = WeatherState::with_seed(9);
    begin_region_cell(&mut state, &world, cell, space, 10.0);
    assert_eq!(current_weather_name(&world, &state), Some("Region"));

    state.force_weather(&world, clear, true, GameTime::from_hours(10.5));
    assert_eq!(current_weather_name(&world, &state), Some("Climate"));
    assert_eq!(state.region(), None);
    assert!(state.release_override());
    assert!(!state.release_override());
    state.update_mode(&world, SkyMode::Exterior, GameTime::from_hours(10.6));
    assert_eq!(current_weather_name(&world, &state), Some("Climate"));

    begin_region_cell(&mut state, &world, cell, space, 10.7);
    assert_eq!(state.region(), Some(region));
    assert_eq!(current_weather_name(&world, &state), Some("Region"));
}

#[test]
fn setting_weather_mid_fade_accelerates_the_transition() {
    let (world, climate, clear, storm) = state_world();
    let mut state = WeatherState::with_seed(1);
    let duration = 0.01 + 128.0 / 255.0 * 0.24;

    tick(&mut state, &world, climate, 10.0);
    state.set_weather(&world, storm, false, GameTime::from_hours(10.0));
    tick(&mut state, &world, climate, 10.0);
    tick(&mut state, &world, climate, 10.0 + duration * 0.5);
    assert!((state.frame().percent - 0.5).abs() < 1e-4);

    state.set_weather(
        &world,
        clear,
        false,
        GameTime::from_hours(10.0 + duration * 0.5),
    );
    tick(&mut state, &world, climate, 10.0 + duration * 0.55);
    assert_weather(&state, storm, Some(clear));
    assert!((state.frame().percent - 0.75).abs() < 1e-4);

    tick(&mut state, &world, climate, 10.0 + duration * 0.65);
    assert_weather(&state, storm, None);
    assert_eq!(state.frame().percent, 1.0);

    tick(&mut state, &world, climate, 10.0 + duration * 0.66);
    assert_weather(&state, clear, Some(storm));
}

#[test]
fn entering_a_new_climate_resets_weather_and_override() {
    let mut world = World::new();
    climate_for(&mut world, 0x820, 0x822);

    let climate_b = climate_for(&mut world, 0x821, 0x823);
    named_weather(&mut world, 0x822, "Clear");

    let storm = named_weather(&mut world, 0x823, "Storm");
    let space_a = climate_space(&mut world, 0x7f0, 0x820);
    let space_b = climate_space(&mut world, 0x7f1, 0x821);
    let cell_a = region_cell(&mut world, space_a, 0x900, 0);
    let cell_b = region_cell(&mut world, space_b, 0x901, 0);
    let mut state = WeatherState::with_seed(1);

    state.enter_cell(&world, cell_a, Some(space_a), Position::ZERO);
    state.update_mode(&world, SkyMode::Exterior, GameTime::from_hours(10.0));
    assert_eq!(current_weather_name(&world, &state), Some("Clear"));
    state.force_weather(&world, storm, true, GameTime::from_hours(10.5));
    assert_eq!(state.override_weather(), Some(storm));

    state.enter_cell(&world, cell_b, Some(space_b), Position::ZERO);
    assert_eq!(state.climate(), Some(climate_b));
    assert_eq!(state.frame().current, None);
    assert_eq!(state.override_weather(), None);
    state.update_mode(&world, SkyMode::Exterior, GameTime::from_hours(10.6));
    assert_weather(&state, storm, None);
    assert_eq!(state.frame().percent, 1.0);
}

#[test]
fn interior_sky_uses_xccm_and_ignores_region_weather() {
    let (mut world, space, _) = region_weather_world();
    let interior_climate = climate_for(&mut world, 0x830, 0x831);
    named_weather(&mut world, 0x831, "Interior");

    let mut cell_data = cell_value(0, 0);
    cell_data.named = Named {
        editor_id: Some("FakeExterior".to_string()),
        flags: 0x80,
        ..Named::default()
    };
    cell_data.regions = vec![id(0x803)];
    cell_data.climate = Some(id(0x830));

    let cell_form = add(&mut world, 0x910, RecordKind::Cell);
    let cell = world
        .add_cell(cell_form, cell_data, None)
        .expect("interior cell");
    let region = world.form(id(0x803)).expect("region form");
    let mut state = WeatherState::with_seed(1);

    begin_region_cell(&mut state, &world, cell, space, 10.0);
    assert_eq!(state.region(), Some(region));

    state.enter_cell(&world, cell, None, Position::new(5.0, 5.0, 0.0));
    assert_eq!(state.climate(), Some(interior_climate));
    assert_eq!(state.region(), Some(region));
    state.update_mode(&world, SkyMode::InteriorSky, GameTime::from_hours(10.0));
    assert_eq!(current_weather_name(&world, &state), Some("Interior"));
}

#[test]
fn precipitation_checks_current_and_previous_thresholds() {
    let (mut world, space, climate) = region_weather_world();
    let rainy = named_weather(&mut world, 0x840, "Rainy");
    let data = openfnv_data::WeatherData::default()
        .with_flags(0x04)
        .with_precipitation_thresholds(openfnv_data::PrecipitationThresholds::new(128, 128));
    world
        .set_weather(
            rainy,
            Weather {
                weather_data: data,
                ..Weather::default()
            },
        )
        .expect("rainy data");

    let dry = world.form(id(0x801)).expect("climate weather form");
    let mut state = WeatherState::with_seed(1);
    tick_region(&mut state, &world, climate, space, 20.0, 10.0);
    state.force_weather(&world, rainy, false, GameTime::from_hours(10.0));
    assert!(state.precipitation(&world, 0x04));
    assert!(!state.precipitation(&world, 0x08));

    state.set_weather(&world, dry, false, GameTime::from_hours(10.0));
    tick_region(&mut state, &world, climate, space, 20.0, 10.0);
    assert!(state.precipitation(&world, 0x04));

    tick_region(&mut state, &world, climate, space, 20.0, 10.006);
    assert!(!state.precipitation(&world, 0x04));
}

#[test]
fn snapshot_restores_weather_selection_transition_and_override() {
    let (world, climate, clear, storm) = state_world();
    let mut state = WeatherState::with_seed(3);

    tick(&mut state, &world, climate, 10.0);
    state.set_weather(&world, storm, true, GameTime::from_hours(10.5));
    tick(&mut state, &world, climate, 10.5);
    state.trigger_flash(0.75);
    assert_eq!(state.frame().current, Some(storm));
    assert_eq!(state.frame().previous, Some(clear));
    assert_eq!(state.override_weather(), Some(storm));

    let snapshot = state.snapshot(&world);
    let mut restored = WeatherState::with_seed(99);

    restored.restore(&world, &snapshot);

    assert_eq!(restored.frame(), state.frame());
    assert_eq!(restored.override_weather(), state.override_weather());
    assert_eq!(restored.snapshot(&world), snapshot);

    tick(&mut restored, &world, climate, 10.5);
    tick(&mut state, &world, climate, 10.5);
    assert_eq!(restored.frame(), state.frame());
}
