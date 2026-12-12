//! Moving the bounded cell ring with the player.

use std::collections::{BTreeSet, VecDeque};
use std::time::Duration;

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};
use tracing::{info, warn};

use super::super::CurrentCell;
use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::cell::{PendingCell, SpawningCell};
use super::fade::CellFade;
use super::loaded::LoadedCell;
use super::lod_stream::sources_for;
use super::overlay::update_overlay;
use super::prefetch::ModelPrefetch;
use super::ring;
use super::ring::ring_distance;
use super::{AssetWorld, CellInput, CellOutput, LoadSources, LoadWorld};
use crate::Player;

/// Main-thread time allowed for incremental cell spawning per frame.
const SPAWN_BUDGET: Duration = Duration::from_micros(500);

pub(super) use super::state::CellRingState;

/// Cells waiting to be released outside the transition frame.
#[derive(Resource, Default)]
pub(super) struct RetiringCells {
    /// Retired cells still holding colliders and terrain assets.
    queue: VecDeque<LoadedCell>,
}

impl RetiringCells {
    /// Queues one retired cell and hides its root immediately.
    pub(super) fn push(&mut self, commands: &mut Commands, cell: LoadedCell) {
        commands.entity(cell.root).insert(Visibility::Hidden);
        self.queue.push_back(cell);
    }
}

/// Releases retired cells under a small per-frame budget.
pub(super) fn despawn_retired(
    mut commands: Commands,
    mut output: CellOutput,
    mut assets: AssetWorld,
    state: Res<CellRingState>,
    mut retiring: ResMut<RetiringCells>,
) {
    let started = std::time::Instant::now();
    let _span = tracing::info_span!("despawn_retired").entered();

    while started.elapsed() < Duration::from_micros(300) {
        let Some(cell) = retiring.queue.pop_front() else {
            break;
        };

        despawn_cell(&mut commands, &mut output, &mut assets, &state.loaded, cell);
    }
}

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
    mut world: LoadWorld,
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
            &mut world.output,
        );
        set_current_exterior(&mut commands, center);
    }

    update_overlay(overlay.as_deref_mut(), &state, center);
}

/// Advances queued cells after their model paths are recorded.
pub(super) fn pump_cells(
    mut commands: Commands,
    input: CellInput,
    mut world: LoadWorld,
    mut state: ResMut<CellRingState>,
    prefetch: Res<ModelPrefetch>,
) {
    if state.pending.is_empty() {
        return;
    }

    let Some((sources, worldspace, _)) = sources_for(&input) else {
        return;
    };

    pump_if_pending(
        &mut world,
        &mut commands,
        &sources,
        &mut state,
        worldspace.as_ref(),
        &prefetch,
    );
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
        state.fade_done.remove(&coord);

        if let Some(cell) = state.loaded.remove(&coord) {
            // The full-detail terrain stays until its root despawns, but the
            // object LOD must appear under the fading objects right away.
            if state.object_drawn.remove(&coord) {
                state.drawn_revision += 1;
            }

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
mod pump;
mod unload;

pub(super) use unload::{despawn_cell, unload_cell, unload_pending};

fn pump_if_pending(
    world: &mut LoadWorld<'_>,
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&Worldspace>,
    prefetch: &ModelPrefetch,
) {
    if !state.pending.is_empty() {
        pump::pump_pending(commands, sources, state, worldspace, world, prefetch);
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

    let root = loaded.root;
    commands.entity(root).insert(Visibility::Inherited);
    state.loaded.insert(coord, loaded);

    // Only drop the LOD once the cell is loaded and its objects have fully
    // faded in, so the distant version is never removed under a half-faded
    // replacement.
    if state.fade_done.remove(&coord) {
        commands.entity(root).remove::<CellFade>();

        if state.object_drawn.insert(coord) {
            state.drawn_revision += 1;
        }
    }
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
