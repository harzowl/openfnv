#![deny(unsafe_code)]

//! The playable session: world, physics, character and the fixed step.
//!
//! The host supplies input and a frame delta. The session owns the step order
//! so a headless test and the Bevy app run the same loop.

mod error;
mod session;

#[cfg(test)]
mod tests;

pub use error::{Result, SessionError};
pub use openfnv_obscript::{
    ActiveActivator, InventoryStack, ScriptLocalsView, ScriptVariableKind, ScriptVariableValue,
    ShowVarsSnapshot,
};
pub use session::{Input, MouseMotion, Pose, Session, mouse_look};
pub use session::{
    TerrainAddStats, TerrainCellSnapshot, TerrainWindowSnapshot, add_window_terrain,
    add_window_terrain_snapshot, snapshot_window_terrain,
};
