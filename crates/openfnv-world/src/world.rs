//! The runtime world: form headers, components, cells and references.

use std::collections::HashMap;

use openfnv_core::{Arena, FormId};
use openfnv_data::{Cell as CellData, RecordKind, Reference as ReferenceData, Static, Worldspace};

use crate::cell::{Cell, CellHandle};
use crate::error::{Result, WorldError};
use crate::form::{Form, FormHandle};
use crate::reference::{Reference, ReferenceHandle};

/// The runtime world.
#[derive(Default)]
pub struct World {
    /// Every form header, including cells and references.
    forms: Arena<Form>,

    /// Resolved FormID to form header.
    by_form_id: HashMap<FormId, FormHandle>,

    /// Static components.
    statics: HashMap<FormHandle, Static>,

    /// Worldspace components.
    worldspaces: HashMap<FormHandle, Worldspace>,

    /// Cells.
    cells: Arena<Cell>,

    /// Cell form to cell data.
    by_cell_form: HashMap<FormHandle, CellHandle>,

    /// Placed references.
    references: Arena<Reference>,
}

impl World {
    /// Creates an empty world.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a form header.
    pub fn add_form(&mut self, id: FormId, kind: RecordKind, flags: u32) -> Result<FormHandle> {
        if self.by_form_id.contains_key(&id) {
            return Err(WorldError::DuplicateForm { id });
        }

        let handle = self.forms.insert(Form::new(id, kind, flags));
        self.by_form_id.insert(id, handle);

        Ok(handle)
    }

    /// Returns the form with this ID.
    #[must_use]
    pub fn form(&self, id: FormId) -> Option<FormHandle> {
        self.by_form_id.get(&id).copied()
    }

    /// Returns one form header.
    #[must_use]
    pub fn form_data(&self, form: FormHandle) -> Option<&Form> {
        self.forms.get(form)
    }

    /// Iterates form headers in insertion order.
    pub fn forms(&self) -> impl Iterator<Item = (FormHandle, &Form)> {
        self.forms.iter()
    }

    /// Sets a static component.
    pub fn set_static(&mut self, form: FormHandle, value: Static) -> Result<()> {
        self.require_kind(form, RecordKind::Static)?;
        self.statics.insert(form, value);

        Ok(())
    }

    /// Returns a static component.
    #[must_use]
    pub fn static_data(&self, form: FormHandle) -> Option<&Static> {
        self.statics.get(&form)
    }

    /// Sets a worldspace component.
    pub fn set_worldspace(&mut self, form: FormHandle, value: Worldspace) -> Result<()> {
        self.require_kind(form, RecordKind::Worldspace)?;
        self.worldspaces.insert(form, value);

        Ok(())
    }

    /// Returns a worldspace component.
    #[must_use]
    pub fn worldspace_data(&self, form: FormHandle) -> Option<&Worldspace> {
        self.worldspaces.get(&form)
    }

    /// Adds a cell and returns its handle.
    pub fn add_cell(
        &mut self,
        form: FormHandle,
        data: CellData,
        worldspace: Option<FormHandle>,
    ) -> Result<CellHandle> {
        self.require_kind(form, RecordKind::Cell)?;

        if let Some(worldspace) = worldspace {
            self.require_kind(worldspace, RecordKind::Worldspace)?;
        }

        if self.by_cell_form.contains_key(&form) {
            let id = self.forms.get(form).ok_or(WorldError::StaleForm)?.id();

            return Err(WorldError::DuplicateCell { id });
        }

        let cell = self.cells.insert(Cell::new(form, worldspace, data));
        self.by_cell_form.insert(form, cell);

        Ok(cell)
    }

    /// Returns one cell.
    #[must_use]
    pub fn cell(&self, cell: CellHandle) -> Option<&Cell> {
        self.cells.get(cell)
    }

    /// Returns the cell for a form header.
    #[must_use]
    pub fn cell_by_form(&self, form: FormHandle) -> Option<CellHandle> {
        self.by_cell_form.get(&form).copied()
    }

    /// Returns the cell with this FormID.
    #[must_use]
    pub fn cell_by_id(&self, id: FormId) -> Option<CellHandle> {
        let form = self.form(id)?;

        self.cell_by_form(form)
    }

    /// Iterates cells in insertion order.
    pub fn cells(&self) -> impl Iterator<Item = (CellHandle, &Cell)> {
        self.cells.iter()
    }

    /// Places a reference in a cell.
    pub fn place_reference(
        &mut self,
        form: FormHandle,
        base: FormHandle,
        cell: CellHandle,
        data: ReferenceData,
    ) -> Result<ReferenceHandle> {
        self.require_kind(form, RecordKind::Reference)?;

        let base_form = self.forms.get(base).ok_or(WorldError::StaleForm)?;

        if self.cells.get(cell).is_none() {
            return Err(WorldError::StaleCell);
        }

        if data.base != base_form.id() {
            return Err(WorldError::BaseMismatch {
                expected: base_form.id(),
                actual: data.base,
            });
        }

        let reference = self
            .references
            .insert(Reference::new(form, base, cell, data));

        if let Some(cell) = self.cells.get_mut(cell) {
            cell.push(reference);
        }

        Ok(reference)
    }

    /// Returns one reference.
    #[must_use]
    pub fn reference(&self, reference: ReferenceHandle) -> Option<&Reference> {
        self.references.get(reference)
    }

    /// Iterates references in insertion order.
    pub fn references(&self) -> impl Iterator<Item = (ReferenceHandle, &Reference)> {
        self.references.iter()
    }

    /// Moves a reference to another cell.
    pub fn move_reference(&mut self, reference: ReferenceHandle, target: CellHandle) -> Result<()> {
        let current = self
            .references
            .get(reference)
            .map(Reference::cell)
            .ok_or(WorldError::StaleReference)?;

        if self.cells.get(target).is_none() {
            return Err(WorldError::StaleCell);
        }

        if let Some(cell) = self.cells.get_mut(current) {
            cell.remove(reference);
        }

        if let Some(value) = self.references.get_mut(reference) {
            value.set_cell(target);
        }

        if let Some(cell) = self.cells.get_mut(target) {
            cell.push(reference);
        }

        Ok(())
    }

    /// Removes a reference and its form header.
    pub fn remove_reference(&mut self, reference: ReferenceHandle) -> Option<Reference> {
        let (form, cell) = {
            let value = self.references.get(reference)?;
            (value.form(), value.cell())
        };

        if let Some(cell) = self.cells.get_mut(cell) {
            cell.remove(reference);
        }

        let value = self.references.remove(reference)?;
        self.remove_form(form);

        Some(value)
    }

    /// Removes a cell and cascades to its references.
    pub fn remove_cell(&mut self, cell: CellHandle) -> Option<Cell> {
        let value = self.cells.remove(cell)?;
        let form = value.form();
        let references = value.references().to_vec();

        self.by_cell_form.remove(&form);
        self.remove_form(form);

        for reference in references {
            self.remove_reference(reference);
        }

        Some(value)
    }

    /// Removes a form header and its ID index.
    fn remove_form(&mut self, form: FormHandle) -> Option<Form> {
        let value = self.forms.remove(form)?;
        self.by_form_id.remove(&value.id());

        Some(value)
    }

    /// Requires a live form of one kind.
    fn require_kind(&self, form: FormHandle, expected: RecordKind) -> Result<()> {
        let value = self.forms.get(form).ok_or(WorldError::StaleForm)?;

        if value.kind() != expected {
            return Err(WorldError::WrongKind {
                expected,
                actual: value.kind(),
            });
        }

        Ok(())
    }
}
