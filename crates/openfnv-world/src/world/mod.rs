//! The runtime world: form headers, components, cells and references.

mod actor;
mod cells;
mod edit;
mod index;
mod stores;
pub(crate) mod weather;
pub use edit::settings::{GameSettingChange, GameSettingEditorId};

use std::collections::HashMap;

use openfnv_core::FormId;
use openfnv_data::{
    Cell as CellData, Climate, GameSetting, Global, ImageSpace, ImageSpaceModifier, LandTexture,
    Landscape, Quest, RecordKind, Reference as ReferenceData, Region, Script, Static,
    StaticCollection, TextureSet, Weather, Worldspace,
};

use crate::cell::{Cell, CellHandle, CellLink};
use crate::error::{Result, WorldError};
use crate::form::{Form, FormHandle};
use crate::reference::{Reference, ReferenceHandle, ReferenceLink};
use stores::{CellStore, FormStore, ReferenceStore};

pub use actor::actors::{PlayableRace, TraitPerk};
pub use actor::scripting::{QuestRecord, StartGameScript};
pub use cells::region::RegionHit;
pub use index::records::FormEntry;
pub(crate) use index::records::GridKey;
pub use weather::{GlobalRecord, WeatherRecord};

/// One cell handle paired with its stored state in the world arena.
#[derive(Clone, Copy)]
pub struct CellEntry<'a> {
    /// Handle identifying the cell in the world arena.
    pub link: CellLink,

    /// Cell state referenced by `handle`.
    pub cell: &'a Cell,
}
impl std::ops::Deref for CellEntry<'_> {
    type Target = CellLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for CellEntry<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

/// One reference handle paired with its stored state in the world arena.
#[derive(Clone, Copy)]
pub struct ReferenceEntry<'a> {
    /// Handle identifying the reference in the world arena.
    pub link: ReferenceLink,

    /// Reference state referenced by `handle`.
    pub reference: &'a Reference,
}
impl std::ops::Deref for ReferenceEntry<'_> {
    type Target = ReferenceLink;

    fn deref(&self) -> &Self::Target {
        &self.link
    }
}

impl std::ops::DerefMut for ReferenceEntry<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.link
    }
}

/// Static, collection, worldspace, texture and region tables keyed by form.
#[derive(Default)]
pub(crate) struct WorldRecordStore {
    /// Model paths for statics and doors, keyed by form.
    pub(crate) statics: HashMap<FormHandle, Static>,

    /// Static-collection parts, keyed by form.
    pub(crate) static_collections: HashMap<FormHandle, StaticCollection>,

    /// Climate link and name data, keyed by form.
    pub(crate) worldspaces: HashMap<FormHandle, Worldspace>,

    /// Texture-set links, keyed by form.
    pub(crate) land_textures: HashMap<FormHandle, LandTexture>,

    /// Diffuse and normal paths, keyed by form.
    pub(crate) texture_sets: HashMap<FormHandle, TextureSet>,

    /// Region polygons, keyed by form.
    pub(crate) regions: HashMap<FormHandle, Region>,

    /// Region forms in first-component insertion order.
    pub(crate) region_order: Vec<FormHandle>,
}

/// Runtime form identifiers, water remaps and ownership overrides.
#[derive(Default)]
pub(crate) struct WorldRuntime {
    /// Next raw FormID allocated for runtime-spawned references.
    pub(crate) runtime_form_cursor: u32,

    /// Runtime water-type remaps keyed by the original water form.
    pub(crate) water_remaps: HashMap<FormId, FormId>,

    /// Runtime reference owner overrides keyed by reference form.
    ///
    /// An outer entry with `None` clears the record owner instead of falling
    /// back to it.
    pub(crate) reference_owner_overrides: HashMap<FormId, Option<FormId>>,

    /// Runtime cell owner overrides keyed by cell handle.
    pub(crate) cell_owner_overrides: HashMap<CellHandle, FormId>,

