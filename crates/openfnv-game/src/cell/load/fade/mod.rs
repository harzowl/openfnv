//! Alpha fades for streamed cells.

use std::collections::VecDeque;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{SkyWeather, TerrainMaterial};

use super::super::target::CellCoord;
use super::stream::CellRingState;
use crate::containers::{ContainerEntity, ContainerResetState, DebugResetSettings};

mod materials;

use materials::{
    FadeMaterials, FadeMeshes, apply_cell_fade, remove_clones, restore_cell_materials,
};

/// A streamed cell's object fade.
#[derive(Component)]
pub(super) struct CellFade {
    /// Cell coordinate, or `None` for an interior.
    coord: Option<CellCoord>,

    /// 0 invisible to 1 fully drawn.
    level: f32,

    /// Whether the root has been made visible.
    started: bool,

    /// Whether the fade-in finished before the cell finished loading.
    finished: bool,

    /// Temporary per-cell material clones.
    materials: FadeMaterials,
}

impl CellFade {
    /// A newly loaded cell that fades in.
    pub(super) fn entering(coord: CellCoord) -> Self {
        Self {
            coord: Some(coord),
            level: 0.0,
            started: false,
            finished: false,
            materials: FadeMaterials::default(),
        }
    }

    /// A cell that was fully drawn before it started leaving.
    pub(super) fn full(coord: Option<CellCoord>) -> Self {
        Self {
            coord,
            level: 1.0,
            started: false,
            finished: false,
            materials: FadeMaterials::default(),
        }
    }
}

/// Marks a loaded cell that is fading out.
#[derive(Component)]
pub(super) struct CellLeaving {
    /// Cell coordinate, or `None` for an interior.
    pub(super) coord: Option<CellCoord>,

    /// Whether the cell's encounter zone vetoes resets.
    pub(super) never_reset: bool,

    /// Landscape materials to release after the fade.
    pub(super) terrain_materials: Vec<Handle<TerrainMaterial>>,

    /// Weight textures to release after the fade.
    pub(super) terrain_weights: Vec<Handle<Image>>,
}

/// Landscape assets released when a cell finishes fading out.
#[derive(SystemParam)]
pub(super) struct TerrainCleanup<'w> {
    /// Landscape materials.
    materials: ResMut<'w, Assets<TerrainMaterial>>,

    /// Weight textures.
    images: ResMut<'w, Assets<Image>>,
}

/// Recently vacated cells kept hidden before destruction.
///
/// The original keeps an exterior cell buffer; keeping the entities alive
/// avoids destroying a whole cell tree in one command flush.
#[derive(Resource, Default)]
pub(super) struct CellBuffer {
    roots: VecDeque<Entity>,
}

/// Retired cell count kept before destruction starts.
const CELL_BUFFER_CAPACITY: usize = 36;

/// Marks a cell root waiting to be destroyed incrementally.
#[derive(Component)]
pub(super) struct CellVacating;

impl CellBuffer {
    fn push(&mut self, commands: &mut Commands, root: Entity) {
        commands.entity(root).insert(Visibility::Hidden);
        self.roots.push_back(root);

        while self.roots.len() > CELL_BUFFER_CAPACITY {
            if let Some(old) = self.roots.pop_front() {
                vacate(commands, old);
            }
        }
    }
}

/// Hides a cell root and marks it for incremental destruction.
pub(super) fn vacate(commands: &mut Commands, root: Entity) {
    commands
        .entity(root)
        .insert((CellVacating, Visibility::Hidden));
}

/// Destroys one child of one vacated cell per frame.
///
/// `despawn` is recursive, so a cell root is only despawned once its
/// children are gone; the flush never destroys a whole cell at once.
pub(super) fn despawn_vacating(
    mut commands: Commands,
    vacating: Query<(Entity, &Children), With<CellVacating>>,
) {
    let Some((root, children)) = vacating.iter().next() else {
        return;
    };

    if let Some(child) = children.first() {
        commands.entity(*child).despawn();
    } else {
        commands.entity(root).despawn();
    }
}

