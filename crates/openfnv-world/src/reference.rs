//! Placed references and their base forms.

use openfnv_core::Handle;
use openfnv_data::Reference as ReferenceData;

use crate::cell::CellHandle;
use crate::form::FormHandle;

/// A handle to one placed reference.
pub type ReferenceHandle = Handle<Reference>;

/// A runtime placed reference.
pub struct Reference {
    /// The reference's own form header.
    form: FormHandle,

    /// The base form.
    base: FormHandle,

    /// The parent cell.
    cell: CellHandle,

    /// The decoded reference definition.
    data: ReferenceData,
}

impl Reference {
    /// Builds a reference from its form, base, cell and definition.
    pub(crate) const fn new(
        form: FormHandle,
        base: FormHandle,
        cell: CellHandle,
        data: ReferenceData,
    ) -> Self {
        Self {
            form,
            base,
            cell,
            data,
        }
    }

    /// Returns the reference's form header.
    #[must_use]
    pub const fn form(&self) -> FormHandle {
        self.form
    }

    /// Returns the base form.
    #[must_use]
    pub const fn base(&self) -> FormHandle {
        self.base
    }

    /// Returns the parent cell.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Returns the decoded reference definition.
    #[must_use]
    pub const fn data(&self) -> &ReferenceData {
        &self.data
    }

    /// Updates the base form.
    pub(crate) fn set_base(&mut self, base: FormHandle) {
        self.base = base;
    }

    /// Updates the parent cell.
    pub(crate) fn set_cell(&mut self, cell: CellHandle) {
        self.cell = cell;
    }

    /// Replaces the decoded reference definition.
    pub(crate) fn set_data(&mut self, data: ReferenceData) {
        self.data = data;
    }
}
