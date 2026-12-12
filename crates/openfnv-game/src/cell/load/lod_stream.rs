//! LOD refresh when the player crosses a cell boundary.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_formats::asset::AssetPath;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::prefetch::ModelPrefetch;
use super::stream::{CellRingState, find_ring_cell};
use super::{CellInput, LoadSources, LoadWorld, lod};
use crate::Player;

mod fade;

pub(super) use fade::fade_lod;

/// Share of a frame that LOD spawning may use.
const SPAWN_SHARE: f32 = 0.25;

/// Least spawning time per frame, so a fast machine still makes progress.
const SPAWN_MIN: f32 = 0.0001;

/// Most spawning time per frame.
const SPAWN_MAX: f32 = 0.0005;

/// Resolves the load order, asset source and target worldspace once.
pub(super) fn sources_for<'a>(
    input: &'a CellInput<'_>,
) -> Option<(LoadSources<'a>, Option<Worldspace>, &'a EsmPlugin)> {
    let order = input.order.as_deref()?;
    let source = input.source.as_deref()?;
    let plugin = order.order.plugins().first()?;
    let sources = LoadSources::new(
        plugin,
        &order.order,
        source.source.as_ref(),
        &input.picked_up,
        input.level.level,
        input.leveled_seed.value,
    );
    let worldspace = query::find_worldspace(plugin, &input.target).ok().flatten();

    Some((sources, worldspace, plugin))
}

/// Resources the LOD refresh owns.
#[derive(SystemParam)]
pub(super) struct LodResources<'w> {
    /// Cell ring state and the current LOD centre.
    state: ResMut<'w, CellRingState>,

    /// Queued LOD chunks.
    pending: ResMut<'w, lod::LodPending>,

    /// Crossfade state.
    transition: ResMut<'w, lod::LodTransition>,

    /// Generated terrain cache.
    cache: Res<'w, crate::cell::load::TerrainLodCache>,
}

/// Queues the first LOD layer around the target cell.
pub(super) fn queue_initial(
    state: &CellRingState,
    cell: &query::LocatedCell,
    sources: &LoadSources<'_>,
    worldspace: Option<&Worldspace>,
    pending: &mut lod::LodPending,
    cache: &crate::cell::load::TerrainLodCache,
) {
    let (terrain, objects) = drawn_masks(state);

    lod::queue_for_target(
        sources.source,
        worldspace,
        cell,
        pending,
        &terrain,
        &objects,
        cache,
    );
}

/// Rebuilds the LOD layer when the player crosses into a new cell.
pub(super) fn refresh(
    mut commands: Commands,
    input: CellInput,
    mut resources: LodResources,
    mut chunks: Query<(Entity, &mut lod::LodChunk, &mut lod::LodFade)>,
    players: Query<&Player>,
) {
    let Some(center) = player_center(&resources.state, &players) else {
        return;
    };

    if resources.state.lod_center == Some(center)
        && resources.state.lod_drawn_revision == resources.state.drawn_revision
    {
        return;
    }

    let Some(desired) = refresh_desired(&input, &mut resources, center) else {
        return;
    };

    apply_desired(
        &mut commands,
        desired,
        &mut resources.transition,
        &mut resources.pending,
        &mut chunks,
    );
    resources.state.lod_center = Some(center);
    resources.state.lod_drawn_revision = resources.state.drawn_revision;
}

/// Builds both LOD masks from the ring state.
fn drawn_masks(state: &CellRingState) -> (Arc<lod::DrawnCells>, Arc<lod::DrawnCells>) {
    let terrain = Arc::new(lod::DrawnCells::new(
        state.terrain_drawn.iter().map(|coord| (coord.x, coord.y)),
    ));
    let objects = Arc::new(lod::DrawnCells::new(
        state.object_drawn.iter().map(|coord| (coord.x, coord.y)),
    ));

    (terrain, objects)
}

