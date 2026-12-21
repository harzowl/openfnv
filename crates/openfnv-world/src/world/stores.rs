//! Indexed form, cell and reference stores owned by the runtime world.

use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use openfnv_core::{Arena, FormId};
use openfnv_data::{Cell as CellData, CellGrid, RecordKind, Reference as ReferenceData};

use super::GridKey;
use crate::{
    cell::{Cell, CellHandle},
    error::{Result, WorldError},
    form::{Form, FormHandle},
    reference::{Reference, ReferenceHandle},
};

/// Form headers with their FormID lookup index.
#[derive(Default)]
pub(super) struct FormStore {
    /// Every form header, including cells and references.
    pub(super) forms: Arena<Form>,

    /// Resolved FormID to form header.
    by_form_id: HashMap<FormId, FormHandle>,
}

impl FormStore {
    /// Adds one form or reports a duplicate FormID.
    pub(super) fn add(&mut self, id: FormId, kind: RecordKind, flags: u32) -> Result<FormHandle> {
        if self.by_form_id.contains_key(&id) {
            return Err(WorldError::DuplicateForm { id });
        }

        let handle = self.forms.insert(Form::new(id, kind, flags));
        self.by_form_id.insert(id, handle);

        Ok(handle)
    }

    /// Removes one form and its FormID lookup entry.
    pub(super) fn remove_form(&mut self, form: FormHandle) -> Option<Form> {
        let value = self.forms.remove(form)?;
        self.by_form_id.remove(&value.id());

        Some(value)
    }

    /// Returns the form handle for one FormID.
    pub(super) fn handle(&self, id: FormId) -> Option<FormHandle> {
        self.by_form_id.get(&id).copied()
    }
}

impl Deref for FormStore {
    type Target = Arena<Form>;

    fn deref(&self) -> &Self::Target {
        &self.forms
    }
}

impl DerefMut for FormStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.forms
    }
}

/// Cell worldspace and exterior grid coordinates decoded for indexing.
struct CellIndexParts {
    /// Worldspace owning the cell, or `None` for an interior cell.
    worldspace: Option<FormHandle>,

    /// Exterior grid coordinate, or `None` for an interior cell.
    grid: Option<CellGrid>,
}

/// Cell arena with form lookup, grid buckets and worldspace windows.
#[derive(Default)]
pub(super) struct CellStore {
    /// Cell arena; insertion order is load order.
    pub(super) cells: Arena<Cell>,

    /// Prevents the same cell form from being added twice.
    by_cell_form: HashMap<FormHandle, CellHandle>,

    /// Exterior grid coordinate to cells inserted there in load order.
    pub(super) grid_cells: HashMap<GridKey, Vec<CellHandle>>,

    /// Cells grouped by worldspace in insertion order for window queries.
    pub(super) worldspace_cells: HashMap<Option<FormHandle>, Vec<CellHandle>>,
}

impl CellStore {
    /// Returns the cell handle for one form.
    pub(super) fn handle(&self, form: FormHandle) -> Option<CellHandle> {
        self.by_cell_form.get(&form).copied()
    }

    /// Adds a new cell and atomically updates its form and spatial indexes.
    pub(super) fn add(
        &mut self,
        form: FormHandle,
        data: CellData,
        worldspace: Option<FormHandle>,
    ) -> Option<CellHandle> {
        if self.by_cell_form.contains_key(&form) {
            return None;
        }

        let cell = self.cells.insert(Cell::new(form, worldspace, data));
        self.by_cell_form.insert(form, cell);
        self.index_cell(cell);

        Some(cell)
    }

    /// Replaces a cell's data and worldspace while keeping its reference list.
    pub(super) fn update_existing(
        &mut self,
        cell: CellHandle,
        data: CellData,
        worldspace: Option<FormHandle>,
    ) -> Result<()> {
        self.unindex_cell(cell);

        let Some(target) = self.cells.get_mut(cell) else {
            return Err(WorldError::StaleCell);
        };

        target.set_data(data);
        target.set_worldspace(worldspace);
        self.index_cell(cell);

        Ok(())
    }

    /// Removes one cell from its indexes, form lookup and arena.
    pub(super) fn remove(&mut self, cell: CellHandle) -> Option<Cell> {
        let form = self.cells.get(cell)?.form();

        self.unindex_cell(cell);

        let value = self.cells.remove(cell)?;
        self.by_cell_form.remove(&form);

        Some(value)
    }

    /// Adds a cell to the grid and worldspace window indexes when indexed.
    pub(super) fn index_cell(&mut self, cell: CellHandle) {
        let Some(parts) = self.cell_index_parts(cell) else {
            return;
        };

        if let Some(grid) = parts.grid {
            self.grid_cells
                .entry(GridKey::new(parts.worldspace, grid.x, grid.y))
                .or_default()
                .push(cell);
        }

        self.worldspace_cells
            .entry(parts.worldspace)
            .or_default()
            .push(cell);
    }

    /// Removes a cell from the grid and worldspace window indexes.
    pub(super) fn unindex_cell(&mut self, cell: CellHandle) {
        let Some(parts) = self.cell_index_parts(cell) else {
            return;
        };
        let space = parts.worldspace;

        if let Some(grid) = parts.grid {
            let key = GridKey::new(space, grid.x, grid.y);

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
    fn cell_index_parts(&self, cell: CellHandle) -> Option<CellIndexParts> {
        let value = self.cells.get(cell)?;

        Some(CellIndexParts {
            worldspace: value.worldspace(),
            grid: value.grid(),
        })
    }
}

impl Deref for CellStore {
    type Target = Arena<Cell>;

    fn deref(&self) -> &Self::Target {
        &self.cells
    }
}

impl DerefMut for CellStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cells
    }
}

