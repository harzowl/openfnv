#![deny(unsafe_code)]

//! Game rules: player state, cells, and the systems that run them.

use bevy::prelude::*;

mod camera;
mod cell;
mod combat;
mod containers;
mod doors;
mod inventory;
mod map;
mod movement;
mod player;
mod raycast;

pub use camera::{LookIntent, PlayerSet};
pub use cell::{
    CellCoord, CellLoaderPlugin, CellRingSettings, CellSpace, CellTarget, DEFAULT_CELL,
    DEFAULT_RADIUS, DEFAULT_WORLDSPACE, MAX_RADIUS, PluginLoadOrder,
};
pub use combat::CombatPlugin;
pub use containers::{
    ContainerEntity, ContainerPlugin, DebugResetSettings, InventoryItem, PlayerInventory,
};
pub use inventory::{Equipment, InventoryPlugin, PlayerHealth};
pub use map::{MapMarkerAnchor, MapPlugin, MapState};
pub use movement::{MoveIntent, MovementConfig};
pub use player::{Player, PlayerPlugin, PlayerSpawn};

/// Registers game-level systems.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            PlayerPlugin,
            CellLoaderPlugin,
            ContainerPlugin,
            MapPlugin,
            InventoryPlugin,
            CombatPlugin,
        ))
        .add_systems(Startup, log_ready);
    }
}

fn log_ready() {
    info!("game ready");
}