/// Seconds a streamed cell takes to fade in or out.
const CELL_FADE_SECONDS: f32 = 1.0;

/// System parameters used by one cell-fade update.
#[derive(SystemParam)]
pub(super) struct FadeContext<'w, 's> {
    /// Commands for material and visibility changes.
    commands: Commands<'w, 's>,

    /// Frame time.
    time: Res<'w, Time>,

    /// Cell ring state.
    state: ResMut<'w, CellRingState>,

    /// Landscape assets released after a fade-out.
    cleanup: TerrainCleanup<'w>,

    /// Material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Fading cell roots.
    roots: Query<'w, 's, (Entity, &'static mut CellFade, Option<&'static CellLeaving>)>,

    /// Cell root children.
    children: Query<'w, 's, &'static Children>,

    /// Object meshes and fade markers.
    meshes: FadeMeshes<'w, 's>,

    /// Recently vacated cells.
    buffer: ResMut<'w, CellBuffer>,
}

/// Mutable references used by one cell during a fade update.
struct FadeRun<'a, 'w, 's> {
    /// Commands for material and visibility changes.
    commands: &'a mut Commands<'w, 's>,

    /// Cell ring state.
    state: &'a mut CellRingState,

    /// Landscape assets released after a fade-out.
    cleanup: &'a mut TerrainCleanup<'w>,

    /// Material assets.
    materials: &'a mut Assets<StandardMaterial>,

    /// Cell root children.
    children: &'a Query<'w, 's, &'static Children>,

    /// Object meshes and fade markers.
    meshes: &'a mut FadeMeshes<'w, 's>,

    /// Recently vacated cells.
    buffer: &'a mut CellBuffer,
}

/// Starts a fade-out when a fully drawn cell begins leaving.
pub(super) fn start_cell_leaving(
    mut commands: Commands,
    cells: Query<(Entity, &CellLeaving, Option<&CellFade>), Added<CellLeaving>>,
) {
    for (entity, leaving, fade) in &cells {
        if fade.is_none() {
            commands
                .entity(entity)
                .insert(CellFade::full(leaving.coord));
        }
    }
}

/// Saves container contents before a detached cell despawns.
pub(super) fn persist_containers(
    mut reset: ResMut<ContainerResetState>,
    weather: Res<SkyWeather>,
    leaving: Query<(Entity, &CellLeaving), Added<CellLeaving>>,
    children: Query<&Children>,
    containers: Query<&ContainerEntity>,
    debug: Option<Res<DebugResetSettings>>,
) {
    for (root, cell) in &leaving {
        for entity in children.iter_descendants(root) {
            let Ok(container) = containers.get(entity) else {
                continue;
            };

            let never_reset = cell.never_reset
                || debug
                    .as_deref()
                    .is_some_and(|debug| debug.force_never_reset);

            reset.save(
                container.reference,
                container.items.clone(),
                container.looted,
                weather.total_hours,
                never_reset,
            );
        }
    }
}

/// Fades a cell's object meshes with real alpha instead of a dither pattern.
pub(super) fn fade_cells(mut context: FadeContext) {
    let delta = context.time.delta_secs() / CELL_FADE_SECONDS;
    let mut run = FadeRun {
        commands: &mut context.commands,
        state: &mut context.state,
        cleanup: &mut context.cleanup,
        materials: &mut context.materials,
        children: &context.children,
        meshes: &mut context.meshes,
        buffer: &mut context.buffer,
    };

    for (entity, mut fade, leaving) in &mut context.roots {
        fade_one(&mut run, entity, &mut fade, leaving, delta);
    }
}

/// Advances one cell's fade by one frame.
fn fade_one(
    run: &mut FadeRun<'_, '_, '_>,
    entity: Entity,
    fade: &mut CellFade,
    leaving: Option<&CellLeaving>,
    delta: f32,
) {
    if !begin_fade(run, fade, entity, leaving) {
        return;
    }

    if fade.finished && leaving.is_none() {
        return;
    }

    advance_fade(fade, leaving.is_some(), delta);
    apply_cell_fade(
        run.commands,
        entity,
        fade,
        run.materials,
        run.children,
        run.meshes,
    );

    if finish_leaving(run, entity, fade, leaving) {
        return;
    }

    finish_entering(run, entity, fade, leaving.is_some());
}