/// Builds the LOD requests for the player's current cell.
fn refresh_desired(
    input: &CellInput<'_>,
    resources: &mut LodResources,
    center: CellCoord,
) -> Option<Vec<lod::LodRequest>> {
    let (cell_sources, world, base_plugin) = sources_for(input)?;
    let cell = find_ring_cell(
        base_plugin,
        world.as_ref(),
        resources.state.cells.as_deref(),
        center,
    )?;
    let CellSpace::Exterior { coord } = cell.space else {
        return None;
    };
    let (terrain, objects) = drawn_masks(&resources.state);

    Some(lod::requests(
        cell_sources.source,
        world.as_ref(),
        coord,
        &mut resources.pending,
        &terrain,
        &objects,
        &resources.cache,
    ))
}

/// Reconciles live chunks with the freshly selected set and queues the rest.
fn apply_desired(
    commands: &mut Commands,
    desired: Vec<lod::LodRequest>,
    transition: &mut lod::LodTransition,
    pending: &mut lod::LodPending,
    chunks: &mut Query<(Entity, &mut lod::LodChunk, &mut lod::LodFade)>,
) {
    let index: BTreeMap<String, usize> = desired
        .iter()
        .enumerate()
        .map(|(position, request)| (request.path.clone(), position))
        .collect();
    let mut present = vec![false; desired.len()];
    let mut replace = vec![None; desired.len()];

    sync_chunks(
        commands,
        chunks,
        SyncTargets {
            desired: &desired,
            index: &index,
            present: &mut present,
            replace: &mut replace,
            transition,
        },
    );

    pending.requests = desired
        .into_iter()
        .enumerate()
        .filter(|(position, _)| !present[*position])
        .map(|(position, mut request)| {
            let old = replace[position];
            // A replacement swaps geometry in place, so only a genuinely new
            // object chunk fades in. Terrain never fades.
            request.fade_in = old.is_none() && request.filter.kind == lod::LodKind::Object;
            request.replace = old;

            request
        })
        .collect();
}

/// Returns the player's cell when the ring is exterior.
fn player_center(state: &CellRingState, players: &Query<&Player>) -> Option<CellCoord> {
    if state.space.is_some_and(CellSpace::is_interior) {
        return None;
    }

    let player = players.single().ok()?;

    Some(CellCoord::from_world(player.position))
}

/// What one sync pass compares against the live chunks.
struct SyncTargets<'a> {
    /// Chunks wanted now.
    desired: &'a [lod::LodRequest],

    /// Path to position in `desired`.
    index: &'a BTreeMap<String, usize>,

    /// Which desired positions already have a chunk.
    present: &'a mut [bool],

    /// Old chunk to despawn once each replacement spawns.
    replace: &'a mut [Option<Entity>],

    /// Crossfade state.
    transition: &'a mut lod::LodTransition,
}

/// Keeps stable chunks and rebuilds only those whose cell mask changed.
fn sync_chunks(
    commands: &mut Commands,
    chunks: &mut Query<(Entity, &mut lod::LodChunk, &mut lod::LodFade)>,
    targets: SyncTargets<'_>,
) {
    let SyncTargets {
        desired,
        index,
        present,
        replace,
        transition,
    } = targets;

    for (entity, chunk, mut fade) in chunks.iter_mut() {
        // A leaving chunk never satisfies a desired slot. If the same path is
        // wanted again, drop it now: its material is shared with the fresh
        // spawn, so the two must never fade at the same time.
        if fade.state == lod::LodFadeState::Leaving {
            if index.contains_key(&chunk.path) {
                commands.entity(entity).despawn();
            } else {
                defer_leaving(entity, &fade, transition);
            }

            continue;
        }

        let Some(&position) = index.get(&chunk.path) else {
            retire_absent(commands, entity, &mut fade, transition, chunk.kind);

            continue;
        };
        let request = &desired[position];

        if chunk.kind != request.filter.kind
            || chunk.base != request.filter.base()
            || chunk.level != request.filter.level()
            || chunk
                .loaded
                .differs_in(request.filter.drawn(), chunk.base, chunk.level)
        {
            // Keep the old chunk until its replacement has spawned. Both
            // changes then land on the same frame, with no fade cycle.
            replace[position] = Some(entity);
            transition.deferred.remove(&entity);

            continue;
        }

        present[position] = true;
        transition.deferred.remove(&entity);
    }
}

