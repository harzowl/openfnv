//! Session weather transition and override integration.

use openfnv_core::{GameTime, Seconds};

use openfnv_core::FormId;
use openfnv_data::{CellGrid, Climate, ClimateWeather, RecordKind, Weather, Worldspace};
use openfnv_world::World;

use super::super::add_landscape_cell;
use crate::{Input, Session};

fn weather(name: &str, spread: u8) -> Weather {
    let mut weather_data = openfnv_data::WeatherData::default();

    weather_data.set_transition_spread(spread);

    Weather {
        identity: openfnv_data::WeatherIdentity {
            editor_id: Some(name.to_string()),
            ..openfnv_data::WeatherIdentity::default()
        },
        packed: weather_data,
        ..Weather::default()
    }
}

fn add_weathers(world: &mut World) {
    let clear = world
        .add_form(FormId::from_raw(0x0100_0802), RecordKind::Weather, 0)
        .expect("clear form");
    let storm = world
        .add_form(FormId::from_raw(0x0100_0803), RecordKind::Weather, 0)
        .expect("storm form");

    world
        .set_weather(clear, weather("Clear", 255))
        .expect("clear");
    world
        .set_weather(storm, weather("Storm", 255))
        .expect("storm");
}

fn weather_world() -> (World, FormId) {
    let mut world = World::new();
    let space = world
        .add_form(FormId::from_raw(0x0100_0800), RecordKind::Worldspace, 0)
        .expect("worldspace form");
    let climate_id = FormId::from_raw(0x0100_0801);
    let climate_form = world
        .add_form(climate_id, RecordKind::Climate, 0)
        .expect("climate form");

    add_weathers(&mut world);

    world
        .set_climate(
            climate_form,
            Climate {
                weathers: vec![ClimateWeather {
                    weather: FormId::from_raw(0x0100_0802),
                    fallback: openfnv_data::ClimateChance { chance: 100 },
                    global: None,
                }],
                ..Climate::default()
            },
        )
        .expect("climate");
    world
        .set_worldspace(
            space,
            Worldspace {
                climate: Some(climate_id),
                ..Worldspace::default()
            },
        )
        .expect("worldspace");
    add_landscape_cell(
        &mut world,
        0x0100_0900,
        CellGrid { x: 0, y: 0 },
        Some(space),
    );

    (world, FormId::from_raw(0x0100_0900))
}

fn current_name(session: &Session) -> Option<String> {
    let current = session.weather_frame().current?;

    session.with_world(|world| {
        world
            .weather_data(current)
            .and_then(|weather| weather.identity.editor_id.as_deref().map(str::to_owned))
    })
}

fn raw_id(session: &Session, form: Option<openfnv_world::FormHandle>) -> Option<FormId> {
    session.with_world(|world| {
        form.and_then(|form| world.form_data(form))
            .map(openfnv_world::Form::id)
    })
}

#[test]
fn session_weather_override_and_transition_follow_time() {
    let (world, cell) = weather_world();
    let mut session = crate::tests::test_session(world, cell, 1);
    let storm = FormId::from_raw(0x0100_0803);
    let clear = FormId::from_raw(0x0100_0802);

    assert_eq!(current_name(&session).as_deref(), Some("Clear"));
    assert!(session.force_weather(storm, true));
    session.step(Input::default(), Seconds::new(0.0));
    assert_eq!(current_name(&session).as_deref(), Some("Storm"));
    assert_eq!(session.weather_frame().percent, 1.0);

    session.clear_weather_override();
    session.step(Input::default(), Seconds::new(0.0));

    let frame = session.weather_frame();
    assert_eq!(raw_id(&session, frame.previous), Some(storm));
    assert_eq!(raw_id(&session, frame.current), Some(clear));
    assert_eq!(frame.percent, 0.0);

    let start_hour = Session::initial_game_hour().hours();
    session.set_game_hour(GameTime::from_hours(start_hour + 0.125));
    assert!((session.weather_frame().percent - 0.5).abs() < 1e-4);

    session.set_game_hour(GameTime::from_hours(start_hour + 0.251));
    assert_eq!(session.weather_frame().previous, None);
    assert_eq!(session.weather_frame().percent, 1.0);
}
