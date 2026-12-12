//! Initial world-load readiness.

use bevy::prelude::*;
use tracing::info;

use super::stream::CellRingState;

/// Tracks the initial world load.
#[derive(Debug, Default, Resource)]
pub struct WorldReady {
    /// The initial full-detail ring is loaded.
    pub ready: bool,
}

/// Runs before the initial target-cell load.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InitialLoad;

/// Marks the world ready once the initial full-detail ring is loaded.
///
/// Outer ring cells and LOD continue streaming after this point.
pub(super) fn mark_world_ready(state: Res<CellRingState>, mut ready: ResMut<WorldReady>) {
    if ready.ready || state.loaded.is_empty() {
        return;
    }

    ready.ready = true;
    info!("world ready");
}
