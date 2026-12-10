//! Dither fades for streamed cells.

use bevy::prelude::*;

use super::super::target::CellCoord;
use super::lod::drawn_range;
use super::stream::CellRingState;

/// A streamed cell's dither fade.
#[derive(Component)]
pub(super) struct CellFade {
    /// Cell coordinate.
    coord: CellCoord,

    /// 0 hidden to 1 fully drawn.
    level: f32,

    /// Dither step last applied to the cell's meshes.
    applied: Option<u8>,
}

impl CellFade {
    /// A newly loaded cell that fades in.
    pub(super) fn entering(coord: CellCoord) -> Self {
        Self {
            coord,
            level: 0.0,
            applied: None,
        }
    }

    /// A cell that was fully drawn before it started leaving.
    pub(super) fn full(coord: CellCoord) -> Self {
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
    /// Cell coordinate.
    pub(super) coord: CellCoord,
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

/// Fades streamed cells in and out with the same dither as the LOD chunks.
pub(super) fn fade_cells(
    mut commands: Commands,
    time: Res<Time>,
    mut state: ResMut<CellRingState>,
    mut roots: Query<(Entity, &mut CellFade, Option<&CellLeaving>)>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
) {
    let delta = time.delta_secs() / CELL_FADE_SECONDS;

    for (entity, mut fade, leaving) in &mut roots {
        if fade.applied.is_none() {
            if leaving.is_some() {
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

        if leaving.is_some() && fade.level <= 0.0 {
            commands.entity(entity).despawn();

            continue;
        }

        if leaving.is_none() && fade.level >= 1.0 {
            if state.drawn.insert(fade.coord) {
                state.drawn_revision += 1;
            }

            commands.entity(entity).remove::<CellFade>();
        }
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
