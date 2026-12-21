//! Runtime ownership and temporary cell public-state queries and edits.

use openfnv_core::FormId;

use crate::cell::CellHandle;
use crate::world::World;

impl World {
    /// Sets or clears a reference's runtime owner override.
    ///
    /// `Some(owner)` replaces the record `XOWN` owner and `None` clears
    /// ownership instead of falling back to the record.
    pub fn set_reference_owner(&mut self, form: FormId, owner: Option<FormId>) {
        self.runtime.reference_owner_overrides.insert(form, owner);
    }

    /// Returns a reference's effective direct owner.
    ///
    /// A runtime override wins over the decoded `XOWN` owner; a cleared
    /// override returns `None`.
    #[must_use]
    pub fn reference_owner(&self, form: FormId) -> Option<FormId> {
        if let Some(owner) = self.runtime.reference_owner_overrides.get(&form) {
            return *owner;
        }

        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        self.reference(reference)?.data().owner
    }

    /// Returns a reference record's faction rank requirement.
    #[must_use]
    pub fn reference_owner_rank(&self, form: FormId) -> Option<i32> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        Some(effective_rank(
            self.reference(reference)?.data().faction_rank,
        ))
    }

    /// Sets a cell's runtime owner override.
    ///
    /// Returns whether the cell handle is live.
    pub fn set_cell_owner(&mut self, cell: CellHandle, owner: FormId) -> bool {
        if self.cells.get(cell).is_none() {
            return false;
        }

        self.runtime.cell_owner_overrides.insert(cell, owner);

        true
    }

    /// Returns a cell's effective owner, preferring a runtime override.
    #[must_use]
    pub fn cell_owner(&self, cell: CellHandle) -> Option<FormId> {
        if let Some(owner) = self.runtime.cell_owner_overrides.get(&cell) {
            return Some(*owner);
        }

        self.cell(cell)?.data().owner
    }

    /// Returns a cell's required faction rank from `XRNK`.
    #[must_use]
    pub fn cell_owner_rank(&self, cell: CellHandle) -> Option<i32> {
        Some(effective_rank(self.cell(cell)?.data().faction_rank))
    }

    /// Sets or clears a cell's temporary public state.
    ///
    /// Returns whether the cell handle is live.
    pub fn set_cell_temp_public(&mut self, cell: CellHandle, public: bool) -> bool {
        if self.cells.get(cell).is_none() {
            return false;
        }

        self.runtime.cell_temp_public.insert(cell, public);

        true
    }

    /// Returns whether the temporary public state is set for a cell.
    #[must_use]
    pub fn cell_temp_public(&self, cell: CellHandle) -> bool {
        self.runtime
            .cell_temp_public
            .get(&cell)
            .copied()
            .unwrap_or(false)
    }

    /// Returns whether a cell is public through its record flag or temporary state.
    #[must_use]
    pub fn cell_is_public(&self, cell: CellHandle) -> bool {
        self.cell(cell)
            .is_some_and(|value| value.data().is_public() || self.cell_temp_public(cell))
    }
}

/// Maps the absent-rank sentinel to the retail effective rank of zero.
fn effective_rank(rank: i32) -> i32 {
    if rank == -1 { 0 } else { rank }
}
