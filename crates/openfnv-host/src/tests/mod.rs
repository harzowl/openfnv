//! Headless host tests.

use std::time::Duration;

use bevy::input::mouse::MouseButton;
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Global, Landscape, Named, RecordKind};
use openfnv_formats_esm::Signature;
use openfnv_game::Session;
use openfnv_world::World;

use crate::menu::{Page, StartMenu};
use crate::{DataDirectory, OpenFnvSessionPlugin, SessionHost, look_rotation, map_input};

pub(crate) fn flat_cell() -> (World, FormId) {
    let mut world = World::new();

    let space = world
        .add_form(FormId::from_raw(0x0000_0800), RecordKind::Worldspace, 0)
        .expect("worldspace");
    world
        .set_worldspace(space, openfnv_data::Worldspace::default())
        .expect("worldspace data");

    add_flat_globals(&mut world);

    let id = FormId::from_raw(0x0000_0abc);

    let form = world.add_form(id, RecordKind::Cell, 0).expect("form");

    world
        .add_cell(
            form,
            CellData {
                named: Named {
                    editor_id: Some("HostTest".to_string()),
                    name: None,
                    flags: 0,
                },
                grid: Some(CellGrid { x: 3, y: 4 }),
                ..CellData::default()
            },
            Some(space),
        )
        .expect("cell");

    let cell = world.cell_by_id(id).expect("cell");

    let landscape = flat_landscape();
    world.set_landscape(cell, landscape).expect("landscape");

    (world, id)
}

/// Adds the time globals expected by tests using the flat cell.
fn add_flat_globals(world: &mut World) {
    for (raw, name, value) in [(0x38, "GameHour", 10.0), (0x39, "GameDaysPassed", 0.0)] {
        let global = world
            .add_form(FormId::from_raw(raw), RecordKind::Global, 0)
            .expect("global");
        world
            .set_global(
                global,
                Global {
                    data: openfnv_data::GlobalData {
                        editor_id: Some(name.to_string()),
                        value,
                    },
                    ..Global::default()
                },
            )
            .expect("global data");
    }
}

/// Decodes a flat synthetic landscape height grid.
pub(crate) fn flat_landscape() -> Landscape {
    let payload = vec![0u8; 1096];

    Landscape::decode([openfnv_data::RecordField::new(
        Signature::new(b'V', b'H', b'G', b'T'),
        payload.as_slice(),
    )])
    .expect("landscape")
}

pub(crate) fn test_session() -> Session {
    let (world, id) = flat_cell();

    Session::builder()
        .world(world)
        .cell_id(id)
        .cell_radius(2)
        .build()
        .expect("session")
}

pub(crate) fn session_for(world: World, cell_id: FormId, cell_radius: i32) -> Session {
    let session = Session::builder()
        .world(world)
        .cell_id(cell_id)
        .cell_radius(cell_radius)
        .build();

    session.expect("session")
}

pub(crate) fn app() -> App {
    app_with_session(test_session())
}

pub(crate) fn app_with_session(session: Session) -> App {
    let mut app = App::new();

    app.init_resource::<Time>();
    app.add_plugins(OpenFnvSessionPlugin);
    app.insert_resource(SessionHost::new(session));
    app.init_resource::<ButtonInput<KeyCode>>();

    app
}

pub(crate) fn settled_app() -> App {
    let mut app = app();

    for _ in 0..180 {
        advance(&mut app, 1.0 / 60.0);
    }

    app
}

pub(crate) fn pose(app: &App) -> openfnv_game::Pose {
    app.world().resource::<SessionHost>().pose().expect("pose")
}

pub(crate) fn advance(app: &mut App, seconds: f32) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(seconds));
    app.world_mut().run_schedule(Update);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
}

pub(crate) fn press_key(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    advance(app, 1.0 / 60.0);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(key);
}

pub(crate) fn press_keys(app: &mut App, keys: &[KeyCode]) {
    for key in keys {
        press_key(app, *key);
    }
}

/// Holds W for the given frame count and releases it afterwards.
pub(crate) fn walk_forward(app: &mut App, frames: usize) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);

    for _ in 0..frames {
        advance(app, 1.0 / 60.0);
    }

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::KeyW);
}

