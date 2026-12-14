//! Headless host tests.

use std::time::Duration;

use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, CellGrid, Landscape, Named, RecordKind};
use openfnv_formats_esm::Signature;
use openfnv_game::Session;
use openfnv_world::World;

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
