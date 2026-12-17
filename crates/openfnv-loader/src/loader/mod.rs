//! Walks plugin records into the runtime world.

pub(crate) mod components;
pub(crate) mod group;

use openfnv_core::FormId;
use openfnv_data::{
    Cell, Climate, DataError, GameSetting, Global, ImageSpace, ImageSpaceModifier, LandTexture,
    Landscape, RecordKind, Reference, Region, Static, StaticCollection, TextureSet, Weather,
    Worldspace,
};
use openfnv_formats_esm::{LoadOrder, Plugin, PluginLibrary, PluginSet, RecordInfo};
use openfnv_world::{CellHandle, FormHandle, World};

use crate::error::{LoadError, Result};

/// Counts produced while loading.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LoadStats {
    /// References placed in a cell.
    pub references: usize,

    /// References skipped because their base form is missing.
    pub skipped_references: usize,

    /// Landscapes attached to cells.
    pub landscapes: usize,

    /// Landscapes skipped because the record could not be decoded.
    pub skipped_landscapes: usize,
}

/// Builds runtime worlds from plugin records.
pub struct Loader;

impl Loader {
    /// Loads one plugin into the world.
    ///
    /// Form headers are added first, then components, then references, so
    /// references can point at forms that appear later in the file.
    pub fn load(plugin: &Plugin, load_order: &LoadOrder, world: &mut World) -> Result<LoadStats> {
        for info in plugin.records() {
            Self::add_form(plugin, load_order, world, info)?;
        }

        let mut stats = LoadStats::default();

        for info in plugin.records() {
            Self::load_component(plugin, load_order, world, info, &mut stats)?;
        }

        for info in plugin.records() {
            Self::load_reference(plugin, load_order, world, info, &mut stats)?;
        }

        Ok(stats)
    }

    /// Loads every plugin in a set in load order.
    ///
    /// Override replacement across plugins is not part of this slice.
    pub fn load_set(set: &PluginSet, world: &mut World) -> Result<LoadStats> {
        let order = set.load_order();
        let plugins = set.plugins();

        Self::load_batch(world, plugins.len(), |index, world, stats| {
            Self::load_one(&plugins[index], order, world, stats)
        })
    }

    /// Loads every plugin library body one at a time in load order.
    ///
    /// Headers were already validated by [`PluginLibrary::open`], so each
    /// plugin body is opened only for its own pass and dropped before the next
    /// opens, keeping startup memory bounded by the largest plugin.
    pub fn load_library(library: &PluginLibrary, world: &mut World) -> Result<LoadStats> {
        let order = library.load_order();

        Self::load_batch(world, library.len(), |index, world, stats| {
            let plugin = library.open_index(index)?;
            Self::load_one(&plugin, order, world, stats)
        })
    }

    /// Runs one plugin-loading batch with a shared span and summary log.
    fn load_batch<F>(world: &mut World, count: usize, mut load: F) -> Result<LoadStats>
    where
        F: FnMut(usize, &mut World, &mut LoadStats) -> Result<()>,
    {
        let _span = tracing::info_span!("load_plugins").entered();
        let mut stats = LoadStats::default();

        for index in 0..count {
            load(index, world, &mut stats)?;
        }

        Self::log_stats(&stats);

        Ok(stats)
    }

    /// Loads one plugin and adds its counts to the accumulated batch stats.
    fn load_one(
        plugin: &Plugin,
        load_order: &LoadOrder,
        world: &mut World,
        stats: &mut LoadStats,
    ) -> Result<()> {
        let loaded = Self::load(plugin, load_order, world)?;
        stats.references += loaded.references;
        stats.skipped_references += loaded.skipped_references;
        stats.landscapes += loaded.landscapes;
        stats.skipped_landscapes += loaded.skipped_landscapes;

        Ok(())
    }

    /// Emits one batch summary after all plugins in a set finish loading.
    fn log_stats(stats: &LoadStats) {
        tracing::info!(
            references = stats.references,
            skipped_references = stats.skipped_references,
            landscapes = stats.landscapes,
            skipped_landscapes = stats.skipped_landscapes,
            "plugins loaded"
        );
    }

