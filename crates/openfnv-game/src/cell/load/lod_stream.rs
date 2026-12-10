//! LOD refresh when the player crosses a cell boundary.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::prelude::*;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::stream::{CellRingState, find_ring_cell};
use super::{AssetWorld, CellInput, CellOutput, LoadSources, lod};
use crate::Player;

/// Resolves the load order, asset source and target worldspace once.
pub(super) fn sources_for<'a>(
    input: &'a CellInput<'_>,
) -> Option<(LoadSources<'a>, Option<Worldspace>, &'a EsmPlugin)> {
    let order = input.order.as_deref()?;
    let source = input.source.as_deref()?;
    let plugin = order.order.plugins().first()?;
    let sources = LoadSources::new(plugin, &order.order, source.source.as_ref());
    let worldspace = query::find_worldspace(plugin, &input.target).ok().flatten();

    Some((sources, worldspace, plugin))
}

/// Rebuilds the LOD layer when the player crosses into a new cell.
pub(super) fn refresh(
    mut commands: Commands,
    input: CellInput,
    mut meshes: ResMut<Assets<Mesh>>,
    mut state: ResMut<CellRingState>,
    mut pending: ResMut<lod::LodPending>,
    mut chunks: Query<(Entity, &mut lod::LodChunk)>,
    players: Query<&Player>,
) {
    let Some(center) = player_center(&state, &players) else {
        return;
    };

    if state.lod_center == Some(center) {
        return;
    }

    let Some((cell_sources, world, base_plugin)) = sources_for(&input) else {
        return;
    };
    let Some(cell) = find_ring_cell(base_plugin, world.as_ref(), state.cells.as_deref(), center)
    else {
        return;
    };
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };

    let desired = lod::requests_at(cell_sources.source, world.as_ref(), coord, &mut pending);
    let index: BTreeMap<String, usize> = desired
        .iter()
        .enumerate()
        .map(|(position, request)| (request.path.clone(), position))
        .collect();
    let mut present = vec![false; desired.len()];

    sync_chunks(
        &mut commands,
        &mut meshes,
        &desired,
        &index,
        &mut present,
        &mut chunks,
    );

    pending.requests = desired
        .into_iter()
        .zip(present)
        .filter(|(_, present)| !present)
        .map(|(request, _)| request)
        .collect();
    state.lod_center = Some(center);
}

/// Returns the player's cell when the ring is exterior.
fn player_center(state: &CellRingState, players: &Query<&Player>) -> Option<CellCoord> {
    if state.space.is_some_and(CellSpace::is_interior) {
        return None;
    }

    let player = players.single().ok()?;

    Some(CellCoord::from_world(player.position))
}

/// Keeps stable chunks and rebuilds only those whose cell mask changed.
fn sync_chunks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    desired: &[lod::LodRequest],
    index: &BTreeMap<String, usize>,
    present: &mut [bool],
    chunks: &mut Query<(Entity, &mut lod::LodChunk)>,
) {
    for (entity, mut chunk) in chunks.iter_mut() {
        let Some(&position) = index.get(&chunk.path) else {
            commands.entity(entity).despawn();
            continue;
        };
        let request = &desired[position];
        present[position] = true;

        if chunk.kind != request.filter.kind()
            || chunk.base != request.filter.base()
            || chunk.level != request.filter.level()
        {
            commands.entity(entity).despawn();
            present[position] = false;
            continue;
        }

        let loaded = request.filter.loaded();
        let old = chunk.loaded;

        if old != loaded && (chunk.overlaps(old) || chunk.overlaps(loaded)) {
            lod::rebuild_chunk(commands, entity, &chunk, loaded, meshes);
            chunk.loaded = loaded;
        }
    }
}

/// Spawns queued LOD chunks under a small per-frame budget.
pub(super) fn pump(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut pending: ResMut<lod::LodPending>,
) {
    if pending.is_empty() {
        return;
    }

    let Some((sources, _, _)) = sources_for(&input) else {
        return;
    };

    lod::spawn_next(
        &mut commands,
        sources.source,
        &mut output,
        &mut assets,
        &mut pending,
        Duration::from_millis(4),
    );
}
