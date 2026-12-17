//! Cell and reference window queries.

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::reference::ReferenceHandle;
use crate::world::World;
use openfnv_data::CellGrid;

impl World {
    /// Looks up the cell covering an exterior grid coordinate; `None` when the world
    /// has no cell there.
    #[must_use]
    pub fn cell_in_grid(&self, worldspace: FormHandle, x: i32, y: i32) -> Option<CellHandle> {
        self.grid_cells.get(&(Some(worldspace), x, y)).copied()
    }

    /// Returns the center cell and its exterior neighbours within a radius.
    ///
    /// An interior cell or a cell without a grid returns only itself. Results
    /// keep arena insertion order, so the result is deterministic.
    #[must_use]
    pub fn cells_around(&self, center: CellHandle, radius: i32) -> Vec<CellHandle> {
        let Some(center_cell) = self.cells.get(center) else {
            return Vec::new();
        };
        let Some(grid) = center_cell.grid() else {
            return vec![center];
        };
        let worldspace = center_cell.worldspace();
        let mut cells = Vec::new();

        for handle in self.worldspace_cells.get(&worldspace).into_iter().flatten() {
            let Some(cell) = self.cells.get(*handle) else {
                continue;
            };
            let Some(candidate) = cell.grid() else {
                continue;
            };
            let inside =
                (candidate.x - grid.x).abs() <= radius && (candidate.y - grid.y).abs() <= radius;

            if inside {
                cells.push(*handle);
            }
        }

        cells.sort_by_key(|handle| handle.slot());

        cells
    }

    /// Returns enabled references whose world position falls inside a cell window.
    ///
    /// A worldspace's persistent cell holds references with positions across
    /// the whole map, so the window walks only the spatial buckets covering the
    /// window instead of scanning every reference. An interior cell returns its
    /// own enabled references.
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
        let mut handles = Vec::new();

        for x in origin.x - radius..=origin.x + radius {
            for y in origin.y - radius..=origin.y + radius {
                let Some(bucket) = self.reference_buckets.get(&(space, x, y)) else {
                    continue;
                };

                for handle in bucket {
                    let Some(reference) = self.references.get(*handle) else {
                        continue;
                    };
                    let point = reference.data().transform.position;
                    let inside =
                        point.x >= min_x && point.x < max_x && point.y >= min_y && point.y < max_y;

                    if inside && self.reference_enabled(*handle) {
                        handles.push(*handle);
                    }
                }
            }
        }

        handles.sort_by_key(|handle| handle.slot());

        handles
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
fn window_bounds(grid: CellGrid, radius: i32) -> [f32; 4] {
    let size = CellGrid::world_size().value();

    [
        (grid.x - radius) as f32 * size,
        (grid.y - radius) as f32 * size,
        (grid.x + radius + 1) as f32 * size,
        (grid.y + radius + 1) as f32 * size,
    ]
}
