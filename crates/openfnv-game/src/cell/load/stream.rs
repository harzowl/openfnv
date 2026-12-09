//! Moving the bounded cell ring with the player.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use openfnv_engine::{CellOverlay, ColliderHandle};
use openfnv_formats::FormId;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};
use tracing::{info, warn};

use super::super::query;
use super::super::target::CellCoord;
use super::cell::load_cell;
use super::ring;
use super::{AssetWorld, CellInput, CellOutput, LoadSources};
use crate::Player;

/// One cell's spawned entities and colliders.
pub(super) struct LoadedCell {
    /// Root entity; despawning it removes the cell's terrain and models.
    pub(super) root: Entity,

    /// Static colliders owned by the cell.
    pub(super) colliders: Vec<ColliderHandle>,

    /// Landscape textures this cell contributed to the shared table.
    pub(super) textures: BTreeSet<FormId>,

    /// Editor ID for the overlay.
    pub(super) editor_id: Option<String>,
}

/// The bounded set of cells currently loaded around the player.
#[derive(Resource, Default)]
pub(super) struct CellRingState {
    /// Cell the ring is centred on.
    pub(super) center: Option<CellCoord>,

    /// Loaded cells by coordinate.
    pub(super) loaded: BTreeMap<CellCoord, LoadedCell>,

    /// Root of references that outlive their cell.
    pub(super) persistent_root: Option<Entity>,

    /// Persistent reference FormIDs already spawned.
    pub(super) persistent: BTreeSet<FormId>,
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
    /// Cells added.
    loaded: usize,

    /// Cells removed.
    unloaded: usize,

    /// Cells still loaded.
    cells: usize,
}

/// Looks up one ring cell, logging a failed lookup.
pub(super) fn find_ring_cell(
    plugin: &EsmPlugin,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
) -> Option<query::LocatedCell> {
    match query::find_cell_at(plugin, worldspace, coord) {
        Ok(cell) => cell,
        Err(error) => {
            warn!(x = coord.x, y = coord.y, %error, "cell lookup failed in the ring");

            None
        }
    }
}

/// Moves the ring when the player crosses into another cell.
pub(super) fn stream_cell_ring(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut state: ResMut<CellRingState>,
    mut overlay: Option<ResMut<CellOverlay>>,
    players: Query<&Player>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let center = CellCoord::from_world(player.position);
    if state.center == Some(center) {
        return;
    }

    let (Some(order), Some(source)) = (input.order.as_deref(), input.source.as_deref()) else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };
    let worldspace = query::find_worldspace(plugin, &input.target).ok().flatten();
    let sources = LoadSources {
        plugin,
        order: &order.order,
        source: source.source.as_ref(),
    };
    let delta = stream_ring(
        &mut commands,
        &sources,
        &mut state,
        center,
        worldspace.as_ref(),
        &mut output,
        &mut assets,
    );

    if let Some(overlay) = overlay.as_deref_mut()
        && let Some(cell) = state.loaded.get(&center)
    {
        let name = cell.editor_id.as_deref().unwrap_or("<unnamed>");
        overlay.label = Some(format!("{name} ({}, {})", center.x, center.y));
    }

    info!(
        x = center.x,
        y = center.y,
        loaded = delta.loaded,
        unloaded = delta.unloaded,
        cells = delta.cells,
        "moved the cell ring"
    );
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
fn plan(loaded: impl IntoIterator<Item = CellCoord>, center: CellCoord) -> RingPlan {
    let wanted: BTreeSet<CellCoord> = ring::coords(center, ring::RADIUS).collect();
    let loaded: BTreeSet<CellCoord> = loaded.into_iter().collect();
    let entering = wanted.difference(&loaded).copied().collect();
    let leaving = loaded.difference(&wanted).copied().collect();

    RingPlan { entering, leaving }
}

/// Adds entering cells and removes leaving cells.
#[tracing::instrument(level = "debug", skip_all, fields(x = center.x, y = center.y))]
fn stream_ring(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    center: CellCoord,
    worldspace: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> RingDelta {
    let plan = plan(state.loaded.keys().copied(), center);
    let persistent_root = persistent_root(commands, state);
    let mut unloaded = 0;

    for coord in plan.leaving {
        if let Some(cell) = state.loaded.remove(&coord) {
            unload_cell(commands, output, &state.loaded, cell);
            unloaded += 1;
        }
    }

    let mut loaded = 0;
    for coord in plan.entering {
        if state.loaded.contains_key(&coord) {
            continue;
        }

        let Some(neighbour) = find_ring_cell(sources.plugin, worldspace, coord) else {
            continue;
        };

        let (_, _, cell) = load_cell(
            commands,
            sources,
            &neighbour,
            output,
            assets,
            persistent_root,
            &mut state.persistent,
        );
        state.loaded.insert(coord, cell);
        loaded += 1;
    }

    state.center = Some(center);

    RingDelta {
        loaded,
        unloaded,
        cells: state.loaded.len(),
    }
}

/// Despawns a cell's temporary entities, colliders, and unused textures.
fn unload_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    cell: LoadedCell,
) {
    commands.entity(cell.root).despawn();
    output.physics.remove_colliders(&cell.colliders);

    for texture in &cell.textures {
        if !remaining
            .values()
            .any(|loaded| loaded.textures.contains(texture))
        {
            output.textures.remove(*texture);
        }
    }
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
        let plan = plan([], target());

        assert_eq!(plan.entering.len(), 25);
        assert!(plan.leaving.is_empty());
    }

    #[test]
    fn moving_one_cell_reloads_only_the_entering_edge() {
        let filled = plan([], target()).entering;
        let moved = plan(filled, CellCoord::new(-17, 0));

        assert_eq!(moved.leaving.len(), 5);
        assert!(moved.leaving.iter().all(|coord| coord.x == -20));
        assert_eq!(moved.entering.len(), 5);
        assert!(moved.entering.iter().all(|coord| coord.x == -15));
    }

    #[test]
    fn staying_in_the_same_cell_reloads_nothing() {
        let filled = plan([], target()).entering;
        let moved = plan(filled, target());

        assert!(moved.entering.is_empty());
        assert!(moved.leaving.is_empty());
    }
}
