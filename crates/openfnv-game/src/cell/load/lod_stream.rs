//! LOD refresh when the player crosses a cell boundary.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_formats::esm::{Plugin as EsmPlugin, Worldspace};

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::stream::{CellRingState, find_ring_cell};
use super::{AssetWorld, CellInput, CellOutput, LoadSources, lod};
use crate::Player;

/// Share of a frame that LOD spawning may use.
const SPAWN_SHARE: f32 = 0.25;

/// Least spawning time per frame, so a fast machine still makes progress.
const SPAWN_MIN: f32 = 0.0005;

/// Most spawning time per frame.
const SPAWN_MAX: f32 = 0.004;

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
}

/// Queues the first LOD layer around the target cell.
pub(super) fn queue_initial(
    state: &CellRingState,
    cell: &query::LocatedCell,
    sources: &LoadSources<'_>,
    worldspace: Option<&Worldspace>,
    pending: &mut lod::LodPending,
) {
    let drawn = Arc::new(lod::DrawnCells::new(
        state.drawn.iter().map(|coord| (coord.x, coord.y)),
    ));

    lod::queue_for_target(sources.source, worldspace, cell, pending, &drawn);
}

/// Rebuilds the LOD layer when the player crosses into a new cell.
pub(super) fn refresh(
    mut commands: Commands,
    input: CellInput,
    mut meshes: ResMut<Assets<Mesh>>,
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

    let Some((cell_sources, world, base_plugin)) = sources_for(&input) else {
        return;
    };
    let Some(cell) = find_ring_cell(
        base_plugin,
        world.as_ref(),
        resources.state.cells.as_deref(),
        center,
    ) else {
        return;
    };
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };

    let drawn = Arc::new(lod::DrawnCells::new(
        resources.state.drawn.iter().map(|coord| (coord.x, coord.y)),
    ));
    resources.pending.fade_in = true;

    let desired = lod::requests(
        cell_sources.source,
        world.as_ref(),
        coord,
        &mut resources.pending,
        &drawn,
    );

    apply_desired(
        &mut commands,
        &mut meshes,
        desired,
        &mut resources.transition,
        &mut resources.pending,
        &mut chunks,
    );
    resources.state.lod_center = Some(center);
    resources.state.lod_drawn_revision = resources.state.drawn_revision;
}

/// Reconciles live chunks with the freshly selected set and queues the rest.
fn apply_desired(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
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

    sync_chunks(
        commands,
        meshes,
        chunks,
        SyncTargets {
            desired: &desired,
            index: &index,
            present: &mut present,
            transition,
        },
    );

    pending.requests = desired
        .into_iter()
        .zip(present)
        .filter(|(_, present)| !present)
        .map(|(request, _)| request)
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

    /// Crossfade state.
    transition: &'a mut lod::LodTransition,
}

