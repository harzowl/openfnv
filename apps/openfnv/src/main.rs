#![deny(unsafe_code)]

//! The OpenFNV game executable.

use std::path::PathBuf;

use bevy::app::AppExit;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use openfnv::assets::AssetSource;
use openfnv::core::FormId;
use openfnv::formats::esm::PluginSet;
use openfnv::game::Session;
use openfnv::host::{GameAssets, OpenFnvRenderPlugin, OpenFnvSessionPlugin, SessionHost};
use openfnv::loader::Loader;
use openfnv::world::World;

mod trace;

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

fn main() {
    let _logging = trace::init();
    tracing::info!(target: "openfnv", "starting OpenFNV");

    let (session, assets) = tracing::info_span!("startup").in_scope(|| {
        let data_dir = std::env::var_os("OPENFNV_GAME_DATA_DIR")
            .map(PathBuf::from)
            .expect("set OPENFNV_GAME_DATA_DIR to the Fallout New Vegas Data directory");
        let plugin = data_dir.join("FalloutNV.esm");
        let set = PluginSet::open([plugin]).expect("open FalloutNV.esm");
        let mut world = World::new();

        Loader::load_set(&set, &mut world).expect("load plugin set");

        let session =
            Session::new(world, FormId::from_raw(GOODSPRINGS)).expect("Goodsprings session");
        let assets = AssetSource::open(&data_dir).expect("game archives");

        (session, assets)
    });

    tracing::info!(cell = GOODSPRINGS, "session ready");

    let mut host = SessionHost::new(session);

    // TODO(#134): use the retail save location once saves land.
    host.save_path = Some(std::env::temp_dir().join("openfnv-debug.sav"));

    let mut app = App::new();

    app.insert_resource(ClearColor(Color::BLACK))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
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
                })
                // The app owns the subscriber and panic hook.
                .disable::<bevy::log::LogPlugin>(),
        )
        .add_plugins((OpenFnvSessionPlugin, OpenFnvRenderPlugin))
        .insert_resource(host)
        .insert_resource(GameAssets::new(assets))
        .add_systems(Update, close_on_escape);

    trace::add_frame_timer(&mut app);
    app.run();
}

/// Closes the window on Escape.
fn close_on_escape(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}
