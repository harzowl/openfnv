//! Runtime cell travel, dynamic reference lifecycle and form-list editing.

use openfnv_core::{FormId, Position};
use openfnv_data::{LeveledItemEntry, RecordKind, Reference as ReferenceData, Rotation, Transform};

use crate::cell::CellHandle;
use crate::error::{Result, WorldError};
use crate::form::FormHandle;
use crate::reference::ReferenceHandle;
use crate::world::World;

/// First runtime-created reference FormID; avoids loaded plugin FormIDs.
const RUNTIME_FORM_ID_BASE: u32 = 0xFF00_0800;

impl World {
    /// Finds a cell by case-insensitive editor ID or display name.
    #[must_use]
    pub fn cell_by_editor_id(&self, name: &str) -> Option<CellHandle> {
        self.cells().find_map(|(handle, cell)| {
            let named = &cell.data().named;

            name_matches(named.editor_id.as_deref(), named.name.as_deref(), name).then_some(handle)
        })
    }

    /// Finds a worldspace by case-insensitive editor ID or display name.
    #[must_use]
    pub fn worldspace_by_editor_id(&self, name: &str) -> Option<FormHandle> {
        self.forms().find_map(|(handle, form)| {
            let worldspace = self.record_worldspace(handle, form, name)?;

            Some(worldspace)
        })
    }

    /// Returns a worldspace handle when a form is a matching worldspace record.
    fn record_worldspace(
        &self,
        handle: FormHandle,
        form: &crate::form::Form,
        name: &str,
    ) -> Option<FormHandle> {
        if form.kind() != RecordKind::Worldspace {
            return None;
        }

        let named = &self.worldspace_data(handle)?.named;

        name_matches(named.editor_id.as_deref(), named.name.as_deref(), name).then_some(handle)
    }