/// Keeps stable chunks and rebuilds only those whose cell mask changed.
fn sync_chunks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    chunks: &mut Query<(Entity, &mut lod::LodChunk, &mut lod::LodFade)>,
    targets: SyncTargets<'_>,
) {
    let SyncTargets {
        desired,
        index,
        present,
        transition,
    } = targets;

    for (entity, mut chunk, mut fade) in chunks.iter_mut() {
        // A leaving chunk never satisfies a desired slot; a replacement will
        // be queued while this one fades out.
        if fade.state == lod::LodFadeState::Leaving {
            defer_leaving(entity, &fade, transition);

            continue;
        }

        let Some(&position) = index.get(&chunk.path) else {
            retire_absent(commands, entity, &mut fade, transition);

            continue;
        };
        let request = &desired[position];

        if chunk.kind != request.filter.kind
            || chunk.base != request.filter.base()
            || chunk.level != request.filter.level()
        {
            retire_replaced(entity, &mut fade, transition);

            continue;
        }

        present[position] = true;
        transition.deferred.remove(&entity);

        let drawn = request.filter.drawn();
        let old = &chunk.loaded;

        if **old != **drawn && (chunk.overlaps(old) || chunk.overlaps(drawn)) {
            lod::rebuild_chunk(commands, entity, &chunk, drawn, meshes);
            chunk.loaded = std::sync::Arc::clone(drawn);
        }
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
) {
    if fade.state == lod::LodFadeState::Entering && fade.step == 0 && !fade.participating {
        commands.entity(entity).despawn();
    } else if transition.active {
        transition.deferred.insert(entity);
    } else {
        fade.state = lod::LodFadeState::Leaving;
    }
}

/// Retires an old chunk whose desired version changed.
fn retire_replaced(entity: Entity, fade: &mut lod::LodFade, transition: &mut lod::LodTransition) {
    if transition.active {
        transition.deferred.insert(entity);
    } else {
        fade.state = lod::LodFadeState::Leaving;
    }
}

/// Spawns queued LOD chunks under a small per-frame budget.
pub(super) fn pump(
    mut commands: Commands,
    time: Res<Time>,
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

    let budget =
        Duration::from_secs_f32((time.delta_secs() * SPAWN_SHARE).clamp(SPAWN_MIN, SPAWN_MAX));

    lod::spawn_next(
        &mut commands,
        sources.source,
        &mut output,
        &mut assets,
        &mut pending,
        budget,
    );
}

/// Runs the LOD crossfade once replacements are ready.
pub(super) fn fade_lod(
    mut commands: Commands,
    time: Res<Time>,
    mut transition: ResMut<lod::LodTransition>,
    pending: Res<lod::LodPending>,
    mut chunks: Query<(Entity, &mut lod::LodFade)>,
) {
    let delta = time.delta_secs();

    if !start_transition(&mut transition, &pending, &mut chunks, delta) {
        return;
    }

    transition.progress = (transition.progress + delta / lod::LOD_FADE_SECONDS).min(1.0);
    apply_fade(&mut commands, transition.progress, &mut chunks);

    if transition.progress >= 1.0 {
        for entity in std::mem::take(&mut transition.deferred) {
            if let Ok((_, mut fade)) = chunks.get_mut(entity) {
                fade.state = lod::LodFadeState::Leaving;
            }
        }

        transition.active = false;
    }
}

/// Starts the next crossfade when replacements are ready or the wait is over.
fn start_transition(
    transition: &mut lod::LodTransition,
    pending: &lod::LodPending,
    chunks: &mut Query<(Entity, &mut lod::LodFade)>,
    delta: f32,
) -> bool {
    if transition.active {
        return true;
    }

    let waiting = chunks
        .iter_mut()
        .any(|(_, fade)| fade.state != lod::LodFadeState::Active);

    if !waiting {
        transition.waited = 0.0;

        return false;
    }

    transition.waited += delta;

    if !pending.is_empty() && transition.waited < lod::LOD_FADE_WAIT {
        return false;
    }

    transition.active = true;
    transition.progress = 0.0;
    transition.waited = 0.0;

    for (_, mut fade) in chunks.iter_mut() {
        if fade.state != lod::LodFadeState::Active {
            fade.participating = true;
        }
    }

    true
}

/// Advances every chunk's dither step for one crossfade progress.
fn apply_fade(
    commands: &mut Commands,
    progress: f32,
    chunks: &mut Query<(Entity, &mut lod::LodFade)>,
) {
    for (entity, mut fade) in chunks.iter_mut() {
        if fade.state == lod::LodFadeState::Active || !fade.participating {
            continue;
        }

        let step = fade_step(fade.state, progress);

        if step != fade.step {
            fade.step = step;

            if step >= 16 {
                commands.entity(entity).insert(lod::at_rest_range());
            } else {
                commands.entity(entity).insert(lod::drawn_range(step));
            }
        }

        if progress < 1.0 {
            continue;
        }

        match fade.state {
            lod::LodFadeState::Leaving => commands.entity(entity).despawn(),
            lod::LodFadeState::Entering => {
                fade.state = lod::LodFadeState::Active;
                fade.step = 16;
                fade.participating = false;
                commands.entity(entity).insert(lod::at_rest_range());
            }
            lod::LodFadeState::Active => {}
        }
    }
}

/// The dither step one fade state uses at a crossfade progress.
fn fade_step(state: lod::LodFadeState, progress: f32) -> u8 {
    match state {
        lod::LodFadeState::Active => 16,
        lod::LodFadeState::Entering => (progress * 16.0).round() as u8,
        lod::LodFadeState::Leaving => ((1.0 - progress) * 16.0).round() as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entering_and_leaving_steps_cover_every_pixel() {
        for progress in [0.0, 0.03, 0.25, 0.5, 0.75, 0.97, 1.0] {
            let entering = fade_step(lod::LodFadeState::Entering, progress) as u16;
            let leaving = fade_step(lod::LodFadeState::Leaving, progress) as u16;

            assert_eq!(entering + leaving, 16, "progress {progress}");
        }
    }
}
