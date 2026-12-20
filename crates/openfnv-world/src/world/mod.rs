//! The runtime world: form headers, components, cells and references.

mod actor;
mod cells;
mod edit;
mod index;
pub(crate) mod weather;
pub use edit::settings::GameSettingChange;

use std::collections::HashMap;

use openfnv_core::{Arena, FormId};
use openfnv_data::{
    Cell as CellData, Climate, Furniture, GameSetting, Global, ImageSpace, ImageSpaceModifier,
    LandTexture, Landscape, Quest, RecordKind, Reference as ReferenceData, Region, Script, Static,
    StaticCollection, TextureSet, Weather, Worldspace,
};

use crate::cell::{Cell, CellHandle};
use crate::error::{Result, WorldError};
use crate::form::{Form, FormHandle};
use crate::reference::{Reference, ReferenceHandle};

/// Owns every arena and component table for one loaded game.
#[derive(Default)]
pub struct World {
    /// Every form header, including cells and references.
    pub(crate) forms: Arena<Form>,

    /// Resolved FormID to form header.
    by_form_id: HashMap<FormId, FormHandle>,

    /// Exterior grid coordinate to cells inserted there in load order.
    grid_cells: HashMap<(Option<FormHandle>, i32, i32), Vec<CellHandle>>,

    /// Cells grouped by worldspace in insertion order for window queries.
    worldspace_cells: HashMap<Option<FormHandle>, Vec<CellHandle>>,

    /// References bucketed by worldspace and grid cell of their position.
    reference_buckets: HashMap<(Option<FormHandle>, i32, i32), Vec<ReferenceHandle>>,

    /// Global forms indexed by their case-sensitive editor ID.
    globals_by_editor_id: HashMap<String, FormHandle>,

    /// Global forms in first-component insertion order.
    global_order: Vec<FormHandle>,

    /// Weather forms indexed by their case-insensitive editor ID.
    weathers_by_editor_id: HashMap<String, FormHandle>,

    /// Weather forms in first-component insertion order.
    weather_order: Vec<FormHandle>,

    /// Region forms in first-component insertion order.
    region_order: Vec<FormHandle>,

    /// Quest forms in first-component insertion order.
    quest_order: Vec<FormHandle>,

    /// Model paths for statics and doors, keyed by form.
    statics: HashMap<FormHandle, Static>,

    /// Furniture base data, keyed by form.
    furniture: HashMap<FormHandle, Furniture>,

    /// Static-collection parts, keyed by form.
    static_collections: HashMap<FormHandle, StaticCollection>,

    /// Climate link and name data, keyed by form.
    worldspaces: HashMap<FormHandle, Worldspace>,

    /// Colour tables, keyed by form.
    pub(crate) weathers: HashMap<FormHandle, Weather>,

    /// Weather list and timing, keyed by form.
    pub(crate) climates: HashMap<FormHandle, Climate>,

    /// Region polygons, keyed by form.
    pub(crate) regions: HashMap<FormHandle, Region>,

    /// Named scalar values, keyed by form.
    pub(crate) globals: HashMap<FormHandle, Global>,

    /// Engine and gameplay settings, keyed by editor ID.
    pub(crate) game_settings: HashMap<String, GameSetting>,

    /// Image-space modifier tracks, keyed by form.
    pub(crate) image_space_modifiers: HashMap<FormHandle, ImageSpaceModifier>,

    /// Base image-space parameter blocks, keyed by form.
    pub(crate) image_spaces: HashMap<FormHandle, ImageSpace>,

    /// Texture-set links, keyed by form.
    land_textures: HashMap<FormHandle, LandTexture>,

    /// Diffuse and normal paths, keyed by form.
    texture_sets: HashMap<FormHandle, TextureSet>,

    /// Inventory, form-list and leveled-list components.
    pub(crate) inventory: edit::items::InventoryComponents,

    /// Actor bases, factions, races, classes, perks and voice types.
    pub(crate) actors: actor::actors::ActorComponents,

    /// Compiled ObScript records, keyed by form.
    pub(crate) scripts: HashMap<FormHandle, Script>,

    /// Quest flags and attached script links, keyed by form.
    pub(crate) quests: HashMap<FormHandle, Quest>,

    /// Dialogue topics, responses and message boxes.
    pub(crate) dialogue: actor::dialogue::DialogueComponents,

    /// Cell arena; insertion order is load order.
    pub(crate) cells: Arena<Cell>,

    /// Prevents the same cell form from being added twice.
    by_cell_form: HashMap<FormHandle, CellHandle>,

