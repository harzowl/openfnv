use super::*;
use bevy::input::ButtonInput;
use bevy::input::mouse::MouseButton;
use bevy::ui::RelativeCursorPosition;

fn linked_app() -> App {
    linked_session_app(super::test_session())
}

fn linked_session_app(session: openfnv_game::Session) -> App {
    let mut app = super::app_with_session(session);
    app.insert_resource(InGameSettings::from_sections(
        openfnv_settings::Settings::SECTIONS,
    ));
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();
    app
}

fn component_count<C: bevy::prelude::Component>(app: &mut App) -> usize {
    app.world_mut().query::<&C>().iter(app.world()).count()
}

#[test]
fn graphics_page_spawns_linked_in_game_controls() {
    let mut app = linked_app();

    assert_eq!(
        component_count::<crate::debug_panel::TabButton>(&mut app),
        3
    );

    let texts = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();

    for label in [
        "Debug",
        "Display",
        "Graphics",
        "Antialiasing",
        "Bloom",
        "Precipitation",
    ] {
        assert!(texts.iter().any(|text| text == label), "{texts:?}");
    }

    for label in [
        "Auto Exposure",
        "Vsync",
        "Move Speed",
        "Game Hour",
        "Flying",
        "Hdr Override",
        "Hdr Target Luminance",
        "Cycle Weather",
    ] {
        assert!(texts.iter().any(|text| text == label), "{texts:?}");
    }

    assert_eq!(
        component_count::<crate::debug_panel::in_game::InGameToggleTrack>(&mut app),
        6
    );
    assert_eq!(
        component_count::<crate::debug_panel::in_game::slider::InGameSliderTrack>(&mut app),
        10
    );
    assert_eq!(
        component_count::<crate::debug_panel::in_game::slider::InGameResetButton>(&mut app),
        10
    );
    assert_eq!(
        component_count::<crate::debug_panel::in_game::WeatherCycleButton>(&mut app),
        1
    );
}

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
    let (mut world, id) = super::flat_cell();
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

#[test]
fn weather_button_cycles_active_climate_and_region_weathers() {
    let mut app = weather_app();
    let button = app
        .world_mut()
        .query_filtered::<Entity, With<crate::debug_panel::in_game::WeatherCycleButton>>()
        .single(app.world())
        .expect("weather button");

    app.world_mut()
        .entity_mut(button)
        .get_mut::<RelativeCursorPosition>()
        .expect("cursor position")
        .cursor_over = true;
    app.world_mut().resource_mut::<DebugUi>().panel_visible = true;

    let weather_name = |app: &App| -> Option<String> {
        let host = app.world().resource::<SessionHost>();
        let session = host.session.as_ref().expect("session");
        let current = session.weather_frame().current?;

        session
            .world()
            .weather_data(current)
            .and_then(|weather| weather.editor_id.clone())
    };

    let click = |app: &mut App| {
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.reset(MouseButton::Left);
        mouse.press(MouseButton::Left);
        super::advance(app, 1.0 / 60.0);
    };

    assert_eq!(weather_name(&app).as_deref(), Some("RegionWeather"));
    click(&mut app);
    assert_eq!(weather_name(&app).as_deref(), Some("Clear"));
    click(&mut app);
    assert_eq!(weather_name(&app).as_deref(), Some("Storm"));
    click(&mut app);
    assert_eq!(weather_name(&app).as_deref(), Some("RegionWeather"));
    assert_ne!(weather_name(&app).as_deref(), Some("Legacy"));
}

#[derive(Resource, Default)]
struct SettingsChanged {
    changed: bool,
}

fn record_settings_change(
    settings: Res<openfnv_render::RenderSettings>,
    mut changed: ResMut<SettingsChanged>,
) {
    changed.changed |= settings.is_changed();
}

#[test]
fn open_panel_without_input_does_not_touch_render_settings() {
    let mut app = linked_app();
    app.init_resource::<SettingsChanged>();
    app.add_systems(Update, record_settings_change);
    app.update();

    app.world_mut().resource_mut::<DebugUi>().panel_visible = true;
    app.world_mut().resource_mut::<SettingsChanged>().changed = false;
    app.update();

    assert!(!app.world().resource::<SettingsChanged>().changed);
}

