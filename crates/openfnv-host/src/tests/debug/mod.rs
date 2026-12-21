//! F3 diagnostic overlay and F4 debug panel tests.

use super::*;
use crate::debug::panel::DebugPanelRoot;
use crate::debug::{DebugOverlayRoot, DebugText, DebugUi, readout};

/// Returns a root's display and visibility state.
fn root_state(app: &App, entity: Entity) -> (Display, Visibility) {
    let root = app.world().entity(entity);

    (
        root.get::<Node>().expect("node").display,
        *root.get::<Visibility>().expect("visibility"),
    )
}

/// Returns the current overlay text.
fn overlay_text(app: &mut App) -> String {
    app.world_mut()
        .query_filtered::<&Text, With<DebugText>>()
        .single(app.world())
        .expect("overlay text")
        .0
        .clone()
}

/// Starts an app with its startup overlays spawned.
fn started_app() -> (App, Entity) {
    let mut app = app();
    let window = spawn_window(&mut app);
    app.update();

    (app, window)
}

/// Asserts whether one debug root is shown or hidden.
fn assert_root_visible(app: &App, root: Entity, visible: bool) {
    let expected = if visible {
        (Display::Flex, Visibility::Visible)
    } else {
        (Display::None, Visibility::Hidden)
    };

    assert_eq!(root_state(app, root), expected);
}

/// Asserts whether the F3 overlay resource and root are visible.
fn assert_overlay(app: &App, root: Entity, visible: bool) {
    assert_eq!(app.world().resource::<DebugUi>().overlay_visible(), visible);
    assert_root_visible(app, root, visible);
}

/// Asserts the gameplay cursor remains hidden and locked.
fn assert_locked_cursor(app: &App, window: Entity) {
    assert_eq!(cursor_state(app, window), (false, CursorGrabMode::Locked));
}

/// Asserts the pause menu is open on its main page.
fn assert_main_menu_open(app: &App) {
    assert!(app.world().resource::<StartMenu>().is_open());
    assert_eq!(menu_page(app), Page::Main);
}

#[test]
fn f3_toggles_the_overlay_without_taking_input_or_cursor() {
    let (mut app, window) = started_app();

    let root = marked_entity::<DebugOverlayRoot>(&mut app);
    assert_overlay(&app, root, false);
    assert_locked_cursor(&app, window);

    press_key(&mut app, KeyCode::F3);

    assert_overlay(&app, root, true);
    assert!(overlay_text(&mut app).contains("cell 00000abc HostTest"));
    assert_locked_cursor(&app, window);

    press_key(&mut app, KeyCode::F3);

    assert_overlay(&app, root, false);
    assert_locked_cursor(&app, window);
}

#[test]
fn f4_toggles_panel_and_releases_cursor() {
    let (mut app, window) = started_app();
    let root = marked_entity::<DebugPanelRoot>(&mut app);

    assert_root_visible(&app, root, false);
    assert_locked_cursor(&app, window);

    press_key(&mut app, KeyCode::F4);

    assert!(app.world().resource::<DebugUi>().panel_visible());
    assert_root_visible(&app, root, true);
    assert_eq!(cursor_state(&app, window), (true, CursorGrabMode::None));

    press_key(&mut app, KeyCode::F4);

    assert!(!app.world().resource::<DebugUi>().panel_visible());
    assert_root_visible(&app, root, false);
    assert_locked_cursor(&app, window);
}

#[test]
fn f3_toggles_the_overlay_without_changing_the_pause_menu() {
    let (mut app, _window) = started_app();
    let root = marked_entity::<DebugOverlayRoot>(&mut app);

    press_key(&mut app, KeyCode::Escape);
    assert_main_menu_open(&app);

    press_key(&mut app, KeyCode::F3);

    assert_overlay(&app, root, true);
    assert_main_menu_open(&app);
}

#[test]
fn overlay_fps_updates_once_per_second() {
    let (mut app, _window) = started_app();
    app.world_mut()
        .resource_mut::<DebugUi>()
        .set_overlay_visible(true);

    advance(&mut app, 0.25);
    assert!(overlay_text(&mut app).starts_with("FPS 0.0\n"));

    for _ in 0..2 {
        advance(&mut app, 0.25);
    }

    assert!(overlay_text(&mut app).starts_with("FPS 0.0\n"));

    advance(&mut app, 0.25);
    assert!(overlay_text(&mut app).starts_with("FPS 4.0\n"));

    advance(&mut app, 0.25);
    assert!(overlay_text(&mut app).starts_with("FPS 4.0\n"));
}

#[test]
fn overlay_readout_lists_session_place_and_state_lines() {
    let app = app();
    let host = app.world().resource::<SessionHost>();
    let text = readout(Some(host), 60.0);

    assert!(text.starts_with("FPS 60.0\n"), "{text}");
    assert!(text.contains("\ncell 00000abc HostTest\n"), "{text}");
    assert!(text.contains("\nregion --\n"), "{text}");
    assert!(text.contains("\nworldspace --\n"), "{text}");
    assert!(text.contains("\nweather --\n"), "{text}");
    assert!(text.contains("\nclimate --\n"), "{text}");
    assert!(text.contains("\npos "), "{text}");
    assert!(text.contains("\nrot "), "{text}");
    assert!(text.contains("\ntime 10:00\n"), "{text}");
    assert!(text.contains("\nfly off\n"), "{text}");
    assert!(text.contains("\nspeed "), "{text}");
    assert!(text.ends_with("\nsprint off"), "{text}");
    assert_eq!(readout(None, 60.0), "no session");
}

mod panel;
