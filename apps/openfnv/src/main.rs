#![deny(unsafe_code)]

//! Boots the game: reads settings and FalloutNV.esm, then runs the Bevy host
//! on the Goodsprings cell.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use openfnv::assets::AssetSource;
use openfnv::core::FormId;
use openfnv::formats::esm::PluginSet;
use openfnv::game::Session;
use openfnv::host::{
    DataDirectory, GameAssets, InGameSettings, OpenFnvRenderPlugin, OpenFnvSessionPlugin,
    SessionHost,
};
use openfnv::loader::Loader;
use openfnv::render::RenderSettings;
use openfnv::world::World;
use openfnv_settings::{ConfigError, Settings};

mod trace;

/// Startup cell; the boot path enters it directly instead of running a menu
/// or save-selection flow.
const GOODSPRINGS: u32 = 0x000d_aebb;

fn main() {
    let settings = load_settings();
    let _logging = trace::init(&settings);
    tracing::info!(target: "openfnv", "starting OpenFNV");

    let cell_radius = settings.graphics.cell_radius();

    let (session, assets) = tracing::info_span!("startup").in_scope(|| {
        let data_dir = settings.paths.game_data_dir.clone();
        let plugin = data_dir.join("FalloutNV.esm");
        let set = PluginSet::open([plugin]).expect("open FalloutNV.esm");
        let mut world = World::new();

        Loader::load_set(&set, &mut world).expect("load plugin set");

        let session = Session::new(world, FormId::from_raw(GOODSPRINGS), cell_radius)
            .expect("Goodsprings session");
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
        .insert_resource(DataDirectory::new(settings.paths.data_dir.clone()))
        .insert_resource(GameAssets::new(assets));

    install_settings(&mut app, settings);
    trace::add_frame_timer(&mut app);
    app.run();
}

/// Installs runtime and in-game settings resources from the loaded config.
fn install_settings(app: &mut App, settings: Settings) {
    app.insert_resource(RenderSettings::new(settings))
        .insert_resource(InGameSettings::from_sections(Settings::SECTIONS));
}

/// Loads settings or exits with help, a config error or a CLI error.
fn load_settings() -> Settings {
    match Settings::load() {
        Ok(settings) => settings,
        Err(ConfigError::Cli { source }) => source.exit(),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    }
}