    /// Lets [`Self::place_reference`] replace an existing placement.
    by_reference_form: HashMap<FormHandle, ReferenceHandle>,

    /// Reference arena; each cell keeps its own ordered subset.
    pub(crate) references: Arena<Reference>,

    /// Next raw FormID allocated for runtime-spawned references.
    runtime_form_cursor: u32,

    /// Runtime water-type remaps keyed by the original water form.
    water_remaps: HashMap<FormId, FormId>,

    /// Runtime reference owner overrides keyed by reference form.
    ///
    /// An outer entry with `None` clears the record owner instead of falling
    /// back to it.
    reference_owner_overrides: HashMap<FormId, Option<FormId>>,

    /// Runtime cell owner overrides keyed by cell handle.
    cell_owner_overrides: HashMap<CellHandle, FormId>,

    /// Temporary public-place state set by owner unlock side effects.
    cell_temp_public: HashMap<CellHandle, bool>,
}

impl World {
    /// Starts with no forms, cells or components; the loader fills it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one form to the world index; fails on duplicate IDs and keeps flags raw.
    pub fn add_form(&mut self, id: FormId, kind: RecordKind, flags: u32) -> Result<FormHandle> {
        if self.by_form_id.contains_key(&id) {
            return Err(WorldError::DuplicateForm { id });
        }

        let handle = self.forms.insert(Form::new(id, kind, flags));
        self.by_form_id.insert(id, handle);

        Ok(handle)
    }

    /// Accepts model-bearing object forms; rejects every other kind.
    pub fn set_static(&mut self, form: FormHandle, value: Static) -> Result<()> {
        let kind = self.forms.get(form).ok_or(WorldError::StaleForm)?.kind();

        if !matches!(
            kind,
            RecordKind::Static
                | RecordKind::Door
                | RecordKind::Activator
                | RecordKind::TalkingActivator
                | RecordKind::Terminal
                | RecordKind::PlaceableWater
                | RecordKind::Tree
        ) {
            return Err(WorldError::WrongKind {
                expected: RecordKind::Static,
                actual: kind,
            });
        }

        self.statics.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no static model component.
    #[must_use]
    pub fn static_data(&self, form: FormHandle) -> Option<&Static> {
        self.statics.get(&form)
    }

    /// Returns the model path carried by a base form, when one is decoded.
    ///
    /// Actor bases resolve their race parts separately, and static collections
    /// expand their parts rather than contributing one model.
    #[must_use]
    pub fn model_path(&self, form: FormHandle) -> Option<&str> {
        self.statics
            .get(&form)
            .and_then(|value| value.model.as_deref())
            .or_else(|| {
                self.furniture
                    .get(&form)
                    .and_then(|value| value.model.as_deref())
            })
            .or_else(|| {
                self.inventory
                    .items
                    .get(&form)
                    .and_then(|item| item.model())
            })
    }

    /// Requires a `FURN` form.
    pub fn set_furniture(&mut self, form: FormHandle, value: Furniture) -> Result<()> {
        self.require_kind(form, RecordKind::Furniture)?;
        self.furniture.insert(form, value);

        Ok(())
    }

    /// Returns a furniture record by form handle.
    #[must_use]
    pub fn furniture_data(&self, form: FormHandle) -> Option<&Furniture> {
        self.furniture.get(&form)
    }

    /// Returns a furniture record by resolved FormID.
    #[must_use]
    pub fn furniture_by_form(&self, form: FormId) -> Option<&Furniture> {
        self.form(form)
            .and_then(|handle| self.furniture.get(&handle))
    }

    /// Requires an `SCOL` form.
    pub fn set_static_collection(
        &mut self,
        form: FormHandle,
        value: StaticCollection,
    ) -> Result<()> {
        self.require_kind(form, RecordKind::StaticCollection)?;
        self.static_collections.insert(form, value);

        Ok(())
    }

    /// `None` when absent or when the form has another kind.
    #[must_use]
    pub fn static_collection_data(&self, form: FormHandle) -> Option<&StaticCollection> {
        self.static_collections.get(&form)
    }

    /// Requires a `WRLD` form.
    pub fn set_worldspace(&mut self, form: FormHandle, value: Worldspace) -> Result<()> {
        self.require_kind(form, RecordKind::Worldspace)?;
        self.worldspaces.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn worldspace_data(&self, form: FormHandle) -> Option<&Worldspace> {
        self.worldspaces.get(&form)
    }

    /// Requires an `LTEX` form.
    pub fn set_land_texture(&mut self, form: FormHandle, value: LandTexture) -> Result<()> {
        self.require_kind(form, RecordKind::LandTexture)?;
        self.land_textures.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn land_texture(&self, form: FormHandle) -> Option<&LandTexture> {
        self.land_textures.get(&form)
    }

    /// Requires a `TXST` form.
    pub fn set_texture_set(&mut self, form: FormHandle, value: TextureSet) -> Result<()> {
        self.require_kind(form, RecordKind::TextureSet)?;
        self.texture_sets.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn texture_set(&self, form: FormHandle) -> Option<&TextureSet> {
        self.texture_sets.get(&form)
    }

    /// Fails when the form already has a cell entry.
    ///
    /// The form must be a `CELL`; an exterior worldspace must be a `WRLD`.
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
        self.index_cell(cell);

        Ok(cell)
    }

    /// `None` for a stale handle.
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
            self.unindex_cell(existing);

            {
                let cell = self.cells.get_mut(existing).ok_or(WorldError::StaleCell)?;
                cell.set_data(data);
                cell.set_worldspace(worldspace);
            }

            self.index_cell(existing);

            return Ok(existing);
        }

        self.add_cell(form, data, worldspace)
    }

    /// `None` when the form is not a cell or has no cell entry.
    #[must_use]
    pub fn cell_by_form(&self, form: FormHandle) -> Option<CellHandle> {
        self.by_cell_form.get(&form).copied()
    }

    /// Looks the form up first, so an unknown FormID returns `None`.
    #[must_use]
    pub fn cell_by_id(&self, id: FormId) -> Option<CellHandle> {
        let form = self.form(id)?;

        self.cell_by_form(form)
    }

    /// Fails on a stale cell handle.
    pub fn set_landscape(&mut self, cell: CellHandle, value: Landscape) -> Result<()> {
        let target = self.cells.get_mut(cell).ok_or(WorldError::StaleCell)?;
        target.set_landscape(value);

        Ok(())
    }

    /// `None` for a stale handle or a cell without `LAND`.
    #[must_use]
    pub fn landscape(&self, cell: CellHandle) -> Option<&Landscape> {
        self.cells.get(cell)?.landscape()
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
        self.require_reference_kind(form)?;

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
            self.unindex_reference(existing);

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
            self.index_reference(existing);

            return Ok(existing);
        }

        let reference = self
            .references
            .insert(Reference::new(form, base, cell, data));
        self.by_reference_form.insert(form, reference);

        if let Some(cell) = self.cells.get_mut(cell) {
            cell.push(reference);
        }

        self.index_reference(reference);

        Ok(reference)
    }

