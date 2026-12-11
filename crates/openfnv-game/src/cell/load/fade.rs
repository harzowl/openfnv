//! Dither fades for streamed cells.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{SkyWeather, TerrainMaterial};

use super::super::target::CellCoord;
use super::lod::drawn_range;
use super::stream::CellRingState;
use crate::containers::{ContainerEntity, ContainerResetState, DebugResetSettings};

/// A streamed cell's dither fade.
#[derive(Component)]
pub(super) struct CellFade {
    /// Cell coordinate, or `None` for an interior.
    coord: Option<CellCoord>,

    /// 0 hidden to 1 fully drawn.
    level: f32,

    /// Dither step last applied to the cell's meshes.
    applied: Option<u8>,
}

impl CellFade {
    /// A newly loaded cell that fades in.
    pub(super) fn entering(coord: CellCoord) -> Self {
        Self {
            coord: Some(coord),
            level: 0.0,
            applied: None,
        }
    }

    /// A cell that was fully drawn before it started leaving.
    pub(super) fn full(coord: Option<CellCoord>) -> Self {
        Self {
            coord,
            level: 1.0,
            applied: Some(16),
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

/// Seconds a streamed cell takes to fade in or out.
const CELL_FADE_SECONDS: f32 = 1.0;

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

/// Fades streamed cells in and out with the same dither as the LOD chunks.
pub(super) fn fade_cells(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<CellRingState>,
    mut cleanup: TerrainCleanup,
    mut roots: Query<(Entity, &mut CellFade, Option<&CellLeaving>)>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let delta = time.delta_secs() / CELL_FADE_SECONDS;

    for (entity, mut fade, leaving) in &mut roots {
        if fade.applied.is_none() {
            if let Some(leaving) = leaving {
                release_terrain(leaving, &mut cleanup.materials, &mut cleanup.images);
                commands.entity(entity).despawn();

                continue;
            }

            set_cell_step(&mut commands, entity, 0, &children, &meshes);
            commands.entity(entity).insert(Visibility::Inherited);
            fade.applied = Some(0);
        }

        if leaving.is_some() {
            fade.level = (fade.level - delta).max(0.0);
        } else {
            fade.level = (fade.level + delta).min(1.0);
        }

        let step = (fade.level * 16.0).round() as u8;

        if fade.applied != Some(step) {
            set_cell_step(&mut commands, entity, step, &children, &meshes);
            fade.applied = Some(step);
        }

        if let Some(leaving) = leaving
            && fade.level <= 0.0
        {
            release_terrain(leaving, &mut cleanup.materials, &mut cleanup.images);
            commands.entity(entity).despawn();

            continue;
        }

        if leaving.is_none() && fade.level >= 1.0 {
            if let Some(coord) = fade.coord
                && state.drawn.insert(coord)
            {
                state.drawn_revision += 1;
            }

            commands.entity(entity).remove::<CellFade>();
        }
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

/// Applies one dither step to every mesh below a cell root.
fn set_cell_step(
    commands: &mut Commands,
    root: Entity,
    step: u8,
    children: &Query<&Children>,
    meshes: &Query<(), With<Mesh3d>>,
) {
    for entity in children.iter_descendants(root) {
        if !meshes.contains(entity) {
            continue;
        }

        if step >= 16 {
            commands.entity(entity).insert(super::lod::at_rest_range());
        } else {
            commands.entity(entity).insert(drawn_range(step));
        }
    }
}
