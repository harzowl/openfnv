//! Deterministic cell and reference indexes maintained by world mutations.

use openfnv_core::FormId;
use openfnv_data::CellGrid;

use crate::cell::CellHandle;
use crate::form::{Form, FormHandle};
use crate::reference::ReferenceHandle;
use crate::world::World;

impl World {
    /// `None` when no form uses the ID.
    #[must_use]
    pub fn form(&self, id: FormId) -> Option<FormHandle> {
        self.by_form_id.get(&id).copied()
    }

    /// `None` for a stale handle.
    #[must_use]
    pub fn form_data(&self, form: FormHandle) -> Option<&Form> {
        self.forms.get(form)
    }

    /// Iterates form headers in insertion order.
    pub fn forms(&self) -> impl Iterator<Item = (FormHandle, &Form)> {
        self.forms.iter()
    }

    /// Adds a cell to the grid and worldspace window indexes when indexed.
    pub(crate) fn index_cell(&mut self, cell: CellHandle) {
        let Some((space, grid)) = self.cell_index_parts(cell) else {
            return;
        };

        if let Some(grid) = grid {
            self.grid_cells
                .entry((space, grid.x, grid.y))
                .or_default()
                .push(cell);
        }

        self.worldspace_cells.entry(space).or_default().push(cell);
    }

    /// Removes a cell from the grid and worldspace window indexes.
    pub(crate) fn unindex_cell(&mut self, cell: CellHandle) {
        let Some(parts) = self.cell_index_parts(cell) else {
            return;
        };
        let (space, grid) = parts;

        if let Some(grid) = grid {
            let key = (space, grid.x, grid.y);

            if let Some(cells) = self.grid_cells.get_mut(&key) {
                cells.retain(|entry| *entry != cell);

                if cells.is_empty() {
                    self.grid_cells.remove(&key);
                }
            }
        }

        let list = self.worldspace_cells.entry(space).or_default();
        list.retain(|entry| *entry != cell);

        if list.is_empty() {
            self.worldspace_cells.remove(&space);
        }
    }

    /// Returns a cell's worldspace key and grid coordinate from the arena.
    fn cell_index_parts(&self, cell: CellHandle) -> Option<(Option<FormHandle>, Option<CellGrid>)> {
        let value = self.cells.get(cell)?;

        Some((value.worldspace(), value.grid()))
    }

    /// Adds a placed reference to its worldspace grid bucket.
    pub(crate) fn index_reference(&mut self, reference: ReferenceHandle) {
        if let Some(key) = self.reference_bucket_key(reference) {
            self.reference_buckets
                .entry(key)
                .or_default()
                .push(reference);
        }
    }

    /// Removes a placed reference from its current worldspace grid bucket.
    pub(crate) fn unindex_reference(&mut self, reference: ReferenceHandle) {
        if let Some(key) = self.reference_bucket_key(reference) {
            self.remove_reference_from_bucket(reference, key);
        }
    }

    /// Removes a reference from a known bucket key.
    pub(crate) fn remove_reference_bucket(
        &mut self,
        reference: ReferenceHandle,
        worldspace: Option<FormHandle>,
    ) {
        let Some(value) = self.references.get(reference) else {
            return;
        };
        let point = value.data().transform.position;
        let grid = CellGrid::containing(point);
        let key = (worldspace, grid.x, grid.y);

        self.remove_reference_from_bucket(reference, key);
    }

    /// Removes one handle from a bucket, dropping the empty bucket.
    fn remove_reference_from_bucket(
        &mut self,
        reference: ReferenceHandle,
        key: (Option<FormHandle>, i32, i32),
    ) {
        let mut empty = false;

        if let Some(bucket) = self.reference_buckets.get_mut(&key) {
            bucket.retain(|entry| *entry != reference);
            empty = bucket.is_empty();
        }

        if empty {
            self.reference_buckets.remove(&key);
        }
    }

    /// Returns the worldspace grid bucket that owns a reference, if any.
    fn reference_bucket_key(
        &self,
        reference: ReferenceHandle,
    ) -> Option<(Option<FormHandle>, i32, i32)> {
        let value = self.references.get(reference)?;
        let cell = self.cells.get(value.cell())?;
        let worldspace = cell.worldspace();
        let point = value.data().transform.position;
        let grid = CellGrid::containing(point);

        Some((worldspace, grid.x, grid.y))
    }
}
