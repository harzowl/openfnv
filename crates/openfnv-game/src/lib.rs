#![deny(unsafe_code)]

//! Game rules: player state, cells, and the systems that run them.

use bevy::prelude::*;

mod camera;
mod movement;
mod player;

pub use camera::{LookIntent, PlayerSet};
pub use movement::{MoveIntent, MovementConfig};
pub use player::{Player, PlayerPlugin, PlayerSpawn};

/// Registers game-level systems.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PlayerPlugin)
            .add_systems(Startup, log_ready);
    }
}

fn log_ready() {
    info!("game ready");
}
