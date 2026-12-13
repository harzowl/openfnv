//! The runtime world: form headers, components, cells and references.

use std::collections::HashMap;

use openfnv_core::{Arena, FormId};
use openfnv_data::{
    CELL_SIZE, Cell as CellData, Climate, Global, LandTexture, Landscape, RecordKind,
    Reference as ReferenceData, Rotation, Static, StaticCollection, TextureSet, Vector3, Weather,
    Worldspace,
};

use crate::cell::{Cell, CellHandle, Spawn};
use crate::error::{Result, WorldError};
use crate::form::{Form, FormHandle};
use crate::reference::{Reference, ReferenceHandle};

/// Exterior cells loaded on each side of the player cell.
///
/// The retail `uGridsToLoad` default of 5 gives a 5 by 5 window.
// TODO(#211): read uGridsToLoad from the retail INI.
pub const DEFAULT_CELL_RADIUS: i32 = 2;

/// The runtime world.
#[derive(Default)]
pub struct World {
    /// Every form header, including cells and references.
    forms: Arena<Form>,

    /// Resolved FormID to form header.
    by_form_id: HashMap<FormId, FormHandle>,

    /// Static components.
    statics: HashMap<FormHandle, Static>,

    /// Static-collection components.
    static_collections: HashMap<FormHandle, StaticCollection>,

    /// Worldspace components.
    worldspaces: HashMap<FormHandle, Worldspace>,

    /// Weather components.
    pub(crate) weathers: HashMap<FormHandle, Weather>,

    /// Climate components.
    pub(crate) climates: HashMap<FormHandle, Climate>,

    /// Game-global components.
    pub(crate) globals: HashMap<FormHandle, Global>,

    /// Landscape texture components.
    land_textures: HashMap<FormHandle, LandTexture>,

    /// Texture set components.
    texture_sets: HashMap<FormHandle, TextureSet>,

    /// Cells.
    cells: Arena<Cell>,

    /// Cell form to cell data.
    by_cell_form: HashMap<FormHandle, CellHandle>,

    /// Reference form to reference data.
    by_reference_form: HashMap<FormHandle, ReferenceHandle>,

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

    /// Returns the cell at one exterior grid coordinate.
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

    /// Sets a static-collection component.
    pub fn set_static_collection(
        &mut self,
        form: FormHandle,
        value: StaticCollection,
    ) -> Result<()> {
        self.require_kind(form, RecordKind::StaticCollection)?;
        self.static_collections.insert(form, value);

        Ok(())
    }

