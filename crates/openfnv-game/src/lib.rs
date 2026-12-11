#![deny(unsafe_code)]

//! Game rules: player state, cells, and the systems that run them.

use bevy::prelude::*;

mod actors;
mod aid;
mod camera;
mod cell;
mod combat;
mod containers;
mod doors;
mod highlight;
mod interaction;
mod inventory;
mod leveled;
mod map;
mod movement;
mod pickup;
mod player;
mod raycast;

pub(crate) use actors::ActorAnchor;
pub use actors::{ActorSnapshot, PendingActorStates};
pub use aid::{ActiveAidEffect, ActiveAidEffects};
pub use camera::{LookIntent, PlayerSet};
pub use cell::{
    CellCoord, CellLoaderPlugin, CellReloadRequest, CellRingSettings, CellSpace, CellTarget,
    CurrentCell, DEFAULT_CELL, DEFAULT_RADIUS, DEFAULT_WORLDSPACE, ItemInfo, MAX_RADIUS,
    PluginLoadOrder, item_info,
};
pub use combat::{CombatPlugin, HostileActor, PlayerAmmo};
pub use containers::{
    ContainerEntity, ContainerPlugin, ContainerResetState, DebugResetSettings, DetachedContainer,
    InventoryItem, InventoryKind, PlayerInventory, WeaponState,
};
pub use inventory::{Equipment, InventoryPlugin, PlayerHealth};
pub use map::{MapMarkerAnchor, MapPlugin, MapSnapshot, MapState, SeenSnapshot};
pub use movement::{MoveIntent, MovementConfig};
pub use pickup::{PickedUpItems, WorldItem};
pub use player::{Player, PlayerLevel, PlayerPlugin, PlayerSpawn};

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
