//! Cell and reference window queries.

use openfnv_data::CELL_SIZE;

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::reference::ReferenceHandle;
use crate::world::World;

impl World {
    /// Looks up the cell covering an exterior grid coordinate; `None` when the world
    /// has no cell there.
    #[must_use]
    pub fn cell_in_grid(&self, worldspace: FormHandle, x: i32, y: i32) -> Option<CellHandle> {
        self.cells.iter().find_map(|(handle, cell)| {
            let grid = cell.grid()?;

            (cell.worldspace() == Some(worldspace) && grid.x == x && grid.y == y).then_some(handle)
        })
    }

    /// Returns the center cell and its exterior neighbours within a radius.
    ///
    /// An interior cell or a cell without a grid returns only itself. Cells
    /// keep arena order, so the result is deterministic.
    #[must_use]
    pub fn cells_around(&self, center: CellHandle, radius: i32) -> Vec<CellHandle> {
        let Some(center_cell) = self.cells.get(center) else {
            return Vec::new();
        };
        let Some(grid) = center_cell.grid() else {
            return vec![center];
        };
        let worldspace = center_cell.worldspace();

        self.cells
            .iter()
            .filter_map(|(handle, cell)| {
                let candidate = cell.grid()?;
                let inside = (candidate.x - grid.x).abs() <= radius
                    && (candidate.y - grid.y).abs() <= radius;

                (cell.worldspace() == worldspace && inside).then_some(handle)
            })
            .collect()
    }

    /// Returns enabled references whose world position falls inside a cell window.
    ///
    /// A worldspace's persistent cell holds references with positions across
    /// the whole map, so the window filters by position rather than by the
    /// reference's parent cell. An interior cell returns its own enabled
    /// references.
    #[must_use]
    pub fn references_in_window(&self, center: CellHandle, radius: i32) -> Vec<ReferenceHandle> {
        let Some(cell) = self.cells.get(center) else {
            return Vec::new();
        };
        let Some(origin) = cell.grid() else {
            return cell
                .references()
                .iter()
                .copied()
                .filter(|handle| self.reference_enabled(*handle))
                .collect();
        };
        let space = cell.worldspace();
        let [min_x, min_y, max_x, max_y] = window_bounds(origin, radius);

        self.references
            .iter()
            .filter_map(|(handle, reference)| {
                let parent_cell = self.cells.get(reference.cell())?;

                if parent_cell.worldspace() != space {
                    return None;
                }

                let point = reference.data().transform.position;
                let inside =
                    point.x >= min_x && point.x < max_x && point.y >= min_y && point.y < max_y;

                (inside && self.reference_enabled(handle)).then_some(handle)
            })
            .collect()
    }

    /// Returns whether a reference is enabled when its cell loads.
    ///
    /// It follows `XESP` enable-state parents and inverts at each link that
    /// asks for the opposite state. A missing or cyclic parent is ignored and
    /// the reference falls back to its own initially-disabled flag.
    #[must_use]
    pub fn reference_enabled(&self, reference: ReferenceHandle) -> bool {
        let mut path = Vec::new();
        let mut current = reference;

        loop {
            if let Some(index) = path.iter().position(|(node, _)| *node == current) {
                return self.enabled_after_path(current, &path[..index]);
            }

            let Some(value) = self.references.get(current) else {
                return false;
            };
            let Some(parent) = value.data().enable_parent else {
                return self.enabled_after_path(current, &path);
            };
            let Some(handle) = self
                .form(parent.parent)
                .and_then(|form| self.reference_by_form(form))
            else {
                return self.enabled_after_path(current, &path);
            };

            path.push((current, parent.opposite));
            current = handle;
        }
    }

    /// Resolves the end of an enable-parent chain back to its child.
    fn enabled_after_path(
        &self,
        reference: ReferenceHandle,
        path: &[(ReferenceHandle, bool)],
    ) -> bool {
        let Some(value) = self.references.get(reference) else {
            return false;
        };
        let mut enabled = !value.data().initially_disabled;

        for (_, opposite) in path.iter().rev() {
            if *opposite {
                enabled = !enabled;
            }
        }

        enabled
    }
}

/// World-space bounds covering the cells within `radius` of `grid`.
fn window_bounds(grid: openfnv_data::CellGrid, radius: i32) -> [f32; 4] {
    [
        (grid.x - radius) as f32 * CELL_SIZE,
        (grid.y - radius) as f32 * CELL_SIZE,
        (grid.x + radius + 1) as f32 * CELL_SIZE,
        (grid.y + radius + 1) as f32 * CELL_SIZE,
    ]
}
