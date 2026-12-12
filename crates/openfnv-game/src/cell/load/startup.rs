//! Target lookup and the first cell ring.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::SkyWeather;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};
use openfnv_formats::terrain::Terrain;
use tracing::{info, warn};

use super::super::query;
use super::super::spawn_point::interior_marker;
use super::super::target::CellTarget;
use super::model::CellCounts;
use super::ring::RingCounts;
use super::stream::CellRingState;
use super::{
    AssetWorld, CellInput, CellOutput, LoadSources, finish_cell, lod, lod_stream, region, ring,
    weather,
};
use crate::TerrainLodCache;

/// Finds the worldspace and cell, logging a missing target.
pub(super) fn locate_cell(plugin: &EsmPlugin, target: &CellTarget) -> Option<query::LocatedCell> {
    let worldspace = match query::find_worldspace(plugin, target) {
        Ok(worldspace) => worldspace,
        Err(error) => {
            warn!(%error, "worldspace lookup failed");
            return None;
        }
    };
    let cell = match query::find_cell(plugin, target, worldspace.as_ref()) {
        Ok(cell) => cell,
        Err(error) => {
            warn!(%error, "cell lookup failed");
            return None;
        }
    };

    if cell.is_none() {
        warn!(
            worldspace = target.worldspace.as_str(),
            cell = target.cell.as_str(),
            "target cell is not in the load order"
        );
    }

    cell
}

/// Finds the target worldspace, logging a failure.
pub(super) fn target_worldspace(plugin: &EsmPlugin, target: &CellTarget) -> Option<Worldspace> {
    match query::find_worldspace(plugin, target) {
        Ok(worldspace) => worldspace,
        Err(error) => {
            warn!(%error, "worldspace lookup failed for the cell ring");

            None
        }
    }
}

/// Returns an interior cell's spawn marker, if it has one.
pub(super) fn interior_spawn_marker(
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
) -> Option<Vec3> {
    if !cell.space.is_interior() {
        return None;
    }

    let records = query::cell_records(sources.plugin, cell.form_id);

    interior_marker(sources.plugin, sources.order, &records)
}

/// Builds a worldspace cell index, logging a failure.
fn cell_index(
    plugin: &EsmPlugin,
    worldspace: Option<&Worldspace>,
) -> Option<Arc<query::CellIndex>> {
    match query::CellIndex::build(plugin, worldspace) {
        Ok(index) => Some(Arc::new(index)),
        Err(error) => {
            warn!(%error, "cell grid index failed for the cell ring");

            None
        }
    }
}

/// Inputs for the first cell ring.
pub(super) struct InitialRing<'a> {
    /// Target worldspace.
    pub(super) worldspace: Option<&'a Worldspace>,

    /// Queued LOD layer.
    pub(super) pending: &'a mut lod::LodPending,

    /// Full-detail radius, in cells.
    pub(super) radius: i32,
}

/// Radius loaded synchronously before the loading screen can close.
///
/// The original's `uGridsToLoad=5` is a 5x5 ring. Load a 3x3 core first so
/// the screen closes under a second; the 5x5 ring and any larger configured
/// ring stream their remaining cells during the first playable frames.
const INITIAL_RADIUS: i32 = 1;

/// Loads the initial ring and queues its LOD layer.
pub(super) fn initial_state(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    ring: InitialRing<'_>,
    cache: &crate::cell::load::TerrainLodCache,
) -> (CellRingState, Option<Terrain>, CellCounts, RingCounts) {
    let index = cell_index(sources.plugin, ring.worldspace);
    output.records.build(sources.plugin);

    let initial_radius = ring.radius.min(INITIAL_RADIUS);
    let mut state = CellRingState {
        cells: index,
        space: Some(cell.space),
        worldspace: ring.worldspace.map(|worldspace| worldspace.form_id),
        lod_center: cell.space.coord(),
        radius: initial_radius,
        ..CellRingState::default()
    };
    let (terrain, counts, counts_ring) = super::load_dispatch(
        commands,
        sources,
        cell,
        &mut state,
        ring.worldspace,
        output,
        assets,
    );
    state.radius = ring.radius;
    state.center = None;
    state.mark_loaded();
    lod_stream::queue_initial(&state, cell, sources, ring.worldspace, ring.pending, cache);
    state.lod_drawn_revision = state.drawn_revision;

    (state, terrain, counts, counts_ring)
}

/// Loads the configured cell once, before the player spawns.
pub(super) fn load_target_cell(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut sky: ResMut<SkyWeather>,
    mut lod_pending: ResMut<lod::LodPending>,
    cache: Res<TerrainLodCache>,
) {
    let Some((sources, _, _)) = lod_stream::sources_for(&input) else {
        warn!("cell loader needs a plugin load order and an asset source");
        return;
    };
    let Some(cell) = locate_cell(sources.plugin, &input.target) else {
        return;
    };
    let worldspace = target_worldspace(sources.plugin, &input.target);
    weather::apply_for_cell(&sources, &cell, worldspace.as_ref(), &mut sky);
    commands.insert_resource(region::RegionCatalog::build(
        sources.order,
        sources.plugin,
        worldspace.as_ref(),
    ));

    let (state, target_terrain, target_counts, ring) = initial_state(
        &mut commands,
        &sources,
        &cell,
        &mut output,
        &mut assets,
        InitialRing {
            worldspace: worldspace.as_ref(),
            pending: &mut lod_pending,
            radius: input.ring.radius.clamp(1, ring::MAX_RADIUS),
        },
        &cache,
    );
    commands.insert_resource(state);
    info!(
        textures = output.textures.len(),
        "landscape textures resolved"
    );

    let marker = interior_spawn_marker(&sources, &cell);
    finish_cell(
        &mut commands,
        &mut output,
        &target_terrain,
        &cell,
        target_counts,
        ring,
        marker,
    );
}