/// Marks one UI control hovered with the supplied inherited visibility.
pub(crate) fn hover_entity(app: &mut App, entity: Entity, visibility: InheritedVisibility) {
    app.world_mut().entity_mut(entity).insert(visibility);
    app.world_mut()
        .entity_mut(entity)
        .get_mut::<RelativeCursorPosition>()
        .expect("cursor")
        .cursor_over = true;
}

/// Sends one synthetic left click and advances the update schedule.
pub(crate) fn click_left(app: &mut App) {
    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.reset(MouseButton::Left);
    mouse.press(MouseButton::Left);
    advance(app, 1.0 / 60.0);
}

/// Returns the single entity carrying the given marker component.
pub(crate) fn marked_entity<C: Component>(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<C>>()
        .single(app.world())
        .expect("marked entity")
}

/// Returns whether an entity is the given root or one of its descendants.
pub(crate) fn descends_from(app: &App, mut entity: Entity, root: Entity) -> bool {
    loop {
        if entity == root {
            return true;
        }

        let Some(parent) = app.world().entity(entity).get::<ChildOf>() else {
            return false;
        };
        entity = parent.0;
    }
}

/// Returns text contents of entities below a root.
pub(crate) fn texts_under(app: &mut App, root: Entity) -> Vec<String> {
    let texts = {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Text)>();

        query
            .iter(world)
            .map(|(entity, text)| (entity, text.0.clone()))
            .collect::<Vec<_>>()
    };

    texts
        .into_iter()
        .filter(|(entity, _)| descends_from(app, *entity, root))
        .map(|(_, text)| text)
        .collect()
}

/// Counts components on entities below a root.
pub(crate) fn component_count_under<C: Component>(app: &mut App, root: Entity) -> usize {
    let entities = {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<C>>();

        query.iter(world).collect::<Vec<_>>()
    };

    entities
        .into_iter()
        .filter(|entity| descends_from(app, *entity, root))
        .count()
}

pub(crate) fn linked_app() -> App {
    let mut app = app_with_session(test_session());
    app.insert_resource(crate::InGameSettings::from_sections(
        openfnv_settings::Settings::SECTIONS,
    ));
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();

    app
}

pub(crate) fn menu_page(app: &App) -> Page {
    app.world().resource::<StartMenu>().page()
}

pub(crate) fn windowed_app() -> (App, Entity, openfnv_game::Pose) {
    let mut app = app();
    let window = spawn_window(&mut app);

    advance(&mut app, 1.0 / 60.0);

    let start = pose(&app);

    (app, window, start)
}

pub(crate) fn save_app() -> (App, tempfile::TempDir, DataDirectory) {
    let mut app = settled_app();
    let directory = tempfile::tempdir().expect("temp dir");
    let data = data_resource(&directory);

    app.insert_resource(data.clone());

    (app, directory, data)
}

/// Saves the app with a temp data directory after Startup has spawned UI roots.
pub(crate) fn ready_save_app() -> (App, tempfile::TempDir, DataDirectory) {
    let (mut app, directory, data) = save_app();

    app.update();

    (app, directory, data)
}

pub(crate) fn cursor_state(app: &App, window: Entity) -> (bool, CursorGrabMode) {
    let cursor = app
        .world()
        .entity(window)
        .get::<CursorOptions>()
        .expect("cursor");

    (cursor.visible, cursor.grab_mode)
}

pub(crate) fn spawn_window(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            PrimaryWindow,
            CursorOptions {
                visible: false,
                grab_mode: CursorGrabMode::Locked,
                ..CursorOptions::default()
            },
        ))
        .id()
}

pub(crate) fn data_resource(directory: &tempfile::TempDir) -> DataDirectory {
    DataDirectory::new(directory.path().to_path_buf())
}