/// Reference arena with form lookup and spatial grid buckets.
#[derive(Default)]
pub(super) struct ReferenceStore {
    /// Reference arena; each cell keeps its own ordered subset.
    pub(super) references: Arena<Reference>,

    /// Lets placement replace an existing reference form.
    by_reference_form: HashMap<FormHandle, ReferenceHandle>,

    /// References bucketed by worldspace and grid cell of their position.
    pub(super) reference_buckets: HashMap<GridKey, Vec<ReferenceHandle>>,
}

impl ReferenceStore {
    /// Looks up a placed reference by its owning form handle.
    pub(super) fn handle(&self, form: FormHandle) -> Option<ReferenceHandle> {
        self.by_reference_form.get(&form).copied()
    }

    /// Places or replaces a reference, updating cell lists and spatial buckets.
    pub(super) fn place(
        &mut self,
        cells: &mut CellStore,
        form: FormHandle,
        base: FormHandle,
        cell: CellHandle,
        data: ReferenceData,
    ) -> Result<ReferenceHandle> {
        if let Some(existing) = self.by_reference_form.get(&form).copied() {
            self.unindex_reference(cells, existing);

            let previous = self.references.get(existing).map(Reference::cell);

            if previous != Some(cell) {
                if let Some(previous) = previous.and_then(|value| cells.get_mut(value)) {
                    previous.remove(existing);
                }

                if let Some(target) = cells.get_mut(cell) {
                    target.push(existing);
                }
            }

            let value = self
                .references
                .get_mut(existing)
                .ok_or(WorldError::StaleReference)?;
            value.set_base(base);
            value.set_cell(cell);
            value.set_data(data);
            self.index_reference(cells, existing);

            return Ok(existing);
        }

        let reference = self
            .references
            .insert(Reference::new(form, base, cell, data));
        self.by_reference_form.insert(form, reference);

        if let Some(cell) = cells.get_mut(cell) {
            cell.push(reference);
        }

        self.index_reference(cells, reference);

        Ok(reference)
    }

    /// Moves one reference between cells, keeping cell lists and buckets synced.
    pub(super) fn move_reference(
        &mut self,
        cells: &mut CellStore,
        reference: ReferenceHandle,
        target: CellHandle,
    ) -> Result<()> {
        let current = self
            .references
            .get(reference)
            .map(Reference::cell)
            .ok_or(WorldError::StaleReference)?;

        if cells.get(target).is_none() {
            return Err(WorldError::StaleCell);
        }

        self.unindex_reference(cells, reference);

        if let Some(cell) = cells.get_mut(current) {
            cell.remove(reference);
        }

        if let Some(value) = self.references.get_mut(reference) {
            value.set_cell(target);
        }

        if let Some(cell) = cells.get_mut(target) {
            cell.push(reference);
        }

        self.index_reference(cells, reference);

        Ok(())
    }

    /// Removes a reference from its cell, spatial bucket, form lookup and arena.
    pub(super) fn remove_reference(
        &mut self,
        cells: &mut CellStore,
        reference: ReferenceHandle,
    ) -> Option<Reference> {
        let cell = self.references.get(reference)?.cell();

        self.unindex_reference(cells, reference);

        if let Some(cell) = cells.get_mut(cell) {
            cell.remove(reference);
        }

        self.remove_raw(reference)
    }

    /// Removes a reference from the arena and form lookup after bucket cleanup.
    pub(super) fn remove_raw(&mut self, reference: ReferenceHandle) -> Option<Reference> {
        let value = self.references.remove(reference)?;
        self.by_reference_form.remove(&value.form());

        Some(value)
    }

    /// Adds a placed reference to its worldspace grid bucket.
    pub(super) fn index_reference(&mut self, cells: &CellStore, reference: ReferenceHandle) {
        if let Some(key) = self.reference_bucket_key(cells, reference) {
            self.reference_buckets
                .entry(key)
                .or_default()
                .push(reference);
        }
    }

    /// Removes a placed reference from its current worldspace grid bucket.
    pub(super) fn unindex_reference(&mut self, cells: &CellStore, reference: ReferenceHandle) {
        if let Some(key) = self.reference_bucket_key(cells, reference) {
            self.remove_reference_from_bucket(reference, key);
        }
    }

    /// Removes a reference from a known bucket key computed from its worldspace.
    pub(super) fn remove_reference_bucket(
        &mut self,
        reference: ReferenceHandle,
        worldspace: Option<FormHandle>,
    ) {
        let Some(value) = self.references.get(reference) else {
            return;
        };
        let point = value.data().transform.position;
        let grid = CellGrid::containing(point);
        let key = GridKey::new(worldspace, grid.x, grid.y);

        self.remove_reference_from_bucket(reference, key);
    }

    /// Removes one handle from a bucket, dropping the empty bucket.
    fn remove_reference_from_bucket(&mut self, reference: ReferenceHandle, key: GridKey) {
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
        cells: &CellStore,
        reference: ReferenceHandle,
    ) -> Option<GridKey> {
        let value = self.references.get(reference)?;
        let cell = cells.get(value.cell())?;
        let worldspace = cell.worldspace();
        let point = value.data().transform.position;
        let grid = CellGrid::containing(point);

        Some(GridKey::new(worldspace, grid.x, grid.y))
    }
}

impl Deref for ReferenceStore {
    type Target = Arena<Reference>;

    fn deref(&self) -> &Self::Target {
        &self.references
    }
}

impl DerefMut for ReferenceStore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.references
    }
}