    /// Returns the reference cell handle for a placed reference form.
    fn reference_cell_handle(&self, form: FormId) -> Option<CellHandle> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        Some(self.reference(reference)?.cell())
    }

    /// Returns the worldspace form ID containing a reference.
    #[must_use]
    pub fn reference_worldspace(&self, form: FormId) -> Option<FormId> {
        let cell = self.reference_cell_handle(form)?;
        let space = self.cell(cell)?.worldspace()?;

        self.form_data(space).map(|form| form.id())
    }

    /// Returns the cell form ID containing a reference.
    #[must_use]
    pub fn reference_cell_id(&self, form: FormId) -> Option<FormId> {
        let cell = self.reference_cell_handle(form)?;

        self.cell(cell)
            .and_then(|cell| self.form_data(cell.form()))
            .map(|form| form.id())
    }

    /// Spawns a dynamic reference based on one loaded base form.
    pub fn spawn_reference(
        &mut self,
        base: FormId,
        cell: CellHandle,
        transform: Transform,
        scale: f32,
    ) -> Result<ReferenceHandle> {
        let base_handle = self.form(base).ok_or(WorldError::StaleForm)?;
        let id = self.next_runtime_form_id();
        let form = self.add_form(id, RecordKind::Reference, 0)?;
        let data = ReferenceData {
            editor_id: None,
            base,
            transform,
            scale,
            initially_disabled: false,
            enable_parent: None,
            teleport: None,
            ..Default::default()
        };

        self.place_reference(form, base_handle, cell, data)
    }

    /// Allocates the next unused runtime FormID.
    fn next_runtime_form_id(&mut self) -> FormId {
        let mut raw = if self.runtime_form_cursor < RUNTIME_FORM_ID_BASE {
            RUNTIME_FORM_ID_BASE
        } else {
            self.runtime_form_cursor
        };

        loop {
            let id = FormId::from_raw(raw);
            let next = raw.wrapping_add(1);

            if self.form(id).is_none() {
                self.runtime_form_cursor = next;

                return id;
            }

            raw = if next < RUNTIME_FORM_ID_BASE {
                RUNTIME_FORM_ID_BASE
            } else {
                next
            };
        }
    }

    /// Removes a placed reference by FormID and reports whether it existed.
    pub fn delete_reference(&mut self, form: FormId) -> bool {
        let Some(handle) = self.form(form) else {
            return false;
        };
        let Some(reference) = self.reference_by_form(handle) else {
            return false;
        };

        self.remove_reference(reference).is_some()
    }

    /// Appends one form to a loaded `FLST` list.
    pub fn add_form_to_form_list(&mut self, list: FormId, form: FormId) -> bool {
        let Some(handle) = self.form(list) else {
            return false;
        };
        let Some(entry) = self.inventory.form_lists.get_mut(&handle) else {
            return false;
        };

        entry.forms.push(form);

        true
    }

    /// Appends one item entry to a loaded `LVLI` leveled list.
    pub fn add_leveled_item_entry(
        &mut self,
        list: FormId,
        level: i16,
        item: FormId,
        count: i16,
        health_percent: f32,
    ) -> bool {
        let Some(handle) = self.form(list) else {
            return false;
        };
        let Some(entry) = self.inventory.leveled_items.get_mut(&handle) else {
            return false;
        };

        entry.entries.push(LeveledItemEntry {
            level,
            item,
            count,
            owner: None,
            extra: 0,
            condition: Some(health_percent / 100.0),
        });

        true
    }

    /// Sets or clears one cell's public-place flag.
    pub fn set_cell_public(&mut self, cell: CellHandle, public: bool) -> bool {
        let Some(cell) = self.cells.get_mut(cell) else {
            return false;
        };
        let mut data = cell.data().clone();

        if public {
            data.named.flags |= 0x20;
        } else {
            data.named.flags &= !0x20;
        }

        cell.set_data(data);

        true
    }

    /// Returns references currently placed in one cell.
    #[must_use]
    pub fn cell_reference_forms(&self, cell: CellHandle) -> Vec<FormId> {
        let Some(cell) = self.cell(cell) else {
            return Vec::new();
        };

        cell.references()
            .iter()
            .filter_map(|handle| {
                let reference = self.reference(*handle)?;

                self.form_data(reference.form()).map(|form| form.id())
            })
            .collect()
    }

    /// Remaps one water type form to another.
    // TODO(#417): consume water type remaps when the renderer draws water types.
    pub fn set_water_remap(&mut self, source: FormId, target: FormId) -> bool {
        if !self.has_water_type(source) || !self.has_water_type(target) {
            return false;
        }

        self.water_remaps.insert(source, target);

        true
    }

    /// Returns the replacement form for a remapped water type.
    #[must_use]
    pub fn water_remap(&self, source: FormId) -> Option<FormId> {
        self.water_remaps.get(&source).copied()
    }

    /// Returns the effective position and rotation of a reference, with overrides.
    #[must_use]
    pub fn reference_transform(&self, form: FormId) -> Option<Transform> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;

        self.reference(reference)
            .map(|reference| reference.data().transform)
    }

    /// Returns a reference's original record transform.
    #[must_use]
    pub fn starting_transform(&self, form: FormId) -> Option<Transform> {
        self.reference_transform(form)
    }

    /// Returns a reference's effective scale from its record.
    #[must_use]
    pub fn reference_base_scale(&self, form: FormId) -> Option<f32> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;
        let reference = self.reference(reference)?;

        Some(reference.data().scale)
    }

    /// Returns a reference's base form ID.
    #[must_use]
    pub fn reference_base(&self, form: FormId) -> Option<FormId> {
        let handle = self.form(form)?;
        let reference = self.reference_by_form(handle)?;
        let reference = self.reference(reference)?;

        self.form_data(reference.base()).map(|form| form.id())
    }

    /// Returns the raw starting position of a placed reference.
    #[must_use]
    pub fn reference_starting_position(&self, form: FormId) -> Option<Position> {
        self.reference_transform(form)
            .map(|transform| transform.position)
    }

    /// Returns the raw starting rotation of a placed reference.
    #[must_use]
    pub fn reference_starting_rotation(&self, form: FormId) -> Option<Rotation> {
        self.reference_transform(form)
            .map(|transform| transform.rotation)
    }

    /// Removes a reference and its form header.
    pub fn remove_reference(
        &mut self,
        reference: ReferenceHandle,
    ) -> Option<crate::reference::Reference> {
        let (form, cell) = {
            let value = self.references.get(reference)?;

            (value.form(), value.cell())
        };

        self.unindex_reference(reference);

        if let Some(cell) = self.cells.get_mut(cell) {
            cell.remove(reference);
        }

        let value = self.references.remove(reference)?;

        if let Some(id) = self.form_data(value.form()).map(crate::form::Form::id) {
            self.reference_owner_overrides.remove(&id);
        }

        self.by_reference_form.remove(&value.form());
        self.remove_form(form);

        Some(value)
    }

    /// Removes a cell and cascades to its references.
    pub fn remove_cell(&mut self, cell: CellHandle) -> Option<crate::cell::Cell> {
        let (worldspace, references) = {
            let value = self.cells.get(cell)?;

            (value.worldspace(), value.references().to_vec())
        };

        for reference in &references {
            self.remove_reference_bucket(*reference, worldspace);
        }

        self.unindex_cell(cell);

        let value = self.cells.remove(cell)?;
        self.cell_owner_overrides.remove(&cell);
        self.cell_temp_public.remove(&cell);

        let form = value.form();

        self.by_cell_form.remove(&form);
        self.remove_form(form);

        for reference in references {
            if let Some(removed) = self.references.remove(reference) {
                if let Some(id) = self.form_data(removed.form()).map(crate::form::Form::id) {
                    self.reference_owner_overrides.remove(&id);
                }

                self.by_reference_form.remove(&removed.form());
                self.remove_form(removed.form());
            }
        }

        Some(value)
    }
}

/// Returns whether either cell name form matches a query ignoring ASCII case.
fn name_matches(editor_id: Option<&str>, name: Option<&str>, query: &str) -> bool {
    editor_id.is_some_and(|value| value.eq_ignore_ascii_case(query))
        || name.is_some_and(|value| value.eq_ignore_ascii_case(query))
}