/// Starts a cell's first fade frame, or despawns it before it was visible.
fn begin_fade(
    run: &mut FadeRun<'_, '_, '_>,
    fade: &mut CellFade,
    entity: Entity,
    leaving: Option<&CellLeaving>,
) -> bool {
    if fade.started {
        return true;
    }

    if let Some(leaving) = leaving {
        release_terrain(leaving, &mut run.cleanup.materials, &mut run.cleanup.images);
        retire_cell_sets(run.state, fade.coord);
        run.commands
            .entity(entity)
            .remove::<(CellFade, CellLeaving)>();
        run.buffer.push(run.commands, entity);

        return false;
    }

    run.commands.entity(entity).insert(Visibility::Inherited);
    fade.started = true;

    if let Some(coord) = fade.coord
        && run.state.terrain_drawn.insert(coord)
    {
        run.state.drawn_revision += 1;
    }

    true
}

/// Moves a cell's fade level toward its target.
fn advance_fade(fade: &mut CellFade, leaving: bool, delta: f32) {
    if leaving {
        fade.finished = false;
        fade.level = (fade.level - delta).max(0.0);
    } else {
        fade.level = (fade.level + delta).min(1.0);
    }
}

/// Completes a fade-out and returns whether the cell was despawned.
fn finish_leaving(
    run: &mut FadeRun<'_, '_, '_>,
    entity: Entity,
    fade: &mut CellFade,
    leaving: Option<&CellLeaving>,
) -> bool {
    let Some(leaving) = leaving else {
        return false;
    };

    if fade.level > 0.0 {
        return false;
    }

    release_terrain(leaving, &mut run.cleanup.materials, &mut run.cleanup.images);
    retire_cell_sets(run.state, fade.coord);
    remove_clones(&mut fade.materials, run.materials);
    run.commands
        .entity(entity)
        .remove::<(CellFade, CellLeaving)>();
    run.buffer.push(run.commands, entity);

    true
}

/// Restores materials and marks a fully faded cell drawn.
fn finish_entering(
    run: &mut FadeRun<'_, '_, '_>,
    entity: Entity,
    fade: &mut CellFade,
    leaving: bool,
) {
    if leaving || fade.level < 1.0 {
        return;
    }

    restore_cell_materials(
        run.materials,
        run.children,
        run.meshes,
        run.commands,
        entity,
        fade,
    );
    fade.finished = true;
    remove_finished_fade(run.commands, run.state, entity, fade);
}

/// Marks a fully faded cell drawn once its load has finished.
fn remove_finished_fade(
    commands: &mut Commands,
    state: &mut CellRingState,
    entity: Entity,
    fade: &CellFade,
) {
    let Some(coord) = fade.coord else {
        commands.entity(entity).remove::<CellFade>();

        return;
    };

    if !state.loaded.contains_key(&coord) {
        // The fade beat the load; keep the component so `finish_pending_cell`
        // can mark the cell drawn as soon as the last reference spawns.
        state.fade_done.insert(coord);

        return;
    }

    if state.object_drawn.insert(coord) {
        state.drawn_revision += 1;
    }

    commands.entity(entity).remove::<CellFade>();
}

/// Drops a departing cell from the LOD masks once its root is gone.
fn retire_cell_sets(state: &mut CellRingState, coord: Option<CellCoord>) {
    let Some(coord) = coord else {
        return;
    };

    let removed = state.terrain_drawn.remove(&coord);
    let objects = state.object_drawn.remove(&coord);

    if removed || objects {
        state.drawn_revision += 1;
    }
}

/// Releases the landscape assets owned by a departing cell.
fn release_terrain(
    leaving: &CellLeaving,
    materials: &mut Assets<TerrainMaterial>,
    images: &mut Assets<Image>,
) {
    for material in &leaving.terrain_materials {
        materials.remove(material.id());
    }

    for image in &leaving.terrain_weights {
        images.remove(image.id());
    }
}
