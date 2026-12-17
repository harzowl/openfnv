//! Start menu, save and load tests.

use super::*;

#[test]
fn escape_opens_the_pause_menu_and_pauses_the_session() {
    let (mut app, window, start) = windowed_app();

    let start_hour = app
        .world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session")
        .game_hour();

    press_key(&mut app, KeyCode::Escape);

    assert!(app.world().resource::<StartMenu>().is_open());
    assert_eq!(menu_page(&app), Page::Main);
    assert_eq!(cursor_state(&app, window), (true, CursorGrabMode::None));

    for _ in 0..30 {
        advance(&mut app, 1.0 / 30.0);
    }

    let paused = app
        .world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session");
    assert_eq!(paused.game_hour(), start_hour);
    assert_eq!(pose(&app), start);

    press_keys(&mut app, &[KeyCode::Escape]);

    assert!(!app.world().resource::<StartMenu>().is_open());
    assert_eq!(cursor_state(&app, window), (false, CursorGrabMode::Locked));
}

#[test]
fn menu_saves_a_new_numbered_save_and_loads_it() {
    let (mut app, _directory, data) = save_app();
    let saves = data.saves_directory();
    let saved = pose(&app);

    press_keys(
        &mut app,
        &[KeyCode::Escape, KeyCode::ArrowDown, KeyCode::Enter],
    );
    assert_eq!(menu_page(&app), Page::Save);
    press_key(&mut app, KeyCode::Enter);

    assert!(!app.world().resource::<StartMenu>().is_open());

    let entries = openfnv_save::list_saves(&saves).expect("saves");
    assert_eq!(entries.len(), 1);

    let header = entries[0].header.as_ref().expect("header");
    assert_eq!(header.save_number, 1);
    assert_eq!(header.location, "HostTest");

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);

    for _ in 0..30 {
        advance(&mut app, 1.0 / 60.0);
    }

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyW);
    assert!((pose(&app).transform.position.y - saved.transform.position.y).abs() > 20.0);

    press_keys(
        &mut app,
        &[
            KeyCode::Escape,
            KeyCode::ArrowDown,
            KeyCode::ArrowDown,
            KeyCode::Enter,
        ],
    );
    assert_eq!(menu_page(&app), Page::Load);
    press_key(&mut app, KeyCode::Enter);

    let restored = pose(&app);
    assert!((restored.transform.position.x - saved.transform.position.x).abs() < 1e-3);
    assert!((restored.transform.position.y - saved.transform.position.y).abs() < 1e-3);
    assert!(
        (restored.transform.position.z - saved.transform.position.z).abs() < 0.5,
        "{restored:?} vs {saved:?}"
    );
    assert!(!app.world().resource::<StartMenu>().is_open());
}
