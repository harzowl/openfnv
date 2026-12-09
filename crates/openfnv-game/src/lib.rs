#![forbid(unsafe_code)]

//! Game rules: player state, cells, and the systems that run them.

use bevy::prelude::*;

/// Registers game-level systems.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, log_ready);
    }
}

fn log_ready() {
    info!("game ready");
}