    /// Temporary public-place state set by owner unlock side effects.
    pub(crate) cell_temp_public: HashMap<CellHandle, bool>,
}

/// Weather, climate, image-space and region selection component tables.
#[derive(Default)]
pub(crate) struct WeatherStore {
    /// Weather forms indexed by their case-insensitive editor ID.
    pub(crate) weathers_by_editor_id: HashMap<String, FormHandle>,

    /// Weather forms in first-component insertion order.
    pub(crate) weather_order: Vec<FormHandle>,

    /// Colour tables, keyed by form.
    pub(crate) weathers: HashMap<FormHandle, Weather>,

    /// Weather list and timing, keyed by form.
    pub(crate) climates: HashMap<FormHandle, Climate>,

    /// Image-space modifier tracks, keyed by form.
    pub(crate) image_space_modifiers: HashMap<FormHandle, ImageSpaceModifier>,

    /// Base image-space parameter blocks, keyed by form.
    pub(crate) image_spaces: HashMap<FormHandle, ImageSpace>,
}

/// Global variables and game settings indexed by editor ID and form.
#[derive(Default)]
pub(crate) struct GlobalStore {
    /// Global forms indexed by their case-sensitive editor ID.
    pub(crate) globals_by_editor_id: HashMap<String, FormHandle>,

    /// Global forms in first-component insertion order.
    pub(crate) global_order: Vec<FormHandle>,

    /// Named scalar values, keyed by form.
    pub(crate) globals: HashMap<FormHandle, Global>,

    /// Engine and gameplay settings, keyed by editor ID.
    pub(crate) game_settings: HashMap<String, GameSetting>,
}

/// Script and quest component tables keyed by form.
#[derive(Default)]
pub(crate) struct QuestStore {
    /// Compiled ObScript records, keyed by form.
    pub(crate) scripts: HashMap<FormHandle, Script>,

    /// Quest flags and attached script links, keyed by form.
    pub(crate) quests: HashMap<FormHandle, Quest>,

    /// Quest forms in first-component insertion order.
    pub(crate) quest_order: Vec<FormHandle>,
}

/// Owns every arena and component table for one loaded game.
#[derive(Default)]
pub struct World {
    /// Indexed form headers and FormID lookup.
    forms: FormStore,

    /// Indexed cells, form lookup and spatial windows.
    cells: CellStore,

    /// Indexed references, form lookup and spatial buckets.
    references: ReferenceStore,

    /// Static, collection, worldspace, texture and region tables.
    pub(crate) records: WorldRecordStore,

    /// Runtime form identifiers, remaps and ownership overrides.
    pub(crate) runtime: WorldRuntime,

    /// Weather, climate and image-space component tables.
    pub(crate) weather_store: WeatherStore,

    /// Global variables and game settings.
    pub(crate) global_store: GlobalStore,

    /// Script and quest component tables.
    pub(crate) quest_store: QuestStore,

    /// Inventory, form-list and leveled-list components.
    pub(crate) inventory: edit::items::InventoryComponents,

    /// Actor bases, factions, races, classes, perks and voice types.
    pub(crate) actors: actor::actors::ActorComponents,

    /// Dialogue topics, responses and message boxes.
    pub(crate) dialogue: actor::dialogue::DialogueComponents,
}

impl World {
    /// Starts with no forms, cells or components; the loader fills it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one form to the world index; fails on duplicate IDs and keeps flags raw.
    pub fn add_form(&mut self, id: FormId, kind: RecordKind, flags: u32) -> Result<FormHandle> {
        self.forms.add(id, kind, flags)
    }

    /// Accepts `STAT`, `MSTT`, `DOOR` and `ACTI` forms; rejects every other kind.
    pub fn set_static(&mut self, form: FormHandle, value: Static) -> Result<()> {
        let kind = self.forms.get(form).ok_or(WorldError::StaleForm)?.kind();

        if !matches!(
            kind,
            RecordKind::Static | RecordKind::Door | RecordKind::Activator
        ) {
            return Err(WorldError::WrongKind {
                expected: RecordKind::Static,
                actual: kind,
            });
        }

        self.records.statics.insert(form, value);

        Ok(())
    }

