//! Headless host tests.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use bevy::window::CursorGrabMode;
use bevy::window::CursorOptions;
use bevy::window::PresentMode;
use bevy::window::PrimaryWindow;
use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Landscape, Named, RecordKind};
use openfnv_formats_esm::Signature;
use openfnv_game::Session;
use openfnv_world::World;

use crate::DataDirectory;
use crate::debug::{DebugUi, format_clock, readout};
use crate::debug_panel::{fraction_from_speed, present_mode, speed_from_fraction};
use crate::screenshot::screenshot_path;
use crate::toast::{ToastLifetime, Toasts};
use crate::{OpenFnvSessionPlugin, SessionHost, look_rotation, map_input};

fn flat_cell() -> (World, FormId) {
    let mut world = World::new();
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
                lighting: None,
            },
            None,
        )
        .expect("cell");

    let cell = world.cell_by_id(id).expect("cell");
    let payload = vec![0u8; 1096];

    let landscape =
        Landscape::decode([(Signature::new(*b"VHGT"), payload.as_slice())]).expect("landscape");

    world.set_landscape(cell, landscape).expect("landscape");

    (world, id)
}

fn app() -> App {
    let (world, id) = flat_cell();
    let session = Session::new(world, id).expect("session");
    let mut app = App::new();

    app.init_resource::<Time>();
    app.add_plugins(OpenFnvSessionPlugin);
    app.insert_resource(SessionHost::new(session));

    app
}

fn settled_app() -> App {
    let mut app = app();

    for _ in 0..180 {
        advance(&mut app, 1.0 / 60.0);
    }

    app
}

fn pose(app: &App) -> openfnv_game::Pose {
    app.world().resource::<SessionHost>().pose().expect("pose")
}

fn advance(app: &mut App, seconds: f32) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(seconds));
    app.world_mut().run_schedule(Update);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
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
fn saves_and_loads_with_the_debug_keys() {
    let mut app = settled_app();
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("debug.sav");

    app.world_mut().resource_mut::<SessionHost>().save_path = Some(path.clone());

    let saved = pose(&app);

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::F5);
    advance(&mut app, 1.0 / 60.0);

    assert!(path.is_file());

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);

    for _ in 0..30 {
        advance(&mut app, 1.0 / 60.0);
    }

    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();

        keys.release(KeyCode::KeyW);
        keys.press(KeyCode::F9);
    }

    advance(&mut app, 1.0 / 60.0);

    let restored = pose(&app);

    assert!((restored.transform.position.y - saved.transform.position.y).abs() < 1e-3);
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
        std::sync::Arc::new(world),
    );
    let cell = openfnv_core::FormId::from_raw(0x000d_aebb);
    service.request(cell);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);

    loop {
        if let Some(prepared) = service.poll() {
            assert_eq!(prepared.cell, cell);
            assert_eq!(prepared.generation, service.generation());

            let physics = prepared.physics.expect("prepared physics");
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

#[test]
fn f3_and_f4_toggle_debug_views_and_cursor() {
    let mut app = app();
    let window = app
        .world_mut()
        .spawn((
            PrimaryWindow,
            CursorOptions {
                visible: false,
                grab_mode: CursorGrabMode::Locked,
                ..CursorOptions::default()
            },
        ))
        .id();

    press_key(&mut app, KeyCode::F3);
    assert!(app.world().resource::<DebugUi>().overlay_visible);

    press_key(&mut app, KeyCode::F3);
    assert!(!app.world().resource::<DebugUi>().overlay_visible);

    press_key(&mut app, KeyCode::F4);
    assert!(app.world().resource::<DebugUi>().panel_visible);
    assert_eq!(cursor_state(&app, window), (true, CursorGrabMode::None));

    press_key(&mut app, KeyCode::F4);
    assert!(!app.world().resource::<DebugUi>().panel_visible);
    assert_eq!(cursor_state(&app, window), (false, CursorGrabMode::Locked));
}

fn cursor_state(app: &App, window: Entity) -> (bool, CursorGrabMode) {
    let cursor = app
        .world()
        .entity(window)
        .get::<CursorOptions>()
        .expect("cursor");

    (cursor.visible, cursor.grab_mode)
}

#[test]
fn slider_range_maps_between_speed_limits() {
    assert_eq!(speed_from_fraction(0.0), 50.0);
    assert_eq!(speed_from_fraction(1.0), 1000.0);
    assert_eq!(speed_from_fraction(2.0), 1000.0);
    assert_eq!(fraction_from_speed(50.0), 0.0);
    assert_eq!(fraction_from_speed(1000.0), 1.0);
    assert_eq!(fraction_from_speed(2000.0), 1.0);
    assert!((speed_from_fraction(0.5) - 525.0).abs() < 1e-6);
}

fn press_key(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    advance(app, 1.0 / 60.0);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset(key);
}

#[test]
fn screenshot_paths_live_under_the_data_directory() {
    let data = DataDirectory::new(PathBuf::from("/data/openfnv"));
    let directory = data.screenshot_directory();

    assert_eq!(data.path(), Path::new("/data/openfnv"));
    assert_eq!(directory, Path::new("/data/openfnv/screenshots"));
    assert_eq!(
        screenshot_path(&directory, 123, 4),
        Path::new("/data/openfnv/screenshots/OpenFNV-123-4.png")
    );
}

#[test]
fn vsync_starts_on_and_maps_to_present_modes() {
    assert!(DebugUi::default().vsync);
    assert_eq!(DebugUi::default().active_tab, crate::debug::DebugTab::Debug);
    assert_eq!(present_mode(true), PresentMode::AutoVsync);
    assert_eq!(present_mode(false), PresentMode::AutoNoVsync);
}

#[test]
fn toasts_spawn_and_expire() {
    let mut app = app();
    app.world_mut().run_schedule(Startup);
    app.world_mut()
        .resource_mut::<Toasts>()
        .push("Screenshot saved");

    advance(&mut app, 1.0 / 60.0);

    let count = app
        .world_mut()
        .query::<&ToastLifetime>()
        .iter(app.world())
        .count();
    assert_eq!(count, 1);

    advance(&mut app, 4.0);

    let count = app
        .world_mut()
        .query::<&ToastLifetime>()
        .iter(app.world())
        .count();
    assert_eq!(count, 0);
}

#[test]
fn formats_the_overlay_clock_as_hours_and_minutes() {
    assert_eq!(format_clock(10.0), "10:00");
    assert_eq!(format_clock(18.5), "18:30");
    assert_eq!(format_clock(24.0), "00:00");
    assert_eq!(format_clock(23.999), "23:59");
}

#[test]
fn overlay_readout_lists_place_and_weather_lines() {
    let app = app();
    let host = app.world().resource::<SessionHost>();
    let text = readout(Some(host), 60.0);

    assert!(text.contains("cell 00000abc HostTest"), "{text}");
    assert!(text.contains("\nregion --\n"), "{text}");
    assert!(text.contains("\nweather --\n"), "{text}");
    assert!(text.contains("\ntime 10:00\n"), "{text}");
}
