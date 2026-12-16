//! Debug panel weather and precipitation cycle button tests.

use super::super::*;
use super::{linked_app, linked_session_app};
use bevy::input::mouse::MouseButton;
use bevy::ui::RelativeCursorPosition;

fn test_weather(world: &mut World, raw: u32, name: &str) -> FormId {
    let id = FormId::from_raw(raw);
    let form = world
        .add_form(id, RecordKind::Weather, 0)
        .expect("weather form");
    world
        .set_weather(
            form,
            openfnv_data::Weather {
                editor_id: Some(name.to_string()),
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
    let clear = test_weather(&mut world, 0x820, "Clear");
    let storm = test_weather(&mut world, 0x821, "Storm");
    let _legacy = test_weather(&mut world, 0x822, "Legacy");
    let region_weather = test_weather(&mut world, 0x823, "RegionWeather");

    add_climate(&mut world, space, clear, storm);
    add_weather_region(&mut world, cell, space, region_weather);

    let session = openfnv_game::Session::new(world, id, 2).expect("session");

    linked_session_app(session)
}

fn click_button<M: Component>(app: &mut App) {
    let button = app
        .world_mut()
        .query_filtered::<Entity, With<M>>()
        .single(app.world())
        .expect("cycle button");

    app.world_mut()
        .entity_mut(button)
        .get_mut::<RelativeCursorPosition>()
        .expect("cursor position")
        .cursor_over = true;
    app.world_mut().resource_mut::<DebugUi>().panel_visible = true;

    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.reset(MouseButton::Left);
    mouse.press(MouseButton::Left);

    advance(app, 1.0 / 60.0);
}

#[test]
fn precipitation_button_cycles_the_test_override() {
    let mut app = linked_app();
    app.insert_resource(openfnv_render::PrecipitationTest::default());
    app.update();

    for expected in [
        Some("meshes\\nvdlc02\\sky\\nvdlc02rain.nif"),
        Some("meshes\\nvdlc02\\sky\\nvdlc02rain2.nif"),
        Some("meshes\\nvdlc02\\sky\\nvdlc02rainup.nif"),
        Some("meshes\\nvdlc02\\sky\\nvdlc02rainup2.nif"),
        None,
    ] {
        click_button::<crate::debug_panel::in_game::cycle::PrecipitationTestButton>(&mut app);

        let actual = app
            .world()
            .resource::<openfnv_render::PrecipitationTest>()
            .path();
        assert_eq!(actual, expected);
    }
}

#[test]
fn weather_button_cycles_active_climate_and_region_weathers() {
    let mut app = weather_app();

    let weather_name = |app: &App| -> Option<String> {
        let host = app.world().resource::<SessionHost>();
        let session = host.session.as_ref().expect("session");
        let current = session.weather_frame().current?;

        session
            .world()
            .weather_data(current)
            .and_then(|weather| weather.editor_id.clone())
    };

    assert_eq!(weather_name(&app).as_deref(), Some("RegionWeather"));

    for expected in ["Clear", "Storm", "RegionWeather"] {
        click_button::<crate::debug_panel::in_game::cycle::WeatherCycleButton>(&mut app);
        assert_eq!(weather_name(&app).as_deref(), Some(expected));
    }

    assert_ne!(weather_name(&app).as_deref(), Some("Legacy"));
}
