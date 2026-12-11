//! The cell overlay label and pending count.

use bevy::ecs::system::Commands;
use openfnv_engine::CellOverlay;

use super::super::target::{CellCoord, CellSpace};
use super::super::{CurrentCell, query};
use super::cell::PendingCell;
use super::stream::CellRingState;

/// Shows the centre cell's editor ID in the overlay.
pub(super) fn update_overlay(
    overlay: Option<&mut CellOverlay>,
    state: &CellRingState,
    center: CellCoord,
) {
    if let Some(overlay) = overlay {
        let name = cell_label(state, center).unwrap_or("unnamed");
        overlay.label = Some(format!("{name} ({}, {})", center.x, center.y));
        overlay.pending_cells = state.pending.len();
    }
}

/// Returns the current or pending cell's editor ID.
pub(super) fn cell_label(state: &CellRingState, coord: CellCoord) -> Option<&str> {
    state
        .loaded
        .get(&coord)
        .and_then(|cell| cell.editor_id.as_deref())
        .or_else(|| state.pending.get(&coord).and_then(PendingCell::editor_id))
}

/// Publishes the loaded cell label for the `F4` overlay.
pub(super) fn describe_cell(commands: &mut Commands, cell: &query::LocatedCell) {
    let name = cell.editor_id.as_deref().unwrap_or("<unnamed>");
    let label = match cell.space {
        CellSpace::Exterior { coord } => format!("{name} ({}, {})", coord.x, coord.y),
        CellSpace::Interior => format!("{name} (interior)"),
    };

    commands.insert_resource(CurrentCell::from_cell(cell));
    commands.insert_resource(CellOverlay {
        label: Some(label),
        region: None,
        loot: None,
        combat: None,
        inventory: 0,
        weight: 0.0,
        seen: None,
        markers: 0,
        pending_cells: 0,
    });
}
