//! Pending-cell pump.

use bevy::prelude::*;
use openfnv_formats::esm::Worldspace;

use super::super::cell::{PendingCell, SpawnState, SpawningCell, prepare_cell};
use super::super::fade::CellFade;
use super::super::prefetch::ModelPrefetch;
use super::super::{LoadSources, load_world_persistent};
use super::CellCoord;
use super::{
    CellRingState, LoadWorld, SPAWN_PER_FRAME, finish_pending_cell, nearest_pending,
    persistent_root,
};

pub(super) fn pump_pending(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&Worldspace>,
    world: &mut LoadWorld<'_>,
    prefetch: &ModelPrefetch,
) {
    let persistent_root = persistent_root(commands, state);
    let (mut finished, mut spawned) = (false, 0);

    while spawned < SPAWN_PER_FRAME {
        let Some(coord) = nearest_pending(state) else {
            break;
        };

        let Some(pending) = state.pending.remove(&coord) else {
            break;
        };

        if matches!(pending, PendingCell::Waiting { .. }) {
            spawned = SPAWN_PER_FRAME;
        }

        let mut cell = pending_cell(
            commands,
            sources,
            worldspace,
            persistent_root,
            world,
            coord,
            pending,
        );

        let mut spawn = SpawnState::new(
            sources,
            &mut world.output,
            &mut world.assets,
            &mut state.persistent,
        );
        let worked = cell.spawn_next_reference(commands, &mut spawn, Some(prefetch));
        spawned += usize::from(worked);

        if !advance(commands, state, coord, cell, worked, &mut finished) {
            break;
        }
    }

    if finished && let Some(center) = state.center {
        load_world_persistent(
            commands,
            &mut world.output,
            &mut world.assets,
            sources,
            worldspace,
            state,
            center,
        );
    }
}

/// Starts or resumes one pending cell.
fn pending_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    worldspace: Option<&Worldspace>,
    persistent_root: Entity,
    world: &mut LoadWorld<'_>,
    coord: CellCoord,
    pending: PendingCell,
) -> SpawningCell {
    match pending {
        PendingCell::Waiting { cell } => {
            let (_, cell) = prepare_cell(
                commands,
                sources,
                &cell,
                worldspace,
                persistent_root,
                &mut world.output,
                &mut world.assets,
            );
            commands.entity(cell.root).insert(CellFade::entering(coord));

            cell
        }
        PendingCell::Spawning { cell } => cell,
    }
}

/// Publishes a finished cell or keeps a partial cell queued.
fn advance(
    commands: &mut Commands,
    state: &mut CellRingState,
    coord: CellCoord,
    cell: SpawningCell,
    worked: bool,
    finished: &mut bool,
) -> bool {
    if cell.done() {
        finish_pending_cell(commands, state, coord, cell);
        *finished = true;
        true
    } else {
        state.pending.insert(coord, PendingCell::Spawning { cell });
        worked
    }
}
