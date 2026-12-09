use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::{Context, Result};
use bevy::app::AppExit;
use tracing::info;

use crate::bootstrap;
use crate::config::{self, ConfigSource};

/// Checks the resolved data directory and prints what it found.
pub fn doctor(flag: Option<PathBuf>) -> Result<ExitCode> {
    let config = config::resolve(flag)?;

    println!(
        "data dir: {} ({})",
        config.data_dir.display(),
        source_name(config.source)
    );

    if !config.data_dir.is_dir() {
        eprintln!("not a directory: {}", config.data_dir.display());
        return Ok(ExitCode::FAILURE);
    }

    let plugins = count_plugins(&config.data_dir)?;
    println!("plugins: {plugins}");

    Ok(ExitCode::SUCCESS)
}

/// Builds the windowed app and runs it until the window closes.
pub fn run(flag: Option<PathBuf>) -> Result<ExitCode> {
    let config = config::resolve(flag)?;
    info!(
        path = %config.data_dir.display(),
        source = source_name(config.source),
        "starting"
    );

    let data = bootstrap::open(&config.data_dir)?;
    let mut app = bevy::app::App::new();
    app.add_plugins((
        openfnv_engine::EnginePlugin,
        openfnv_game::GamePlugin,
        crate::input::PlayerInputPlugin,
        openfnv_engine::RenderShellPlugin,
        openfnv_engine::PhysicsPlugin,
    ));
    app.insert_resource(openfnv_engine::DataDirectory {
        path: config.data_dir,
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
