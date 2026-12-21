//! Placed references and their base forms.

use openfnv_core::Handle;
use openfnv_data::Reference as ReferenceData;

use crate::cell::CellHandle;
use crate::form::FormHandle;

/// A handle to one placed reference.
pub type ReferenceHandle = Handle<Reference>;

/// One reference handle wrapped for composition into world view records.
#[derive(Clone, Copy)]
pub struct ReferenceLink {
    /// Handle identifying the reference in the world arena.
    pub handle: ReferenceHandle,
}

impl ReferenceLink {
    /// Wraps one reference handle.
    #[must_use]
    pub const fn new(handle: ReferenceHandle) -> Self {
        Self { handle }
    }
}

/// A placed reference (`REFR`, `ACHR` or `ACRE`) instantiated in the world, linked to its cell and base form.
pub struct Reference {
    /// Own header; its ID keys the world's reference index.
    form: FormHandle,

    /// Form this placement instantiates.
    base: FormHandle,

    /// Cell whose ordered list currently contains the reference.
    cell: CellHandle,

    /// Decoded reference fields, including the transform.
    data: ReferenceData,
}

impl Reference {
    /// The caller has already checked that `base` matches `data.base`.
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

    /// Own header, distinct from the base it instantiates.
    #[must_use]
    pub const fn form(&self) -> FormHandle {
        self.form
    }

    /// Handle kept equal to the decoded `data.base`.
    #[must_use]
    pub const fn base(&self) -> FormHandle {
        self.base
    }

    /// Cell that currently owns the reference in its ordered list.
    #[must_use]
    pub const fn cell(&self) -> CellHandle {
        self.cell
    }

    /// Decoded fields, including the transform used by window queries.
    #[must_use]
    pub const fn data(&self) -> &ReferenceData {
        &self.data
    }

    /// Caller must keep it equal to the decoded `data.base`.
    pub(crate) fn set_base(&mut self, base: FormHandle) {
        self.base = base;
    }

    /// Does not move the reference between cell lists; see `World::move_reference`.
    pub(crate) fn set_cell(&mut self, cell: CellHandle) {
        self.cell = cell;
    }

    /// Does not re-check the base link against the new data.
    pub(crate) fn set_data(&mut self, data: ReferenceData) {
        self.data = data;
    }
}
