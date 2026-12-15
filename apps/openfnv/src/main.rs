#![deny(unsafe_code)]

//! Boots the game: reads settings and FalloutNV.esm, then runs the Bevy host
//! on the Goodsprings cell.

use std::fmt;
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use openfnv::core::FormId;
use openfnv::host::{
    DataDirectory, GameAssets, InGameSettings, OpenFnvRenderPlugin, OpenFnvSessionPlugin,
    SessionHost,
};
use openfnv::render::RenderSettings;
use openfnv_settings::{ConfigError, Settings};

mod startup;
mod trace;

/// Startup cell; the boot path enters it directly instead of running a menu
/// or save-selection flow.
const GOODSPRINGS: u32 = 0x000d_aebb;

fn main() -> ExitCode {
    let settings = match load_settings() {
        Ok(settings) => settings,
        Err(error) => return fail(error),
    };
    let logging = match trace::init(&settings) {
        Ok(logging) => logging,
        Err(error) => return fail(error),
    };
    tracing::info!(target: "openfnv", "starting OpenFNV");

    let cell_radius = settings.graphics.cell_radius();
    let loaded = tracing::info_span!("startup")
        .in_scope(|| startup::open(&settings, FormId::from_raw(GOODSPRINGS), cell_radius));
    let (session, assets) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => {
            drop(logging);
            return fail(error);
        }
    };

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
    drop(logging);
    ExitCode::SUCCESS
}

/// Installs runtime and in-game settings resources from the loaded config.
fn install_settings(app: &mut App, settings: Settings) {
    app.insert_resource(RenderSettings::new(settings))
        .insert_resource(InGameSettings::from_sections(Settings::SECTIONS));
}

/// Loads settings or exits with help or a CLI parse error.
fn load_settings() -> Result<Settings, ConfigError> {
    match Settings::load() {
        Ok(settings) => Ok(settings),
        Err(ConfigError::Cli { source }) => source.exit(),
        Err(error) => Err(error),
    }
}

/// Prints one clean startup error and returns the configuration failure code.
fn fail(error: impl fmt::Display) -> ExitCode {
    eprintln!("error: {error}");
    ExitCode::from(2)
}
