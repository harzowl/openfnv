#![deny(unsafe_code)]

//! The OpenFNV game executable.

use std::path::PathBuf;

use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use openfnv::assets::AssetSource;
use openfnv::bevy::{GameAssets, OpenFnvRenderPlugin, OpenFnvSessionPlugin, SessionHost};
use openfnv::core::FormId;
use openfnv::formats::esm::PluginSet;
use openfnv::game::Session;
use openfnv::loader::Loader;
use openfnv::render::Sky;
use openfnv::world::World;

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

fn main() {
    let data_dir = std::env::var_os("OPENFNV_GAME_DATA_DIR")
        .map(PathBuf::from)
        .expect("set OPENFNV_GAME_DATA_DIR to the Fallout New Vegas Data directory");
    let plugin = data_dir.join("FalloutNV.esm");
    let set = PluginSet::open([plugin]).expect("open FalloutNV.esm");
    let mut world = World::new();

    Loader::load_set(&set, &mut world).expect("load plugin set");

    let mut session =
        Session::new(world, FormId::from_raw(GOODSPRINGS)).expect("Goodsprings session");
    let assets = AssetSource::open(&data_dir).expect("game archives");

    let radius = openfnv::world::DEFAULT_CELL_RADIUS;
    let colliders =
        openfnv::render::static_colliders_around(session.world(), session.cell(), radius, &assets);

    for collider in colliders {
        match collider {
            openfnv::render::StaticCollider::Hull { vertices } => {
                session.add_static_hull(&vertices);
            }
            openfnv::render::StaticCollider::Trimesh { vertices, indices } => {
                session.add_static_trimesh(&vertices, &indices);
            }
        }
    }

    let sky =
        Sky::for_cell(session.world(), session.cell(), session.game_hour()).unwrap_or_default();

    // TODO(#204): blend the sky with the game clock and weather transitions.
    let clear = Color::linear_rgb(sky.fog[0], sky.fog[1], sky.fog[2]);
    let mut host = SessionHost::new(session);

    // TODO(#134): use the retail save location once saves land.
    host.save_path = Some(std::env::temp_dir().join("openfnv-debug.sav"));

    App::new()
        .insert_resource(ClearColor(clear))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "OpenFNV".to_string(),
                ..Window::default()
            }),
            primary_cursor_options: Some(CursorOptions {
                visible: false,
                grab_mode: CursorGrabMode::Locked,
                ..CursorOptions::default()
            }),
            ..WindowPlugin::default()
        }))
        .add_plugins((OpenFnvSessionPlugin, OpenFnvRenderPlugin))
        .insert_resource(host)
        .insert_resource(GameAssets::new(assets))
        .add_systems(Update, close_on_escape)
        .run();
}

/// Closes the window on Escape.
fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
