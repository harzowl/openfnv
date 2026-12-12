//! Transition target cell loading.

use bevy::prelude::*;
use openfnv_formats::esm::Worldspace;

use super::super::cell::{PendingCell, PersistentRefs};
use super::super::stream::{self, CellRingState};
use super::super::{AssetWorld, CellOutput, LoadSources, ring};
use crate::cell::query;

/// Loads the destination cell and queues the rest of the ring.
///
/// The target cell is synchronous so the player has terrain and collision on
/// arrival. Every other cell streams through the normal nearest-first pump.
pub(super) fn load_transition_ring(
    target: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    state: &mut CellRingState,
) {
    let index = state.cells.clone();
    let Some(target_coord) = target.space.coord() else {
        return;
    };
    let persistent_root = stream::persistent_root(commands, state);
    super::super::load_world_persistent(
        commands,
        output,
        assets,
        sources,
        worldspace,
        state,
        target_coord,
    );

    let persistent = PersistentRefs {
        root: persistent_root,
        seen: &mut state.persistent,
    };
    let (_, _, loaded) = super::super::load_cell(
        commands, sources, target, worldspace, output, assets, persistent,
    );
    commands.entity(loaded.root).insert(Visibility::Inherited);
    state.loaded.insert(target_coord, loaded);

    for coord in ring::coords(target_coord, state.radius) {
        if coord == target_coord {
            continue;
        }

        let Some(neighbour) =
            stream::find_ring_cell(sources.plugin, worldspace, index.as_deref(), coord)
        else {
            continue;
        };

        state
            .pending
            .insert(coord, PendingCell::Waiting { cell: neighbour });
    }

    state.center = Some(target_coord);
}
