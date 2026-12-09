use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use bevy::app::AppExit;
use tracing::info;

use crate::bootstrap;
use crate::config::{ConfigSource, RuntimeConfig};

/// Checks the resolved directories and prints what it found.
pub fn doctor(config: RuntimeConfig) -> Result<ExitCode> {
    println!(
        "data dir: {} ({})",
        config.data_dir.display(),
        source_name(config.data_source)
    );
    println!(
        "game data dir: {} ({})",
        config.game_data_dir.display(),
        source_name(config.game_data_source)
    );

    if !config.game_data_dir.is_dir() {
        eprintln!("not a directory: {}", config.game_data_dir.display());
        return Ok(ExitCode::FAILURE);
    }

    let plugins = count_plugins(&config.game_data_dir)?;
    println!("plugins: {plugins}");

    Ok(ExitCode::SUCCESS)
}

/// Builds the windowed app and runs it until the window closes.
pub fn run(config: RuntimeConfig) -> Result<ExitCode> {
    info!(
        data = %config.data_dir.display(),
        game_data = %config.game_data_dir.display(),
        game_data_source = source_name(config.game_data_source),
        "starting"
    );

    let data = bootstrap::open(&config.game_data_dir)?;
    let mut app = bevy::app::App::new();
    app.add_plugins((
        openfnv_engine::EnginePlugin,
        openfnv_game::GamePlugin,
        crate::input::PlayerInputPlugin,
        openfnv_engine::RenderShellPlugin,
        openfnv_engine::PhysicsPlugin,
    ));
    app.insert_resource(openfnv_engine::OpenFnvDataDirectory {
        path: config.data_dir,
    })
    .insert_resource(openfnv_engine::GameDataDirectory {
        path: config.game_data_dir,
    })
    .insert_resource(openfnv_game::CellTarget {
        worldspace: config.target.worldspace,
        cell: config.target.cell,
    })
    .insert_resource(openfnv_game::PluginLoadOrder {
        order: Arc::clone(&data.load_order),
    })
    .insert_resource(openfnv_engine::AssetSourceResource {
        source: Arc::clone(&data.source),
    });

    Ok(exit_code(app.run()))
}

fn exit_code(exit: AppExit) -> ExitCode {
    match exit {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

fn count_plugins(dir: &Path) -> Result<usize> {
    let mut count = 0;

    for entry in std::fs::read_dir(dir).with_context(|| format!("read {}", dir.display()))? {
        let path = entry?.path();
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();

        if matches!(extension.to_ascii_lowercase().as_str(), "esm" | "esp") {
            count += 1;
        }
    }

    Ok(count)
}

const fn source_name(source: ConfigSource) -> &'static str {
    match source {
        ConfigSource::Flag => "flag",
        ConfigSource::Environment => "environment",
        ConfigSource::File => "config file",
        ConfigSource::Default => "default",
    }
}