#[test]
fn graphics_toggles_follow_their_live_settings() {
    let mut app = linked_app();

    let switch_state = |app: &mut App| {
        let track = app
            .world_mut()
            .query::<(&crate::debug_panel::in_game::InGameToggleTrack, &Node)>()
            .iter(app.world())
            .find(|(track, _)| {
                track.setting
                    == crate::InGameSetting {
                        section: "display",
                        field: "vsync",
                    }
            })
            .map(|(_, node)| node.justify_content)
            .expect("vsync track");
        let knob = app
            .world_mut()
            .query::<(
                &crate::debug_panel::in_game::InGameToggleKnob,
                &BackgroundColor,
            )>()
            .iter(app.world())
            .find(|(knob, _)| {
                knob.setting
                    == crate::InGameSetting {
                        section: "display",
                        field: "vsync",
                    }
            })
            .map(|(_, background)| background.0)
            .expect("vsync knob");

        (track, knob)
    };

    let (track, knob) = switch_state(&mut app);
    assert_eq!(track, JustifyContent::FlexEnd);
    assert_eq!(knob, crate::debug_panel::ACTIVE_BACKGROUND);

    app.world_mut()
        .resource_mut::<openfnv_render::RenderSettings>()
        .set_in_game_value(
            "display",
            "vsync",
            openfnv_settings::InGameValue::Bool { value: false },
        );
    app.update();

    let (track, knob) = switch_state(&mut app);
    assert_eq!(track, JustifyContent::FlexStart);
    assert_ne!(knob, crate::debug_panel::ACTIVE_BACKGROUND);
}

#[test]
fn conflicting_toggles_dim_the_disabled_control() {
    let mut app = linked_app();
    let label_opacity = |app: &mut App, field: &str| -> f32 {
        app.world_mut()
            .query::<(&crate::debug_panel::in_game::InGameControlLabel, &TextColor)>()
            .iter(app.world())
            .find(|(label, _)| label.setting.section == "graphics" && label.setting.field == field)
            .map(|(_, color)| color.0.alpha())
            .expect("control label")
    };

    let set = |app: &mut App, field: &str, value: bool| {
        app.world_mut()
            .resource_mut::<openfnv_render::RenderSettings>()
            .set_in_game_value(
                "graphics",
                field,
                openfnv_settings::InGameValue::Bool { value },
            );
        app.update();
    };

    assert!((label_opacity(&mut app, "bloom") - 0.4).abs() < 1e-3);
    assert!((label_opacity(&mut app, "auto_exposure") - 1.0).abs() < 1e-3);

    set(&mut app, "auto_exposure", false);
    assert!((label_opacity(&mut app, "bloom") - 1.0).abs() < 1e-3);
    assert!((label_opacity(&mut app, "auto_exposure") - 1.0).abs() < 1e-3);

    set(&mut app, "bloom", true);
    assert!((label_opacity(&mut app, "bloom") - 1.0).abs() < 1e-3);
    assert!((label_opacity(&mut app, "auto_exposure") - 0.4).abs() < 1e-3);
}

#[test]
fn linked_debug_settings_drive_the_session() {
    let mut app = app();
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();

    let mut render = app
        .world_mut()
        .resource_mut::<openfnv_render::RenderSettings>();
    assert!(render.set_in_game_value(
        "debug",
        "move_speed",
        openfnv_settings::InGameValue::Number { value: 500.0 }
    ));
    assert!(render.set_in_game_value(
        "debug",
        "game_hour",
        openfnv_settings::InGameValue::Number { value: 18.0 }
    ));
    assert!(render.set_in_game_value(
        "debug",
        "flying",
        openfnv_settings::InGameValue::Bool { value: true }
    ));
    app.update();

    let host = app.world().resource::<SessionHost>();
    let session = host.session.as_ref().expect("session");
    assert!((session.move_speed() - 500.0).abs() < f32::EPSILON);
    assert!(session.is_flying());
    assert!((session.game_hour() - 18.0).abs() < 1.0e-3);
}

#[test]
fn grid_window_setting_drives_the_session_radius() {
    let mut app = app();
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();

    let radius = |app: &App| {
        app.world()
            .resource::<SessionHost>()
            .session
            .as_ref()
            .expect("session")
            .cell_radius()
    };

    assert_eq!(
        radius(&app),
        openfnv_settings::Settings::default().graphics.cell_radius()
    );

    app.world_mut()
        .resource_mut::<openfnv_render::RenderSettings>()
        .settings_mut()
        .graphics
        .grids_to_load = 7;
    app.update();

    assert_eq!(radius(&app), 3);
}

#[test]
fn panel_defaults_to_debug_tab() {
    assert_eq!(
        DebugUi::default().active_tab,
        crate::debug::DebugTab::InGame { index: 0 }
    );
}
