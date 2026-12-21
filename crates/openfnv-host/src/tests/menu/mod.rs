//! Start menu, save and load tests.

use super::save::assert_top_right_toast;
use super::*;
use crate::PendingWorld;
use crate::menu::layout::MenuButton;

/// Returns the menu button entity registered for one action.
fn menu_button(app: &mut App, action: crate::menu::Action) -> Entity {
    app.world_mut()
        .query::<(Entity, &MenuButton)>()
        .iter(app.world())
        .find(|(_, button)| button.action == action)
        .map(|(entity, _)| entity)
        .expect("menu button")
}

#[test]
fn menu_submenu_buttons_work_with_stale_hidden_hover() {
    let (mut app, _directory, data) = save_app();
    let saves = data.saves_directory();
    app.update();
    assert_eq!(menu_root_visibility(&mut app), Visibility::Hidden);

    press_key(&mut app, KeyCode::Escape);
    assert_eq!(menu_root_visibility(&mut app), Visibility::Visible);

    let save_page = menu_button(&mut app, crate::menu::Action::SavePage);
    hover_entity(&mut app, save_page, InheritedVisibility::VISIBLE);
    click_left(&mut app);

    assert_eq!(menu_page(&app), Page::Save);

    hover_entity(&mut app, save_page, InheritedVisibility::HIDDEN);

    let new_save = menu_button(&mut app, crate::menu::Action::NewSave);
    hover_entity(&mut app, new_save, InheritedVisibility::VISIBLE);
    click_left(&mut app);

    assert!(!app.world().resource::<StartMenu>().is_open());
    assert_eq!(menu_root_visibility(&mut app), Visibility::Hidden);
    assert_eq!(
        openfnv_save::SaveEntry::list(&saves).expect("saves").len(),
        1
    );
}

#[test]
fn menu_buttons_highlight_on_hover() {
    let (mut app, _directory, _data) = save_app();
    app.update();

    press_key(&mut app, KeyCode::Escape);

    let load_page = menu_button(&mut app, crate::menu::Action::LoadPage);
    hover_entity(&mut app, load_page, InheritedVisibility::VISIBLE);
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(
        hover_background(&app, load_page),
        crate::menu::HOVER_BACKGROUND
    );

    let save_page = menu_button(&mut app, crate::menu::Action::SavePage);
    hover_entity(&mut app, save_page, InheritedVisibility::HIDDEN);
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(
        hover_background(&app, save_page),
        crate::menu::BUTTON_BACKGROUND
    );
}

/// Reads one button's current background colour.
fn hover_background(app: &App, entity: Entity) -> Color {
    app.world()
        .entity(entity)
        .get::<BackgroundColor>()
        .expect("background")
        .0
}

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

/// Returns the root menu visibility component.
fn menu_root_visibility(app: &mut App) -> Visibility {
    app.world_mut()
        .query_filtered::<&Visibility, With<crate::menu::layout::MenuRoot>>()
        .single(app.world())
        .copied()
        .expect("menu root")
}

#[test]
fn menu_saves_a_new_numbered_save_and_loads_it() {
    let (mut app, _directory, data) = ready_save_app();
    let saves = data.saves_directory();
    let saved = pose(&app);

    press_keys(
        &mut app,
        &[KeyCode::Escape, KeyCode::ArrowDown, KeyCode::Enter],
    );
    assert_eq!(menu_page(&app), Page::Save);
    press_key(&mut app, KeyCode::Enter);

    assert!(!app.world().resource::<StartMenu>().is_open());

    let entries = openfnv_save::SaveEntry::list(&saves).expect("saves");
    assert_eq!(entries.len(), 1);

    let header = entries[0].header.as_ref().expect("header");
    assert_eq!(header.save_number, 1);
    assert_eq!(header.location, "HostTest");

    let root = marked_entity::<crate::ui::toast::ToastRoot>(&mut app);
    assert_top_right_toast(&mut app, root, "Game saved: Save 1");

    walk_forward(&mut app, 30);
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
    assert_top_right_toast(&mut app, root, "Game loaded: Save 1");
}

