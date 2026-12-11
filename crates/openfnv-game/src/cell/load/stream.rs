//! Moving the bounded cell ring with the player.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};
use tracing::{info, warn};

use super::super::CurrentCell;
use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::cell::{PendingCell, SpawningCell, prepare_cell};
use super::fade::{CellFade, CellLeaving};
use super::loaded::LoadedCell;
use super::lod_stream::sources_for;
use super::overlay::update_overlay;
use super::ring;
use super::ring::ring_distance;
use super::{AssetWorld, CellInput, CellOutput, LoadSources};
use crate::Player;

/// Main-thread time allowed for incremental cell spawning per frame.
const SPAWN_BUDGET: Duration = Duration::from_millis(6);

pub(super) use super::state::CellRingState;

/// Returns the persistent-reference root, creating it on first use.
pub(super) fn persistent_root(commands: &mut Commands, state: &mut CellRingState) -> Entity {
    if let Some(root) = state.persistent_root {
        return root;
    }

    let root = commands
        .spawn((Transform::default(), Visibility::Inherited))
        .id();
    state.persistent_root = Some(root);

    root
}

/// One ring update's add/remove counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RingDelta {
    /// Cells queued for loading.
    queued: usize,

    /// Cells removed.
    unloaded: usize,

    /// Cells still queued or partially loaded.
    pending: usize,

    /// Cells loaded or pending.
    cells: usize,
}

/// Looks up one ring cell, logging a failed lookup.
pub(super) fn find_ring_cell(
    plugin: &EsmPlugin,
    worldspace: Option<&Worldspace>,
    index: Option<&query::CellIndex>,
    coord: CellCoord,
) -> Option<query::LocatedCell> {
    if let Some(cell) = index.and_then(|index| index.find(coord)) {
        return Some(cell);
    }

    match query::find_cell_at(plugin, worldspace, coord) {
        Ok(cell) => cell,
        Err(error) => {
            warn!(x = coord.x, y = coord.y, %error, "cell lookup failed in the ring");

            None
        }
    }
}

/// Moves the ring and advances any pending cell loads.
pub(super) fn stream_cell_ring(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut state: ResMut<CellRingState>,
    mut overlay: Option<ResMut<CellOverlay>>,
    players: Query<&Player>,
) {
    if state.space.is_some_and(CellSpace::is_interior) {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };
    let center = CellCoord::from_world(player.position);
    let radius = input.ring.radius.clamp(ring::MIN_RADIUS, ring::MAX_RADIUS);
    let radius_changed = state.radius != radius;

    if radius_changed {
        state.radius = radius;
    }

    if state.center == Some(center) && state.pending.is_empty() && !radius_changed {
        return;
    }

    let Some((sources, worldspace, _)) = sources_for(&input) else {
        return;
    };

    if state.center != Some(center) || radius_changed {
        let index = state.cells.clone();
        stream_ring(
            &mut commands,
            &sources,
            &mut state,
            center,
            worldspace.as_ref(),
            index.as_deref(),
            &mut output,
        );
        set_current_exterior(&mut commands, center);
    }

    pump_if_pending(
        &mut output,
        &mut assets,
        &mut commands,
        &sources,
        &mut state,
        worldspace.as_ref(),
    );

    update_overlay(overlay.as_deref_mut(), &state, center);
}

/// Publishes the player's current exterior cell after a ring move.
fn set_current_exterior(commands: &mut Commands, coord: CellCoord) {
    commands.insert_resource(CurrentCell {
        space: Some(CellSpace::Exterior { coord }),
        form_id: None,
        editor_id: None,
    });
}

/// The cells a ring move adds and removes.
#[derive(Debug, Default, PartialEq, Eq)]
struct RingPlan {
    /// Cells that enter the ring, in coordinate order.
    entering: Vec<CellCoord>,

    /// Cells that leave the ring, in coordinate order.
    leaving: Vec<CellCoord>,
}