    /// Adds the form header for one record, reusing an existing header.
    fn add_form(
        plugin: &Plugin,
        load_order: &LoadOrder,
        world: &mut World,
        info: &RecordInfo,
    ) -> Result<FormHandle> {
        let id = Self::resolve(plugin, load_order, info.form_id)?;

        if let Some(form) = world.form(id) {
            return Ok(form);
        }

        let kind = RecordKind::from_signature(info.signature).unwrap_or(RecordKind::Other);

        Ok(world.add_form(id, kind, info.flags.raw())?)
    }

    /// Decodes the component for a supported record; unknown signatures are skipped.
    fn load_component(
        plugin: &Plugin,
        load_order: &LoadOrder,
        world: &mut World,
        info: &RecordInfo,
        stats: &mut LoadStats,
    ) -> Result<()> {
        let Some(kind) = RecordKind::from_signature(info.signature) else {
            return Ok(());
        };
        let id = Self::resolve(plugin, load_order, info.form_id)?;
        let form = world.form(id).ok_or(LoadError::MissingForm { form: id })?;

        match kind {
            RecordKind::Static | RecordKind::Door | RecordKind::Activator => {
                let subrecords = plugin.subrecords(info)?;
                let data = Static::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_static(form, data)?;
            }
            RecordKind::StaticCollection => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = StaticCollection::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                for part in &mut data.parts {
                    part.base = Self::resolve(plugin, load_order, part.base)?;
                }

                world.set_static_collection(form, data)?;
            }
            RecordKind::Worldspace => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = Worldspace::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                data.climate = Self::resolve_link(plugin, load_order, data.climate)?;
                data.image_space = Self::resolve_link(plugin, load_order, data.image_space)?;
                data.parent = Self::resolve_link(plugin, load_order, data.parent)?;

                world.set_worldspace(form, data)?;
            }
            RecordKind::Weather => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = Weather::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                for modifier in data.image_space_modifiers.iter_mut() {
                    if let Some(id) = *modifier {
                        *modifier = Some(Self::resolve(plugin, load_order, id)?);
                    }
                }

                for sound in &mut data.sounds {
                    sound.sound = Self::resolve(plugin, load_order, sound.sound)?;
                }