#[test]
fn background_save_scan_populates_and_paginates_the_load_list() {
    let (mut app, _directory, data) = save_app();
    let saves = data.saves_directory();

    write_save_fixtures(&app, &saves, 20);
    app.update();
    press_key(&mut app, KeyCode::Escape);
    wait_for_save_count(&mut app, 20);
    press_keys(
        &mut app,
        &[KeyCode::ArrowDown, KeyCode::ArrowDown, KeyCode::Enter],
    );
    assert_eq!(menu_page(&app), Page::Load);

    let actions = app.world().resource::<StartMenu>().actions(0);
    assert_eq!(
        load_action_count(&actions),
        openfnv_ui::menu::StartMenu::rows_per_page()
    );
    assert!(actions.contains(&crate::menu::Action::NextPage));
    assert!(actions.contains(&crate::menu::Action::Back));
    assert_load_rows_bounded(&mut app);
    press_keys(
        &mut app,
        &[KeyCode::ArrowUp, KeyCode::ArrowUp, KeyCode::Enter],
    );

    let next_actions = app.world().resource::<StartMenu>().actions(0);
    assert!(next_actions.contains(&crate::menu::Action::PreviousPage));
    assert!(load_action_count(&next_actions) <= openfnv_ui::menu::StartMenu::rows_per_page());
}

/// Writes numbered fixture saves through the running session.
fn write_save_fixtures(app: &App, saves: &std::path::Path, count: u32) {
    std::fs::create_dir_all(saves).expect("saves dir");

    let session = app
        .world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session");

    for index in 1..=count {
        session
            .save_numbered(saves.join(format!("slot-{index}.ofsave")), index)
            .expect("save fixture");
    }
}

/// Advances frames until the background scanner supplies the expected entries.
fn wait_for_save_count(app: &mut App, expected: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);

    while app.world().resource::<StartMenu>().entries.len() < expected {
        assert!(std::time::Instant::now() < deadline, "save scan timed out");
        advance(app, 1.0 / 60.0);
    }
}

/// Counts load actions in one rendered menu action list.
fn load_action_count(actions: &[crate::menu::Action]) -> usize {
    actions
        .iter()
        .filter(|action| matches!(action, crate::menu::Action::LoadSave { .. }))
        .count()
}

/// Asserts the load-page entity tree contains only bounded row children.
fn assert_load_rows_bounded(app: &mut App) {
    let root = app
        .world_mut()
        .query::<(Entity, &crate::menu::layout::SaveListRoot)>()
        .iter(app.world())
        .find(|(_, root)| root.kind == crate::menu::layout::SaveListKind::Load)
        .map(|(entity, _)| entity)
        .expect("load list root");
    let rows = app
        .world()
        .get::<Children>(root)
        .map_or(0, |children| children.len());

    assert!(
        rows <= openfnv_ui::menu::StartMenu::rows_per_page() + 2,
        "{rows} rows"
    );
}

mod settings;

/// Builds an interior Doc Mitchell cell and a deferred startup world for menu tests.
fn pending_doc_world() -> PendingWorld {
    let cell_id = FormId::from_raw(0x0010_3df9);
    let mut world = World::new();
    let form = world
        .add_form(cell_id, RecordKind::Cell, 0)
        .expect("cell form");
    world
        .add_cell(form, CellData::default(), None)
        .expect("interior cell");

    let library = openfnv_formats_esm::PluginLibrary::open(std::iter::empty::<&str>())
        .expect("empty plugin library");
    let loaded = openfnv_loader::DeferredLoad::builder()
        .library(library)
        .world(&mut world)
        .build()
        .expect("deferred cells");

    let startup = openfnv_game::StartupWorld::builder()
        .world(world)
        .cells(loaded.cells)
        .plugins(Vec::new())
        .build();

    PendingWorld::new(startup)
}

#[test]
fn title_menu_new_game_starts_the_doc_mitchell_house_session() {
    let mut app = App::new();
    app.init_resource::<Time>();
    app.add_plugins(OpenFnvSessionPlugin);
    app.insert_resource(pending_doc_world());

    let directory = tempfile::tempdir().expect("temp dir");
    app.insert_resource(data_resource(&directory));
    app.update();

    assert!(app.world().resource::<StartMenu>().is_open());
    assert_eq!(menu_page(&app), Page::Title);

    press_key(&mut app, KeyCode::Enter);
    assert_eq!(menu_page(&app), Page::ConfirmNewGame);

    press_keys(&mut app, &[KeyCode::ArrowUp, KeyCode::Enter]);

    assert!(!app.world().resource::<StartMenu>().is_open());

    let session = app
        .world()
        .resource::<SessionHost>()
        .session
        .as_ref()
        .expect("session started from New Game");
    let pose = session.pose().expect("pose");
    assert_eq!(pose.cell, FormId::from_raw(0x0010_3df9));
}
