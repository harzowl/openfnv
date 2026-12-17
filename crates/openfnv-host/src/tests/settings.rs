//! Settings screen and linked-control tests.

use bevy::input::mouse::MouseButton;
use bevy::ui::RelativeCursorPosition;

use super::*;
use crate::InGameSettings;
use crate::menu::settings::{
    InGameButton, InGameControlLabel, InGameOptionButton, InGameToggleTrack,
};

fn linked_app() -> App {
    let mut app = app_with_session(test_session());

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

fn texts(app: &mut App) -> Vec<String> {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect()
}

#[test]
fn settings_pages_are_generated_from_linked_sections() {
    let mut app = linked_app();

    let labels = texts(&mut app);

    for label in [
        "Antialiasing",
        "Bloom",
        "Precipitation",
        "Auto Exposure",
        "Vsync",
    ] {
        assert!(labels.iter().any(|text| text == label), "{labels:?}");
    }

    assert!(!labels.iter().any(|text| text == "Debug"));
    assert_eq!(component_count::<InGameToggleTrack>(&mut app), 4);
    assert_eq!(component_count::<InGameOptionButton>(&mut app), 4);
}

#[test]
fn conflicting_settings_dim_the_disabled_control() {
    let mut app = linked_app();

    let opacity = |app: &mut App, field: &str| -> f32 {
        app.world_mut()
            .query::<(&InGameControlLabel, &TextColor)>()
            .iter(app.world())
            .find(|(label, _)| label.setting.section == "graphics" && label.setting.field == field)
            .map(|(_, color)| color.0.alpha())
            .expect("label")
    };

    assert!((opacity(&mut app, "bloom") - 0.4).abs() < 1e-3);
    assert!((opacity(&mut app, "auto_exposure") - 1.0).abs() < 1e-3);

    app.world_mut()
        .resource_mut::<openfnv_render::RenderSettings>()
        .set_in_game_value(
            "graphics",
            "auto_exposure",
            openfnv_settings::InGameValue::Bool { value: false },
        );
    app.update();

    assert!((opacity(&mut app, "bloom") - 1.0).abs() < 1e-3);
}

#[test]
fn settings_page_changes_vsync_through_a_menu_click() {
    let mut app = linked_app();

    press_keys(
        &mut app,
        &[
            KeyCode::Escape,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::Enter,
        ],
    );
    assert_eq!(menu_page(&app), Page::Settings);
    press_key(&mut app, KeyCode::Enter);
    assert!(matches!(menu_page(&app), Page::Section { index: 0 }));

    let vsync_button = app
        .world_mut()
        .query::<(&RelativeCursorPosition, &InGameButton)>()
        .iter(app.world())
        .find(|(_, button)| button.setting.section == "display" && button.setting.field == "vsync")
        .map(|(_, button)| button.setting)
        .expect("vsync button");

    let entity = app
        .world_mut()
        .query::<(Entity, &InGameButton)>()
        .iter(app.world())
        .find(|(_, button)| button.setting == vsync_button)
        .map(|(entity, _)| entity)
        .expect("entity");

    app.world_mut()
        .entity_mut(entity)
        .get_mut::<RelativeCursorPosition>()
        .expect("cursor")
        .cursor_over = true;

    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.reset(MouseButton::Left);
    mouse.press(MouseButton::Left);
    advance(&mut app, 1.0 / 60.0);

    assert!(
        !app.world()
            .resource::<openfnv_render::RenderSettings>()
            .settings()
            .display
            .vsync
    );
}
