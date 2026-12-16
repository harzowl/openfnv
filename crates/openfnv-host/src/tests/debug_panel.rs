use super::*;

mod cycle;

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

fn assert_component_count<C: bevy::prelude::Component>(app: &mut App, expected: usize) {
    assert_eq!(component_count::<C>(app), expected);
}

fn assert_panel_texts(app: &mut App, labels: &[&str]) {
    let texts = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();

    for label in labels {
        assert!(texts.iter().any(|text| text == label), "{texts:?}");
    }
}

#[test]
fn graphics_page_spawns_linked_in_game_controls() {
    let mut app = linked_app();

    assert_component_count::<crate::debug::panel::TabButton>(&mut app, 3);
    assert_panel_texts(
        &mut app,
        &[
            "Debug",
            "Display",
            "Graphics",
            "Antialiasing",
            "Bloom",
            "Precipitation",
            "Auto Exposure",
            "Vsync",
            "Move Speed",
            "Game Hour",
            "Flying",
            "Cycle Weather",
            "Cycle Test Precipitation",
        ],
    );
    assert_component_count::<crate::debug::panel::in_game::InGameToggleTrack>(&mut app, 5);
    assert_component_count::<crate::debug::panel::in_game::slider::InGameSliderTrack>(&mut app, 2);
    assert_component_count::<crate::debug::panel::in_game::slider::InGameResetButton>(&mut app, 2);
    assert_component_count::<crate::debug::panel::in_game::cycle::WeatherCycleButton>(&mut app, 1);
    assert_component_count::<crate::debug::panel::in_game::cycle::PrecipitationTestButton>(
        &mut app, 1,
    );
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
            .query::<(&crate::debug::panel::in_game::InGameToggleTrack, &Node)>()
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
                &crate::debug::panel::in_game::InGameToggleKnob,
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
    assert_eq!(knob, crate::debug::panel::ACTIVE_BACKGROUND);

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
    assert_ne!(knob, crate::debug::panel::ACTIVE_BACKGROUND);
}

#[test]
fn conflicting_toggles_dim_the_disabled_control() {
    let mut app = linked_app();
    let label_opacity = |app: &mut App, field: &str| -> f32 {
        app.world_mut()
            .query::<(
                &crate::debug::panel::in_game::InGameControlLabel,
                &TextColor,
            )>()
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