    /// `None` when the form has no static, door or activator model.
    #[must_use]
    pub fn static_data(&self, form: FormHandle) -> Option<&Static> {
        self.records.statics.get(&form)
    }

    /// Requires an `SCOL` form.
    pub fn set_static_collection(
        &mut self,
        form: FormHandle,
        value: StaticCollection,
    ) -> Result<()> {
        self.require_kind(form, RecordKind::StaticCollection)?;
        self.records.static_collections.insert(form, value);

        Ok(())
    }

    /// `None` when absent or when the form has another kind.
    #[must_use]
    pub fn static_collection_data(&self, form: FormHandle) -> Option<&StaticCollection> {
        self.records.static_collections.get(&form)
    }

    /// Requires a `WRLD` form.
    pub fn set_worldspace(&mut self, form: FormHandle, value: Worldspace) -> Result<()> {
        self.require_kind(form, RecordKind::Worldspace)?;
        self.records.worldspaces.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn worldspace_data(&self, form: FormHandle) -> Option<&Worldspace> {
        self.records.worldspaces.get(&form)
    }

    /// Requires an `LTEX` form.
    pub fn set_land_texture(&mut self, form: FormHandle, value: LandTexture) -> Result<()> {
        self.require_kind(form, RecordKind::LandTexture)?;
        self.records.land_textures.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn land_texture(&self, form: FormHandle) -> Option<&LandTexture> {
        self.records.land_textures.get(&form)
    }

    /// Requires a `TXST` form.
    pub fn set_texture_set(&mut self, form: FormHandle, value: TextureSet) -> Result<()> {
        self.require_kind(form, RecordKind::TextureSet)?;
        self.records.texture_sets.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn texture_set(&self, form: FormHandle) -> Option<&TextureSet> {
        self.records.texture_sets.get(&form)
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

        let Some(cell) = self.cells.add(form, data, worldspace) else {
            let id = self.forms.get(form).ok_or(WorldError::StaleForm)?.id();

            return Err(WorldError::DuplicateCell { id });
        };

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

        if let Some(existing) = self.cells.handle(form) {
            self.cells.update_existing(existing, data, worldspace)?;

            return Ok(existing);
        }

        self.add_cell(form, data, worldspace)
    }

    /// `None` when the form is not a cell or has no cell entry.
    #[must_use]
    pub fn cell_by_form(&self, form: FormHandle) -> Option<CellHandle> {
        self.cells.handle(form)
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
    pub fn cells(&self) -> impl Iterator<Item = CellEntry<'_>> {
        self.cells.iter().map(|entry| CellEntry {
            link: CellLink::new(entry.handle),
            cell: entry.value.get(),
        })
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

        self.references
            .place(&mut self.cells, form, base, cell, data)
    }

    /// `None` when the form has no placed reference.
    #[must_use]
    pub fn reference_by_form(&self, form: FormHandle) -> Option<ReferenceHandle> {
        self.references.handle(form)
    }

    /// `None` for a stale handle.
    #[must_use]
    pub fn reference(&self, reference: ReferenceHandle) -> Option<&Reference> {
        self.references.get(reference)
    }

    /// Iterates references in insertion order.
    pub fn references(&self) -> impl Iterator<Item = ReferenceEntry<'_>> {
        self.references.iter().map(|entry| ReferenceEntry {
            link: ReferenceLink::new(entry.handle),
            reference: entry.value.get(),
        })
    }

    /// Keeps both cell lists in sync; fails on a stale reference or target.
    pub fn move_reference(&mut self, reference: ReferenceHandle, target: CellHandle) -> Result<()> {
        self.references
            .move_reference(&mut self.cells, reference, target)
    }

    /// Also drops the ID index entry so the ID can be reused.
    fn remove_form(&mut self, form: FormHandle) -> Option<Form> {
        self.forms.remove_form(form)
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
