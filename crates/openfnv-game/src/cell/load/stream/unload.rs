//! Detaching streamed cells immediately or with a fade.

use std::collections::BTreeMap;

use bevy::prelude::*;

use super::super::super::target::CellCoord;
use super::super::cell::PendingCell;
use super::super::fade::CellLeaving;
use super::super::loaded::LoadedCell;
use super::super::{AssetWorld, CellOutput};

/// How a detached cell leaves the world.
enum Retire {
    /// Keep the root for a fade and let the fade release its terrain.
    Fade {
        /// Cell coordinate, or `None` for an interior.
        coord: Option<CellCoord>,
    },

    /// Despawn the root now and release its terrain immediately.
    Immediate,
}

/// Despawns a cell immediately, without a fade.
pub(crate) fn despawn_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    cell: LoadedCell,
) {
    detach_cell(
        commands,
        output,
        Some(assets),
        remaining,
        cell,
        Retire::Immediate,
    );
}

/// Despawns a queued cell immediately, without a fade.
pub(crate) fn despawn_pending(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    pending: PendingCell,
) {
    if let Some(cell) = pending.into_loaded() {
        despawn_cell(commands, output, assets, remaining, cell);
    }
}

/// Detaches a cell with a fade.
pub(crate) fn unload_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    cell: LoadedCell,
    coord: Option<CellCoord>,
) {
    detach_cell(
        commands,
        output,
        None,
        remaining,
        cell,
        Retire::Fade { coord },
    );
}

/// Detaches a queued cell with a fade.
pub(crate) fn unload_pending(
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

/// Releases colliders and textures, then retires the root.
fn detach_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: Option<&mut AssetWorld>,
    remaining: &BTreeMap<CellCoord, LoadedCell>,
    cell: LoadedCell,
    retire: Retire,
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

    match (retire, assets) {
        (Retire::Immediate, Some(assets)) => {
            for material in &cell.terrain_materials {
                assets.terrain_materials.remove(material.id());
            }

            for image in &cell.terrain_weights {
                assets.images.remove(image.id());
            }

            commands.entity(cell.root).despawn();
        }
        (Retire::Fade { coord }, _) => {
            commands.entity(cell.root).insert(CellLeaving {
                coord,
                never_reset: cell.never_reset,
                terrain_materials: cell.terrain_materials,
                terrain_weights: cell.terrain_weights,
            });
        }
        (Retire::Immediate, None) => {}
    }
}
