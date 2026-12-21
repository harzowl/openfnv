//! F4 debug panel tests.

mod cycle;

use super::super::*;
use crate::debug::panel::cycle::WeatherCycleButton;
use crate::debug::panel::{DebugPanelRoot, TabButton};
use crate::debug::{DebugTab, DebugUi};
use crate::menu::settings::slider::{InGameResetButton, InGameSliderTrack};
use crate::menu::settings::{InGameButton, InGameToggleTrack};

#[test]
fn f4_panel_spawns_debug_hdr_and_settings_controls() {
    let mut app = linked_app();
    let root = marked_entity::<DebugPanelRoot>(&mut app);
    let labels = texts_under(&mut app, root);

    for label in [
        "Debug",
        "Display",
        "Graphics",
        "Move Speed",
        "Game Hour",
        "Flying",
        "Hdr Override",
        "Hdr Target Luminance",
        "Hdr Upper Luminance Clamp",
        "Hdr Eye Adapt Speed",
        "Hdr Bright Clamp",
        "Hdr Bright Scale",
        "Hdr Blur Radius",
        "Hdr Min Exposure",
        "Hdr Max Exposure",
        "Cycle Weather",
        "Antialiasing",
        "Bloom",
        "Precipitation",
        "Auto Exposure",
        "Vsync",
    ] {
        assert!(labels.iter().any(|text| text == label), "{labels:?}");
    }

    assert_eq!(component_count_under::<TabButton>(&mut app, root), 3);
    assert_eq!(
        component_count_under::<InGameToggleTrack>(&mut app, root),
        6
    );
    assert_eq!(
        component_count_under::<InGameSliderTrack>(&mut app, root),
        10
    );
    assert_eq!(
        component_count_under::<InGameResetButton>(&mut app, root),
        10
    );
    assert_eq!(
        component_count_under::<WeatherCycleButton>(&mut app, root),
        1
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
fn opening_f4_panel_without_input_does_not_touch_render_settings() {
    let mut app = linked_app();
    app.init_resource::<SettingsChanged>();
    app.add_systems(Update, record_settings_change);
    app.update();

    app.world_mut()
        .resource_mut::<DebugUi>()
        .set_panel_visible(true);
    app.world_mut().resource_mut::<SettingsChanged>().changed = false;
    app.update();

    assert!(!app.world().resource::<SettingsChanged>().changed);
}

#[test]
fn f4_panel_hdr_override_highlights_and_accepts_clicks() {
    let mut app = linked_app();
    press_key(&mut app, KeyCode::F4);
    assert!(app.world().resource::<DebugUi>().panel_visible());

    let button = app
        .world_mut()
        .query::<(Entity, &InGameButton)>()
        .iter(app.world())
        .find(|(_, button)| {
            button.setting.section == "debug" && button.setting.field == "hdr_override"
        })
        .map(|(entity, _)| entity)
        .expect("hdr override button");

    hover_entity(&mut app, button, InheritedVisibility::VISIBLE);
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(
        app.world()
            .entity(button)
            .get::<BackgroundColor>()
            .expect("background")
            .0,
        crate::menu::HOVER_BACKGROUND
    );

    click_left(&mut app);

    assert!(
        app.world()
            .resource::<openfnv_render::RenderSettings>()
            .settings()
            .debug
            .hdr_override
    );
}

#[test]
fn f4_tab_click_switches_the_active_page() {
    let mut app = linked_app();
    let display = app
        .world_mut()
        .query::<(Entity, &TabButton)>()
        .iter(app.world())
        .find(|(_, button)| button.tab == DebugTab::InGame { index: 1 })
        .map(|(entity, _)| entity)
        .expect("display tab");

    press_key(&mut app, KeyCode::F4);
    hover_entity(&mut app, display, InheritedVisibility::VISIBLE);
    click_left(&mut app);

    assert_eq!(
        app.world().resource::<DebugUi>().active_tab,
        DebugTab::InGame { index: 1 }
    );
}

#[test]
fn panel_defaults_to_debug_tab() {
    assert_eq!(DebugUi::default().active_tab, DebugTab::InGame { index: 0 });
}