                world.set_weather(form, data)?;
            }
            RecordKind::Climate => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = Climate::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                components::resolve_weathers(plugin, load_order, &mut data.weathers)?;

                world.set_climate(form, data)?;
            }
            RecordKind::Global => {
                let subrecords = plugin.subrecords(info)?;
                let data = Global::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_global(form, data)?;
            }
            RecordKind::Region => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = Region::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                if let Some(worldspace) = data.worldspace {
                    data.worldspace = Some(Self::resolve(plugin, load_order, worldspace)?);
                }

                components::resolve_weathers(plugin, load_order, &mut data.weathers)?;

                world.set_region(form, data)?;
            }
            RecordKind::GameSetting => {
                let subrecords = plugin.subrecords(info)?;
                let data = GameSetting::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_game_setting(form, data)?;
            }
            RecordKind::ImageSpaceModifier => {
                let subrecords = plugin.subrecords(info)?;
                let data = ImageSpaceModifier::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_image_space_modifier(form, data)?;
            }
            RecordKind::ImageSpace => {
                let subrecords = plugin.subrecords(info)?;
                let data = ImageSpace::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_image_space(form, data)?;
            }
            RecordKind::Cell => {
                let subrecords = plugin.subrecords(info)?;
                let mut data = Cell::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;

                for region in &mut data.regions {
                    *region = Self::resolve(plugin, load_order, *region)?;
                }

                data.climate = Self::resolve_link(plugin, load_order, data.climate)?;
                data.image_space = Self::resolve_link(plugin, load_order, data.image_space)?;

                let worldspace = group::worldspace(plugin.groups(), info.group)
                    .map(|label| Self::resolve(plugin, load_order, label))
                    .transpose()?
                    .map(|worldspace| {
                        world.form(worldspace).ok_or(LoadError::MissingWorldspace {
                            cell: id,
                            worldspace,
                        })
                    })
                    .transpose()?;
                world.upsert_cell(form, data, worldspace)?;
            }
            RecordKind::Landscape => {
                let cell = Self::cell_of(plugin, load_order, world, id, info.group)?;
                let Ok(subrecords) = plugin.subrecords(info) else {
                    stats.skipped_landscapes += 1;

                    return Ok(());
                };
                let Ok(data) = Landscape::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                ) else {
                    stats.skipped_landscapes += 1;

                    return Ok(());
                };
                let data = components::resolve_landscape(plugin, load_order, data)?;
                world.set_landscape(cell, data)?;
                stats.landscapes += 1;
            }
            RecordKind::LandTexture => {
                let subrecords = plugin.subrecords(info)?;
                let data = LandTexture::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                let data = LandTexture {
                    texture_set: data
                        .texture_set
                        .map(|id| Self::resolve(plugin, load_order, id))
                        .transpose()?,
                    ..data
                };
                world.set_land_texture(form, data)?;
            }
            RecordKind::TextureSet => {
                let subrecords = plugin.subrecords(info)?;
                let data = TextureSet::decode(
                    subrecords
                        .iter()
                        .map(|item| (item.signature(), item.data())),
                )?;
                world.set_texture_set(form, data)?;
            }
            RecordKind::Script => {
                let data = components::decode_script(plugin, load_order, info)?;
                world.set_script(form, data)?;
            }
            RecordKind::Quest => {
                let data = components::decode_quest(plugin, load_order, info)?;
                world.set_quest(form, data)?;
            }
            RecordKind::Reference => {}
            RecordKind::Other => {}
        }

        Ok(())
    }

    /// Decodes and places one reference.
    ///
    /// References with no base form or transform are counted as skips, not errors.
    fn load_reference(
        plugin: &Plugin,
        load_order: &LoadOrder,
        world: &mut World,
        info: &RecordInfo,
        stats: &mut LoadStats,
    ) -> Result<()> {
        if RecordKind::from_signature(info.signature) != Some(RecordKind::Reference) {
            return Ok(());
        }

        let id = Self::resolve(plugin, load_order, info.form_id)?;
        let cell = Self::cell_of(plugin, load_order, world, id, info.group)?;
        let subrecords = plugin.subrecords(info)?;
        let mut data = match Reference::decode(
            info.flags,
            subrecords
                .iter()
                .map(|item| (item.signature(), item.data())),
        ) {
            Ok(data) => data,
            Err(DataError::MissingBase | DataError::MissingTransform) => {
                stats.skipped_references += 1;

                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        let base_id = Self::resolve(plugin, load_order, data.base)?;
        let Some(base) = world.form(base_id) else {
            stats.skipped_references += 1;

            return Ok(());
        };

        data.base = base_id;

        if let Some(parent) = &mut data.enable_parent {
            parent.parent = Self::resolve(plugin, load_order, parent.parent)?;
        }

        let form = world.form(id).ok_or(LoadError::MissingForm { form: id })?;

        if let Some(teleport) = &mut data.teleport {
            teleport.door = Self::resolve(plugin, load_order, teleport.door)?;
        }

        world.place_reference(form, base, cell, data)?;

        stats.references += 1;

        Ok(())
    }

    /// Returns the cell that owns a child record.
    fn cell_of(
        plugin: &Plugin,
        load_order: &LoadOrder,
        world: &World,
        id: FormId,
        group_index: Option<usize>,
    ) -> Result<CellHandle> {
        let cell_label = group::cell(plugin.groups(), group_index)
            .ok_or(LoadError::MissingCellGroup { record: id })?;
        let cell_id = Self::resolve(plugin, load_order, cell_label)?;

        world
            .cell_by_id(cell_id)
            .ok_or(LoadError::MissingCell { cell: cell_id })
    }

    /// Resolves an optional file-local FormID link.
    fn resolve_link(
        plugin: &Plugin,
        load_order: &LoadOrder,
        id: Option<FormId>,
    ) -> Result<Option<FormId>> {
        id.map(|id| Self::resolve(plugin, load_order, id))
            .transpose()
    }

    /// Resolves a file-local FormID through the load order.
    pub(crate) fn resolve(plugin: &Plugin, load_order: &LoadOrder, id: FormId) -> Result<FormId> {
        let resolved = load_order.resolve(plugin.name(), &plugin.header().masters, id)?;

        Ok(FormId::from_parts(
            resolved.plugin_id(),
            resolved.object_id(),
        ))
    }
}
