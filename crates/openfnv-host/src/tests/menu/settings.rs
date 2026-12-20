//! Settings screen and linked-control tests.

use super::super::*;
use crate::menu::layout::MenuRoot;
use crate::menu::settings::{
    InGameButton, InGameControlLabel, InGameOptionButton, InGameToggleTrack,
};

/// Opens the Display section page through the pause menu keyboard path.
fn open_display_section(app: &mut App) {
    press_keys(
        app,
        &[
            KeyCode::Escape,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::Enter,
            KeyCode::Enter,
        ],
    );
}

/// Returns the linked setting button entity for one display field.
fn display_button(app: &mut App, field: &str) -> Entity {
    app.world_mut()
        .query::<(Entity, &InGameButton)>()
        .iter(app.world())
        .find(|(_, button)| button.setting.section == "display" && button.setting.field == field)
        .map(|(entity, _)| entity)
        .expect("display setting button")
}

#[test]
fn settings_pages_are_generated_from_linked_sections() {
    let mut app = linked_app();
    let root = marked_entity::<MenuRoot>(&mut app);

    let labels = texts_under(&mut app, root);

    for label in [
        "Antialiasing",
        "Bloom",
        "Precipitation",
        "Auto Exposure",
        "Vsync",
        "Crosshair",
    ] {
        assert!(labels.iter().any(|text| text == label), "{labels:?}");
    }

    assert!(!labels.iter().any(|text| text == "Debug"));
    assert_eq!(
        component_count_under::<InGameToggleTrack>(&mut app, root),
        5
    );
    assert_eq!(
        component_count_under::<InGameOptionButton>(&mut app, root),
        4
    );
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
        .set_in_ui_value(
            "graphics",
            "auto_exposure",
            openfnv_settings::UiValue::Bool { value: false },
        );
    app.update();

    assert!((opacity(&mut app, "bloom") - 1.0).abs() < 1e-3);
}

#[test]
fn settings_page_highlights_on_hover_and_changes_vsync_through_a_menu_click() {
    let mut app = linked_app();
    open_display_section(&mut app);
    assert!(matches!(menu_page(&app), Page::Section { index: 0 }));

    let entity = display_button(&mut app, "vsync");
    hover_entity(&mut app, entity, InheritedVisibility::VISIBLE);
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(
        app.world()
            .entity(entity)
            .get::<BackgroundColor>()
            .expect("background")
            .0,
        crate::menu::HOVER_BACKGROUND
    );

    click_left(&mut app);

    assert!(
        !app.world()
            .resource::<openfnv_render::RenderSettings>()
            .settings()
            .display
            .vsync
    );
}
