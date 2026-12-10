//! The cell overlay label and pending count.

use openfnv_engine::CellOverlay;

use super::super::target::CellCoord;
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