    /// Returns a static-collection component.
    #[must_use]
    pub fn static_collection_data(&self, form: FormHandle) -> Option<&StaticCollection> {
        self.static_collections.get(&form)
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

    /// Sets a landscape texture component.
    pub fn set_land_texture(&mut self, form: FormHandle, value: LandTexture) -> Result<()> {
        self.require_kind(form, RecordKind::LandTexture)?;
        self.land_textures.insert(form, value);

        Ok(())
    }

    /// Returns a landscape texture component.
    #[must_use]
    pub fn land_texture(&self, form: FormHandle) -> Option<&LandTexture> {
        self.land_textures.get(&form)
    }

    /// Sets a texture set component.
    pub fn set_texture_set(&mut self, form: FormHandle, value: TextureSet) -> Result<()> {
        self.require_kind(form, RecordKind::TextureSet)?;
        self.texture_sets.insert(form, value);

        Ok(())
    }

    /// Returns a texture set component.
    #[must_use]
    pub fn texture_set(&self, form: FormHandle) -> Option<&TextureSet> {
        self.texture_sets.get(&form)
    }

    /// Adds a cell and returns its handle.
    pub fn add_cell(
        &mut self,
        form: FormHandle,
        data: CellData,
        worldspace: Option<FormHandle>,
    ) -> Result<CellHandle> {
        self.require_cell(form, worldspace)?;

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

    /// Adds or replaces a cell, keeping its reference list.
    pub fn upsert_cell(
        &mut self,
        form: FormHandle,
        data: CellData,
        worldspace: Option<FormHandle>,
    ) -> Result<CellHandle> {
        self.require_cell(form, worldspace)?;

        if let Some(existing) = self.by_cell_form.get(&form).copied() {
            let cell = self.cells.get_mut(existing).ok_or(WorldError::StaleCell)?;
            cell.set_data(data);
            cell.set_worldspace(worldspace);

            return Ok(existing);
        }

        self.add_cell(form, data, worldspace)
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

    /// Sets a cell's decoded landscape.
    pub fn set_landscape(&mut self, cell: CellHandle, value: Landscape) -> Result<()> {
        let target = self.cells.get_mut(cell).ok_or(WorldError::StaleCell)?;
        target.set_landscape(value);

        Ok(())
    }

    /// Returns a cell's decoded landscape.
    #[must_use]
    pub fn landscape(&self, cell: CellHandle) -> Option<&Landscape> {
        self.cells.get(cell)?.landscape()
    }

    /// Sets a cell's preferred entry pose.
    pub fn set_spawn(&mut self, cell: CellHandle, spawn: Spawn) -> Result<()> {
        let target = self.cells.get_mut(cell).ok_or(WorldError::StaleCell)?;
        target.set_spawn(spawn);

        Ok(())
    }

    /// Returns a cell's preferred entry pose.
    #[must_use]
    pub fn spawn(&self, cell: CellHandle) -> Option<Spawn> {
        self.cells.get(cell)?.spawn()
    }

    /// Returns the marker pose, or the cell centre at the terrain height.
    ///
    /// Cells without a marker or a landscape have no entry pose. The centre
    /// fallback is temporary; see #134.
    #[must_use]
    pub fn entry_spawn(&self, cell: CellHandle) -> Option<Spawn> {
        let cell = self.cells.get(cell)?;

        if let Some(spawn) = cell.spawn() {
            return Some(spawn);
        }

        let grid = cell.grid()?;
        let heights = cell.landscape()?.heights.as_ref()?;
        let half = CELL_SIZE / 2.0;
        let height = heights.sample(half, half)?;

        Some(Spawn {
            position: Vector3 {
                x: grid.x as f32 * CELL_SIZE + half,
                y: grid.y as f32 * CELL_SIZE + half,
                z: height,
            },
            rotation: Rotation::default(),
        })
    }

    /// Iterates cells in insertion order.
    pub fn cells(&self) -> impl Iterator<Item = (CellHandle, &Cell)> {
        self.cells.iter()
    }

    /// Places a reference in a cell, replacing an existing reference form.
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

        if let Some(existing) = self.by_reference_form.get(&form).copied() {
            let previous = self.references.get(existing).map(Reference::cell);

            if previous != Some(cell) {
                if let Some(previous) = previous.and_then(|value| self.cells.get_mut(value)) {
                    previous.remove(existing);
                }

                if let Some(target) = self.cells.get_mut(cell) {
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

            return Ok(existing);
        }

        let reference = self
            .references
            .insert(Reference::new(form, base, cell, data));
        self.by_reference_form.insert(form, reference);

        if let Some(cell) = self.cells.get_mut(cell) {
            cell.push(reference);
        }

        Ok(reference)
    }

    /// Returns the reference for a form header.
    #[must_use]
    pub fn reference_by_form(&self, form: FormHandle) -> Option<ReferenceHandle> {
        self.by_reference_form.get(&form).copied()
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
        self.by_reference_form.remove(&value.form());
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

    /// Requires a cell form and an optional worldspace form.
    fn require_cell(&self, form: FormHandle, worldspace: Option<FormHandle>) -> Result<()> {
        self.require_kind(form, RecordKind::Cell)?;

        if let Some(worldspace) = worldspace {
            self.require_kind(worldspace, RecordKind::Worldspace)?;
        }

        Ok(())
    }

    /// Requires a live form of one kind.
    pub(crate) fn require_kind(&self, form: FormHandle, expected: RecordKind) -> Result<()> {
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
