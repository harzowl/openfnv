use super::*;

fn linked_app() -> App {
    let mut app = super::app();
    app.insert_resource(InGameSettings::from_sections(
        openfnv_settings::Settings::SECTIONS,
    ));
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();
    app
}

#[test]
fn graphics_page_spawns_linked_in_game_controls() {
    let mut app = linked_app();

    let tabs = app
        .world_mut()
        .query::<&crate::debug_panel::TabButton>()
        .iter(app.world())
        .count();
    assert_eq!(tabs, 3);

    let texts = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect::<Vec<_>>();
    assert!(texts.iter().any(|text| text == "Debug"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Display"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Graphics"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Antialiasing"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Vsync"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Move Speed"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Game Hour"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Flying"), "{texts:?}");

    let switches = app
        .world_mut()
        .query::<&crate::debug_panel::in_game::InGameToggleTrack>()
        .iter(app.world())
        .count();
    assert_eq!(switches, 2);

    let sliders = app
        .world_mut()
        .query::<&crate::debug_panel::in_game::slider::InGameSliderTrack>()
        .iter(app.world())
        .count();
    assert_eq!(sliders, 2);

    let resets = app
        .world_mut()
        .query::<&crate::debug_panel::in_game::slider::InGameResetButton>()
        .iter(app.world())
        .count();
    assert_eq!(resets, 2);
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