    /// `None` when the form has no placed reference.
    #[must_use]
    pub fn reference_by_form(&self, form: FormHandle) -> Option<ReferenceHandle> {
        self.by_reference_form.get(&form).copied()
    }

    /// `None` for a stale handle.
    #[must_use]
    pub fn reference(&self, reference: ReferenceHandle) -> Option<&Reference> {
        self.references.get(reference)
    }

    /// Iterates references in insertion order.
    pub fn references(&self) -> impl Iterator<Item = (ReferenceHandle, &Reference)> {
        self.references.iter()
    }

    /// Keeps both cell lists in sync; fails on a stale reference or target.
    pub fn move_reference(&mut self, reference: ReferenceHandle, target: CellHandle) -> Result<()> {
        let current = self
            .references
            .get(reference)
            .map(Reference::cell)
            .ok_or(WorldError::StaleReference)?;

        if self.cells.get(target).is_none() {
            return Err(WorldError::StaleCell);
        }

        self.unindex_reference(reference);

        if let Some(cell) = self.cells.get_mut(current) {
            cell.remove(reference);
        }

        if let Some(value) = self.references.get_mut(reference) {
            value.set_cell(target);
        }

        if let Some(cell) = self.cells.get_mut(target) {
            cell.push(reference);
        }

        self.index_reference(reference);

        Ok(())
    }

    /// Also drops the ID index entry so the ID can be reused.
    fn remove_form(&mut self, form: FormHandle) -> Option<Form> {
        let value = self.forms.remove(form)?;
        self.by_form_id.remove(&value.id());

        Some(value)
    }

    /// Checks the cell kind and, when supplied, the worldspace kind.
    fn require_cell(&self, form: FormHandle, worldspace: Option<FormHandle>) -> Result<()> {
        self.require_kind(form, RecordKind::Cell)?;

        if let Some(worldspace) = worldspace {
            self.require_kind(worldspace, RecordKind::Worldspace)?;
        }

        Ok(())
    }
}