/// Keeps a leaving chunk out of a desired slot while it fades.
fn defer_leaving(entity: Entity, fade: &lod::LodFade, transition: &mut lod::LodTransition) {
    if !fade.participating && transition.active {
        transition.deferred.insert(entity);
    }
}

/// Retires a chunk that is no longer in the desired set.
fn retire_absent(
    commands: &mut Commands,
    entity: Entity,
    fade: &mut lod::LodFade,
    transition: &mut lod::LodTransition,
    kind: lod::LodKind,
) {
    if kind == lod::LodKind::Terrain {
        commands.entity(entity).despawn();

        return;
    }

    if fade.state == lod::LodFadeState::Entering && !fade.participating {
        commands.entity(entity).despawn();
    } else if transition.active {
        transition.deferred.insert(entity);
    } else {
        fade.state = lod::LodFadeState::Leaving;
    }
}

/// System parameters used by the LOD spawn pump.
#[derive(SystemParam)]
pub(super) struct LodPump<'w, 's> {
    /// Commands for spawning and replacing chunks.
    commands: Commands<'w, 's>,

    /// Frame time.
    time: Res<'w, Time>,

    /// Cell loader input.
    input: CellInput<'w>,

    /// Loader world and assets.
    world: LoadWorld<'w>,

    /// Queued LOD chunks.
    pending: ResMut<'w, lod::LodPending>,

    /// Cell ring state.
    state: Res<'w, CellRingState>,

    /// Prepared model paths.
    prefetch: ResMut<'w, ModelPrefetch>,

    /// Generated terrain cache.
    cache: ResMut<'w, crate::cell::load::TerrainLodCache>,

    /// Background cached-block loads.
    terrain_prefetch: ResMut<'w, crate::cell::load::terrain_lod::TerrainBlockPrefetch>,
}

/// Polls cached-block loads and starts missing ones.
fn request_blocks(
    prefetch: &mut crate::cell::load::terrain_lod::TerrainBlockPrefetch,
    cache: &crate::cell::load::TerrainLodCache,
    pending: &lod::LodPending,
) {
    prefetch.poll();

    for request in &pending.requests {
        if let Some(block) = &request.generated {
            prefetch.request(cache, block);
        }
    }
}

/// Spawns queued LOD chunks under a small per-frame budget.
pub(super) fn pump(pump: LodPump) {
    let LodPump {
        mut commands,
        time,
        input,
        mut world,
        mut pending,
        state,
        mut prefetch,
        mut cache,
        mut terrain_prefetch,
    } = pump;

    if pending.is_empty() {
        return;
    }

    let Some((sources, _, _)) = sources_for(&input) else {
        return;
    };

    let Some(center) = state.center else {
        return;
    };
    pending
        .requests
        .sort_by_key(|request| request.order(center));

    if let Some(source) = input.source.as_deref() {
        for request in &pending.requests {
            if request.generated.is_some() {
                continue;
            }

            if let Ok(path) = AssetPath::model(&request.path) {
                prefetch.prefetch(&source.source, &path);
            }
        }
    }

    let budget =
        Duration::from_secs_f32((time.delta_secs() * SPAWN_SHARE).clamp(SPAWN_MIN, SPAWN_MAX));

    request_blocks(&mut terrain_prefetch, &cache, &pending);

    lod::spawn_next(
        &mut commands,
        sources.source,
        &mut world,
        &mut pending,
        lod::SpawnOptions {
            center,
            budget,
            prefetch: &prefetch,
            cache: &mut cache,
            terrain_prefetch: &mut terrain_prefetch,
        },
    );
}
