//! Debug panel weather and precipitation cycle button tests.

use super::super::*;
use crate::InGameSettings;
use crate::debug::DebugUi;
use crate::debug::panel::cycle::WeatherCycleButton;
use openfnv_core::FormId;
use openfnv_data::RecordKind;

fn test_weather(world: &mut World, raw: u32, name: &str, data_flags: u8) -> FormId {
    let id = FormId::from_raw(raw);
    let form = world
        .add_form(id, RecordKind::Weather, 0)
        .expect("weather form");
    let mut weather_data = openfnv_data::WeatherData::default();

    weather_data.set_flags(data_flags);
    world
        .set_weather(
            form,
            openfnv_data::Weather {
                editor_id: Some(name.to_string()),
                weather_data,
                ..Default::default()
            },
        )
        .expect("weather");

    id
}

fn weather_entry(weather: FormId, chance: u32) -> openfnv_data::ClimateWeather {
    openfnv_data::ClimateWeather {
        weather,
        chance,
        global: None,
    }
}

fn add_climate(world: &mut World, space: openfnv_world::FormHandle, clear: FormId, storm: FormId) {
    let climate_id = FormId::from_raw(0x830);
    let climate = world
        .add_form(climate_id, RecordKind::Climate, 0)
        .expect("climate form");
    world
        .set_climate(
            climate,
            openfnv_data::Climate {
                weathers: vec![weather_entry(clear, 100), weather_entry(storm, 100)],
                ..Default::default()
            },
        )
        .expect("climate");
    world
        .set_worldspace(
            space,
            openfnv_data::Worldspace {
                climate: Some(climate_id),
                ..Default::default()
            },
        )
        .expect("worldspace data");
}

fn add_weather_region(
    world: &mut World,
    cell: openfnv_world::CellHandle,
    space: openfnv_world::FormHandle,
    weather: FormId,
) {
    let position = world.entry_spawn(cell).expect("spawn").transform.position;
    let region_id = FormId::from_raw(0x840);
    let region = world
        .add_form(region_id, RecordKind::Region, 0)
        .expect("region form");
    world
        .set_region(
            region,
            openfnv_data::Region {
                editor_id: Some("ActiveRegion".to_string()),
                worldspace: Some(FormId::from_raw(0x800)),
                shapes: vec![openfnv_data::RegionShape {
                    edge_falloff: 0,
                    points: vec![
                        openfnv_data::RegionPoint {
                            x: position.x - 1024.0,
                            y: position.y - 1024.0,
                        },
                        openfnv_data::RegionPoint {
                            x: position.x + 1024.0,
                            y: position.y - 1024.0,
                        },
                        openfnv_data::RegionPoint {
                            x: position.x + 1024.0,
                            y: position.y + 1024.0,
                        },
                        openfnv_data::RegionPoint {
                            x: position.x - 1024.0,
                            y: position.y + 1024.0,
                        },
                    ],
                }],
                weathers: vec![weather_entry(weather, 100)],
                weather_override: true,
                weather_priority: 0,
                imposter_refs: Vec::new(),
            },
        )
        .expect("region");

    let mut data = world.cell(cell).expect("cell").data().clone();
    data.regions.push(region_id);

    let cell_form = world.cell(cell).expect("cell").form();
    world
        .upsert_cell(cell_form, data, Some(space))
        .expect("upsert cell");
}

fn weather_app() -> App {
    let (mut world, id) = flat_cell();
    let cell = world.cell_by_id(id).expect("cell");
    let space = world
        .cell(cell)
        .and_then(|cell| cell.worldspace())
        .expect("worldspace");
    let clear = test_weather(&mut world, 0x820, "Clear", 0);
    let storm = test_weather(&mut world, 0x821, "Storm", 0);
    let _legacy = test_weather(&mut world, 0x822, "Legacy", 0);
    let region_weather = test_weather(&mut world, 0x823, "RegionWeather", 0);
    let _distant_rain = test_weather(&mut world, 0x824, "DistantRain", 0x04);

    add_climate(&mut world, space, clear, storm);
    add_weather_region(&mut world, cell, space, region_weather);

    let session = crate::tests::session_for(world, id, 2);
    let mut app = app_with_session(session);
    app.insert_resource(InGameSettings::from_sections(
        openfnv_settings::Settings::SECTIONS,
    ));
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();

    app
}

fn click_weather_button(app: &mut App) {
    let button = marked_entity::<WeatherCycleButton>(app);
    app.world_mut().resource_mut::<DebugUi>().panel_visible = true;
    hover_entity(app, button, InheritedVisibility::VISIBLE);
    click_left(app);
}

#[test]
fn weather_button_cycles_active_climate_and_region_weathers() {
    let mut app = weather_app();

    let weather_name = |app: &App| -> Option<String> {
        let host = app.world().resource::<SessionHost>();
        let session = host.session.as_ref().expect("session");
        let current = session.weather_frame().current?;

        session.with_world(|world| {
            world
                .weather_data(current)
                .and_then(|weather| weather.editor_id.clone())
        })
    };

    assert_eq!(weather_name(&app).as_deref(), Some("RegionWeather"));

    for expected in [
        "DistantRain",
        "Clear",
        "Storm",
        "RegionWeather",
        "DistantRain",
    ] {
        click_weather_button(&mut app);
        assert_eq!(weather_name(&app).as_deref(), Some(expected));
    }

    assert_ne!(weather_name(&app).as_deref(), Some("Legacy"));
}