/// Plans a move from the loaded coordinates to a new centre.
///
/// Comparing coordinate sets rather than cell positions means crossing one
/// boundary requires loading and unloading exactly one row or column.
fn plan(loaded: impl IntoIterator<Item = CellCoord>, center: CellCoord, radius: i32) -> RingPlan {
    let wanted: BTreeSet<CellCoord> = ring::coords(center, radius).collect();
    let loaded: BTreeSet<CellCoord> = loaded.into_iter().collect();
    let entering = wanted.difference(&loaded).copied().collect();
    let leaving = loaded.difference(&wanted).copied().collect();

    RingPlan { entering, leaving }
}

/// Queues entering cells and removes leaving cells.
#[tracing::instrument(level = "debug", skip_all, fields(x = center.x, y = center.y))]
fn stream_ring(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    center: CellCoord,
    worldspace: Option<&Worldspace>,
    index: Option<&query::CellIndex>,
    output: &mut CellOutput,
) -> RingDelta {
    let occupied = state
        .loaded
        .keys()
        .chain(state.pending.keys())
        .copied()
        .collect::<Vec<_>>();
    let plan = plan(occupied, center, state.radius);
    let unloaded = unload_leaving(commands, output, state, plan.leaving);
    let queued = queue_entering(sources, state, worldspace, index, plan.entering);

    state.center = Some(center);

    let delta = RingDelta {
        queued,
        unloaded,
        pending: state.pending.len(),
        cells: state.loaded.len() + state.pending.len(),
    };
    log_ring_move(center, delta);

    delta
}

fn unload_leaving(
    commands: &mut Commands,
    output: &mut CellOutput,
    state: &mut CellRingState,
    leaving: Vec<CellCoord>,
) -> usize {
    let mut unloaded = 0;

    for coord in leaving {
        if let Some(cell) = state.loaded.remove(&coord) {
            state.drawn.remove(&coord);
            state.drawn_revision += 1;
            unload_cell(commands, output, &state.loaded, cell, Some(coord));
            unloaded += 1;
        }

        if let Some(cell) = state.pending.remove(&coord) {
            unload_pending(commands, output, &state.loaded, cell, Some(coord));
            unloaded += 1;
        }
    }

    unloaded
}

fn queue_entering(
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&Worldspace>,
    index: Option<&query::CellIndex>,
    entering: Vec<CellCoord>,
) -> usize {
    let mut queued = 0;

    for coord in entering {
        if state.loaded.contains_key(&coord) || state.pending.contains_key(&coord) {
            continue;
        }

        let Some(neighbour) = find_ring_cell(sources.plugin, worldspace, index, coord) else {
            continue;
        };

        state
            .pending
            .insert(coord, PendingCell::Waiting { cell: neighbour });
        queued += 1;
    }

    queued
}

/// Logs one ring move and its queue state.
fn log_ring_move(center: CellCoord, delta: RingDelta) {
    info!(
        x = center.x,
        y = center.y,
        queued = delta.queued,
        unloaded = delta.unloaded,
        pending = delta.pending,
        cells = delta.cells,
        "moved the cell ring"
    );
}

/// Advances queued cells when the ring has pending work.
fn pump_if_pending(
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&Worldspace>,
) {
    if !state.pending.is_empty() {
        pump_pending(commands, sources, state, worldspace, output, assets);
    }
}

fn pump_pending(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) {
    let persistent_root = persistent_root(commands, state);
    let started = Instant::now();
    let mut finished = false;

    while started.elapsed() < SPAWN_BUDGET {
        let Some(coord) = nearest_pending(state) else {
            break;
        };
        let Some(pending) = state.pending.remove(&coord) else {
            break;
        };
        let mut cell = match pending {
            PendingCell::Waiting { cell } => {
                let (_, cell) = prepare_cell(
                    commands,
                    sources,
                    &cell,
                    worldspace,
                    persistent_root,
                    output,
                    assets,
                );
                cell
            }
            PendingCell::Spawning { cell } => cell,
        };
        let worked =
            cell.spawn_next_reference(commands, sources, output, assets, &mut state.persistent);

        if cell.done() {
            finish_pending_cell(commands, state, coord, cell);
            finished = true;
        } else {
            state.pending.insert(coord, PendingCell::Spawning { cell });

            if !worked {
                break;
            }
        }
    }

    if finished && let Some(center) = state.center {
        super::load_world_persistent(commands, output, assets, sources, worldspace, state, center);
    }
}