#[test]
fn maps_forward_right_and_jump() {
    let mut keys = ButtonInput::<KeyCode>::default();

    keys.press(KeyCode::KeyW);
    keys.press(KeyCode::KeyD);
    keys.press(KeyCode::Space);

    let input = map_input(&keys);

    assert_eq!(input.forward, 1.0);
    assert_eq!(input.right, 1.0);
    assert!(input.jump);

    keys.release(KeyCode::KeyW);
    keys.release(KeyCode::KeyD);
    keys.press(KeyCode::KeyS);
    keys.press(KeyCode::KeyA);

    let input = map_input(&keys);

    assert_eq!(input.forward, -1.0);
    assert_eq!(input.right, -1.0);

    keys.release(KeyCode::KeyS);
    keys.release(KeyCode::KeyA);
    keys.release(KeyCode::Space);
    keys.clear();

    assert_eq!(map_input(&keys), openfnv_game::Input::default());
}

#[test]
fn maps_mouse_motion_to_the_retail_look_delta() {
    let look = look_rotation(Vec2::new(100.0, -50.0));

    assert!((look.yaw + 0.2).abs() < 1e-6, "{look:?}");
    assert!((look.pitch - 0.1).abs() < 1e-6, "{look:?}");
    assert_eq!(look.roll, 0.0);

    let down = look_rotation(Vec2::new(0.0, 50.0));

    assert!((down.pitch + 0.1).abs() < 1e-6, "{down:?}");
}

#[test]
fn steps_the_session_and_consumes_the_jump() {
    let mut app = settled_app();

    let start = pose(&app);

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);

    for _ in 0..60 {
        advance(&mut app, 1.0 / 60.0);
    }

    let walked = pose(&app);

    assert!(
        (walked.transform.position.y - start.transform.position.y - 308.0).abs() < 15.0,
        "{walked:?} from {start:?}"
    );
    assert!(!app.world().resource::<SessionHost>().input.jump);
}

#[test]
fn debug_keys_toggle_debug_views_without_touching_save_files() {
    let mut app = settled_app();

    let directory = tempfile::tempdir().expect("temp dir");

    let path = directory.path().to_path_buf();
    app.insert_resource(DataDirectory::new(path.clone()));

    let saved = pose(&app);
    let unchanged = |app: &App| pose(app) == saved && !path.join("saves").exists();
    let debug_view = |app: &App| {
        let ui = app.world().resource::<crate::debug::DebugUi>();

        (ui.overlay_visible(), ui.panel_visible())
    };

    assert_eq!(debug_view(&app), (false, false));

    press_key(&mut app, KeyCode::F3);
    assert_eq!(debug_view(&app), (true, false));

    press_key(&mut app, KeyCode::F3);
    assert_eq!(debug_view(&app), (false, false));

    press_key(&mut app, KeyCode::F4);
    assert_eq!(debug_view(&app), (false, true));
    assert!(unchanged(&app));

    press_key(&mut app, KeyCode::F4);
    assert_eq!(debug_view(&app), (false, false));
    assert!(unchanged(&app));
}

#[test]
fn prepares_collision_off_thread() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };

    let Some(data_dir) = path.parent().map(std::path::Path::to_path_buf) else {
        return;
    };

    let set = openfnv_formats_esm::PluginSet::open([path]).expect("open FalloutNV.esm");

    let mut world = openfnv_world::World::default();
    openfnv_loader::LoadStats::load_set(&set, &mut world).expect("load plugin set");

    let assets = openfnv_assets::AssetSource::open(data_dir).expect("game archives");

    let mut service = crate::collision_service::CollisionService::builder()
        .assets(std::sync::Arc::new(assets))
        .world(std::sync::Arc::new(std::sync::RwLock::new(world)))
        .models(std::sync::Arc::new(openfnv_models::ModelCache::default()))
        .build()
        .expect("collision worker");

    let cell = openfnv_core::FormId::from_raw(0x000d_aebb);
    service.request(cell, 2);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);

    loop {
        if let Some(prepared) = service.poll() {
            assert_eq!(prepared.cell, cell);
            assert_eq!(prepared.radius(), 2);
            assert_eq!(prepared.generation(), service.generation());

            let physics = prepared.into_result().expect("prepared physics");
            assert!(physics.body_count() > 0, "empty physics world");

            return;
        }

        assert!(
            std::time::Instant::now() < deadline,
            "collision worker timed out"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

mod console;
mod debug;
mod menu;
mod opening;
mod save;
mod ui;
