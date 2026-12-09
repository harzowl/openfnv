#![forbid(unsafe_code)]

//! Engine plugins: windowing, rendering, physics, and shared platform setup.

use std::path::PathBuf;

use bevy::prelude::*;

/// The game-data directory resolved at startup.
#[derive(Debug, Clone, Resource)]
pub struct DataDirectory(pub PathBuf);

/// Registers engine-level systems.
pub struct EnginePlugin;

impl Plugin for EnginePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, log_ready);
    }
}

fn log_ready(data_dir: Res<DataDirectory>) {
    info!(path = %data_dir.0.display(), "engine ready");
}