/// Publishes a finished pending cell.
fn finish_pending_cell(
    commands: &mut Commands,
    state: &mut CellRingState,
    coord: CellCoord,
    cell: SpawningCell,
) {
    let (counts, loaded) = cell.finish();
    info!(
        x = coord.x,
        y = coord.y,
        static_references = counts.static_references,
        colliders = counts.colliders,
        "finished cell load"
    );
    commands
        .entity(loaded.root)
        .insert(CellFade::entering(coord));
    state.loaded.insert(coord, loaded);
    state.drawn_revision += 1;
}

/// Returns the queued cell nearest the ring centre.
fn nearest_pending(state: &CellRingState) -> Option<CellCoord> {
    let center = state.center?;

    state
        .pending
        .keys()
        .min_by_key(|coord| ring_distance(**coord, center))
        .copied()
}

/// Despawns a queued cell when it leaves before finishing.
pub(super) fn unload_pending(
    commands: &mut Commands,
    output: &mut CellOutput,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    pending: PendingCell,
    coord: Option<CellCoord>,
) {
    if let Some(cell) = pending.into_loaded() {
        unload_cell(commands, output, remaining, cell, coord);
    }
}

/// Despawns a cell's temporary entities, colliders, and unused textures.
pub(super) fn unload_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    cell: LoadedCell,
    coord: Option<CellCoord>,
) {
    output.physics.remove_colliders(&cell.colliders);

    for texture in &cell.textures {
        if !remaining
            .values()
            .any(|loaded| loaded.textures.contains(texture))
        {
            output.textures.remove(*texture);
        }
    }

    commands.entity(cell.root).insert(CellLeaving {
        coord,
        never_reset: cell.never_reset,
        terrain_materials: cell.terrain_materials,
        terrain_weights: cell.terrain_weights,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Default target cell used by the synthetic ring tests.
    fn target() -> CellCoord {
        CellCoord::new(-18, 0)
    }

    #[test]
    fn first_plan_fills_the_whole_ring() {
        let plan = plan([], target(), ring::DEFAULT_RADIUS);

        assert_eq!(plan.entering.len(), 49);
        assert!(plan.leaving.is_empty());
    }

    #[test]
    fn moving_one_cell_reloads_only_the_entering_edge() {
        let filled = plan([], target(), ring::DEFAULT_RADIUS).entering;
        let moved = plan(filled, CellCoord::new(-17, 0), ring::DEFAULT_RADIUS);

        assert_eq!(moved.leaving.len(), 7);
        assert!(moved.leaving.iter().all(|coord| coord.x == -21));
        assert_eq!(moved.entering.len(), 7);
        assert!(moved.entering.iter().all(|coord| coord.x == -14));
    }

    #[test]
    fn pending_distance_prefers_the_centre() {
        let center = target();
        let near = CellCoord::new(center.x + 1, center.y);
        let far = CellCoord::new(center.x + 2, center.y);

        assert!(ring_distance(center, center) < ring_distance(near, center));
        assert!(ring_distance(near, center) < ring_distance(far, center));
    }

    #[test]
    fn staying_in_the_same_cell_reloads_nothing() {
        let filled = plan([], target(), ring::DEFAULT_RADIUS).entering;
        let moved = plan(filled, target(), ring::DEFAULT_RADIUS);

        assert!(moved.entering.is_empty());
        assert!(moved.leaving.is_empty());
    }
}
