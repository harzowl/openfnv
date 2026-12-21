//! Cell and reference window queries.

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::reference::ReferenceHandle;
use crate::world::{GridKey, World};
use openfnv_data::CellGrid;

impl World {
    /// Looks up the cell covering an exterior grid coordinate; `None` when the world
    /// has no cell there.
    #[must_use]
    pub fn cell_in_grid(&self, worldspace: FormHandle, x: i32, y: i32) -> Option<CellHandle> {
        self.cells
            .grid_cells
            .get(&GridKey::new(Some(worldspace), x, y))
            .and_then(|cells| cells.first().copied())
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
        let radius = radius.max(0);
        let mut cells = Vec::new();

        for x in grid.x.saturating_sub(radius)..=grid.x.saturating_add(radius) {
            for y in grid.y.saturating_sub(radius)..=grid.y.saturating_add(radius) {
                if let Some(bucket) = self.cells.grid_cells.get(&GridKey::new(worldspace, x, y)) {
                    for handle in bucket {
                        if self.cells.get(*handle).is_some() {
                            cells.push(*handle);
                        }
                    }
                }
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
        let bounds = window_bounds(origin, radius);
        let mut handles = Vec::new();

        for x in origin.x - radius..=origin.x + radius {
            for y in origin.y - radius..=origin.y + radius {
                let Some(bucket) = self
                    .references
                    .reference_buckets
                    .get(&GridKey::new(space, x, y))
                else {
                    continue;
                };

                for handle in bucket {
                    let Some(reference) = self.references.get(*handle) else {
                        continue;
                    };
                    let point = reference.data().transform.position;
                    let inside = point.x >= bounds.min_x
                        && point.x < bounds.max_x
                        && point.y >= bounds.min_y
                        && point.y < bounds.max_y;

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
    /// the reference falls back to its own initially-disabled flag. The walk
    /// uses constant memory so relationship checks do not allocate per
    /// reference.
    #[must_use]
    pub fn reference_enabled(&self, reference: ReferenceHandle) -> bool {
        if self.references.get(reference).is_none() {
            return false;
        }

        let Some(meeting) = self.enable_parent_meeting(reference) else {
            return self.enabled_without_cycle(reference);
        };

        let mut entry = reference;
        let mut hare = meeting;

        while entry != hare {
            let Some(next_entry) = self.enable_parent_handle(entry) else {
                return self.enabled_without_cycle(reference);
            };
            let Some(next_hare) = self.enable_parent_handle(hare) else {
                return self.enabled_without_cycle(reference);
            };

            entry = next_entry;
            hare = next_hare;
        }

        let mut flips = false;
        let mut current = reference;

        while current != entry {
            let Some(value) = self.references.get(current) else {
                return false;
            };
            let Some(parent) = value.data().enable_parent else {
                return self.enabled_without_cycle(reference);
            };

            flips ^= parent.opposite;

            let Some(next) = self.enable_parent_handle(current) else {
                return self.enabled_without_cycle(reference);
            };
            current = next;
        }

        let Some(entry_value) = self.references.get(entry) else {
            return false;
        };

        !entry_value.data().initially_disabled ^ flips
    }

    /// Returns the repeated reference when an enable-parent chain contains a
    /// cycle, or `None` when the chain ends at a root or missing parent.
    fn enable_parent_meeting(&self, start: ReferenceHandle) -> Option<ReferenceHandle> {
        let mut slow = start;
        let mut fast = start;

        loop {
            slow = self.enable_parent_handle(slow)?;
            fast = self.enable_parent_handle(self.enable_parent_handle(fast)?)?;

            if slow == fast {
                return Some(slow);
            }
        }
    }

    /// Walks a cycle-free enable-parent chain and applies its opposite links.
    fn enabled_without_cycle(&self, start: ReferenceHandle) -> bool {
        let mut current = start;
        let mut flips = false;

        loop {
            let Some(value) = self.references.get(current) else {
                return false;
            };
            let Some(parent) = value.data().enable_parent else {
                return !value.data().initially_disabled ^ flips;
            };
            let Some(next) = self.enable_parent_handle(current) else {
                return !value.data().initially_disabled ^ flips;
            };

            flips ^= parent.opposite;
            current = next;
        }
    }

    /// Resolves one valid `XESP` parent handle, or `None` when the chain ends.
    fn enable_parent_handle(&self, reference: ReferenceHandle) -> Option<ReferenceHandle> {
        let value = self.references.get(reference)?;
        let parent = value.data().enable_parent?;
        let form = self.form(parent.parent)?;

        self.reference_by_form(form)
    }
}

/// World-space limits covering the cells within `radius` of `grid`.
struct WindowBounds {
    /// Inclusive minimum world-space X coordinate of the window.
    min_x: f32,

    /// Inclusive minimum world-space Y coordinate of the window.
    min_y: f32,

    /// Exclusive maximum world-space X coordinate of the window.
    max_x: f32,

    /// Exclusive maximum world-space Y coordinate of the window.
    max_y: f32,
}

/// World-space bounds covering the cells within `radius` of `grid`.
fn window_bounds(grid: CellGrid, radius: i32) -> WindowBounds {
    let size = CellGrid::world_size().value();

    WindowBounds {
        min_x: (grid.x - radius) as f32 * size,
        min_y: (grid.y - radius) as f32 * size,
        max_x: (grid.x + radius + 1) as f32 * size,
        max_y: (grid.y + radius + 1) as f32 * size,
    }
}
