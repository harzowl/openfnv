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

    for (raw, name, value) in [(0x38, "GameHour", 10.0), (0x39, "GameDaysPassed", 0.0)] {
        let global = world
            .add_form(FormId::from_raw(raw), RecordKind::Global, 0)
            .expect("global");
        world
            .set_global(
                global,
                Global {
                    editor_id: Some(name.to_string()),
                    value,
                },
            )
            .expect("global data");
    }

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

    let payload = vec![0u8; 1096];

    let landscape =
        Landscape::decode([(Signature::new(*b"VHGT"), payload.as_slice())]).expect("landscape");

    world.set_landscape(cell, landscape).expect("landscape");

    (world, id)
}

pub(crate) fn test_session() -> Session {
    let (world, id) = flat_cell();

    Session::new(world, id, 2).expect("session")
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
fn debug_keys_do_not_save_or_open_debug_views() {
    let mut app = settled_app();

    let directory = tempfile::tempdir().expect("temp dir");

    let path = directory.path().to_path_buf();
    app.insert_resource(DataDirectory::new(path.clone()));

    let saved = pose(&app);

    for key in [
        KeyCode::F3,
        KeyCode::F4,
        KeyCode::F5,
        KeyCode::F9,
        KeyCode::F12,
    ] {
        press_key(&mut app, key);
    }

    assert_eq!(pose(&app), saved);
    assert!(!path.join("saves").exists());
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
    openfnv_loader::Loader::load_set(&set, &mut world).expect("load plugin set");

    let assets = openfnv_assets::AssetSource::open(data_dir).expect("game archives");

    let mut service = crate::collision_service::CollisionService::new(
        std::sync::Arc::new(assets),
        std::sync::Arc::new(std::sync::RwLock::new(world)),
        std::sync::Arc::new(openfnv_models::ModelCache::default()),
    )
    .expect("collision worker");

    let cell = openfnv_core::FormId::from_raw(0x000d_aebb);
    service.request(cell, 2);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);

    loop {
        if let Some(prepared) = service.poll() {
            assert_eq!(prepared.cell, cell);
            assert_eq!(prepared.radius, 2);
            assert_eq!(prepared.generation, service.generation());

            let physics = prepared.result.expect("prepared physics");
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
mod console_commands;
mod console_features;
mod menu;
mod reticle;
mod settings;
