#![deny(unsafe_code)]

//! Boots the game: reads settings and FalloutNV.esm, then runs the Bevy host
//! on the Goodsprings cell.

use std::fmt;
use std::process::ExitCode;

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use openfnv::host::{
    DataDirectory, GameAssets, InGameSettings, OpenFnvRenderPlugin, OpenFnvSessionPlugin,
    PendingWorld, SessionHost,
};
use openfnv::render::RenderSettings;
use openfnv_settings::{ConfigError, Settings};
use repo_tools::config::Loaded;

mod startup;
mod trace;

fn main() -> ExitCode {
    let loaded = match load_settings() {
        Ok(loaded) => loaded,
        Err(error) => return fail(error),
    };
    let Loaded {
        values,
        guards,
        audit: _,
    } = loaded;
    let settings = values.settings;
    tracing::info!(target: "openfnv", "starting OpenFNV");

    let loaded_world =
        tracing::info_span!("startup").in_scope(|| startup::LoadedWorld::load(&settings));
    let world = match loaded_world {
        Ok(loaded) => loaded,
        Err(error) => {
            drop(guards);

            return fail(error);
        }
    };

    tracing::info!("world loaded; showing main menu");

    let host = SessionHost::default();

    let mut app = App::new();

    app.insert_resource(ClearColor(Color::BLACK))
        .add_plugins(
            DefaultPlugins
                .set(window_plugin())
                // The app owns the shared repo_tools subscriber and panic hook.
                .disable::<bevy::log::LogPlugin>(),
        )
        .add_plugins((OpenFnvSessionPlugin, OpenFnvRenderPlugin))
        .insert_resource(host)
        .insert_resource(PendingWorld::new(world.startup))
        .insert_resource(DataDirectory::new(settings.paths.data_dir.clone()))
        .insert_resource(GameAssets::new(world.assets));

    install_settings(&mut app, settings);
    trace::add_frame_timer(&mut app, guards.as_ref());
    app.run();
    drop(guards);

    ExitCode::SUCCESS
}

/// Builds the window presentation used by the game app.
fn window_plugin() -> WindowPlugin {
    WindowPlugin {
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
    }
}

/// Installs runtime and in-game settings resources from the loaded config.
fn install_settings(app: &mut App, settings: Settings) {
    app.insert_resource(RenderSettings::new(settings))
        .insert_resource(InGameSettings::from_sections(Settings::SECTIONS));
}

/// Loads settings and initializes shared trace support, or exits with clap's status.
fn load_settings() -> Result<Loaded<Settings>, ConfigError> {
    match Settings::builder()
        .trace_with(trace::SettingsTraceExt::trace_options)
        .load()
    {
        Ok(loaded) => Ok(loaded),
        Err(ConfigError::Cli { source }) => source.exit(),
        Err(error) => Err(error),
    }
}

/// Prints one clean startup error and returns the configuration failure code.
fn fail(error: impl fmt::Display) -> ExitCode {
    eprintln!("error: {error}");

    ExitCode::from(2)
}
