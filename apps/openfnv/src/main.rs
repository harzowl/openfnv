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
use openfnv::world::{CellHandle, World};

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// The fallback sky when no weather resolves.
// TODO(#201): replace the flat clear with the weather sky dome and clock.
const NEUTRAL_SKY: Color = Color::srgb(0.55, 0.68, 0.82);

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

    for collider in openfnv::render::static_colliders(session.world(), session.cell(), &assets) {
        match collider {
            openfnv::render::StaticCollider::Hull { vertices } => {
                session.add_static_hull(&vertices);
            }
            openfnv::render::StaticCollider::Trimesh { vertices, indices } => {
                session.add_static_trimesh(&vertices, &indices);
            }
        }
    }

    let sky = sky_color(session.world(), session.cell());
    let mut host = SessionHost::new(session);

    // TODO(#134): use the retail save location once saves land.
    host.save_path = Some(std::env::temp_dir().join("openfnv-debug.sav"));

    App::new()
        .insert_resource(ClearColor(sky))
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

/// Returns the active weather's day fog colour, or the fallback.
///
/// The retail renderer clears to the blended fog colour and draws the sky dome
/// over it, so this is the closest flat match until the dome lands.
fn sky_color(world: &World, cell: CellHandle) -> Color {
    let Some(weather) = active_weather(world, cell) else {
        return NEUTRAL_SKY;
    };
    let [red, green, blue, _] = weather.fog.day().to_array();

    Color::srgb(
        f32::from(red) / 255.0,
        f32::from(green) / 255.0,
        f32::from(blue) / 255.0,
    )
}

/// Returns the cell worldspace's first eligible weather.
// TODO(#201): pick with the retail weighted random and blend the transition.
fn active_weather(world: &World, cell: CellHandle) -> Option<&openfnv::data::Weather> {
    let worldspace = world.cell(cell)?.worldspace()?;
    let climate = world.worldspace_data(worldspace)?.climate?;

    world.active_weather(world.form(climate)?)
}
