//! Walks plugin records into the runtime world.

mod component;
pub(crate) mod components;
mod deferred;
pub(crate) mod group;

pub use deferred::{DeferredCellWorker, DeferredCells, DeferredLoad};

use openfnv_core::FormId;
use openfnv_data::RecordKind;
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

    /// Indexes the library eagerly but defers each cell's terrain and references.
    ///
    /// Form headers, load order, FormID resolution, shared components and cell
    /// metadata stay eager, matching [`Self::load_library`]. Landscapes and
    /// placed references are recorded as record ranges and materialised when
    /// [`DeferredCells::ensure_window`] first needs their cell.
    pub fn load_library_deferred(
        library: PluginLibrary,
        world: &mut World,
    ) -> Result<DeferredLoad> {
        DeferredCells::load_library(library, world)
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
        let mut context = component::ComponentLoad {
            plugin,
            load_order,
            world,
            info,
            form,
            id,
            stats,
        };

        component::load(&mut context, kind)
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
        if !RecordKind::from_signature(info.signature).is_some_and(RecordKind::is_reference) {
            return Ok(());
        }

        let id = Self::resolve(plugin, load_order, info.form_id)?;
        let cell = Self::cell_of(plugin, load_order, world, id, info.group)?;
        let subrecords = plugin.subrecords(info)?;
        let Some(data) = components::decode_reference(info, &subrecords, |link| {
            Self::resolve(plugin, load_order, link)
        })?
        else {
            stats.skipped_references += 1;

            return Ok(());
        };
        let Some(base) = world.form(data.base) else {
            stats.skipped_references += 1;

            return Ok(());
        };
        let form = world.form(id).ok_or(LoadError::MissingForm { form: id })?;

        world.place_reference(form, base, cell, data)?;

        stats.references += 1;

        Ok(())
    }

    /// Returns the cell that owns a child record.
    pub(crate) fn cell_of(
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

    /// Resolves a file-local FormID through the load order.
    pub(crate) fn resolve(plugin: &Plugin, load_order: &LoadOrder, id: FormId) -> Result<FormId> {
        let resolved = load_order.resolve(plugin.name(), &plugin.header().masters, id)?;

        Ok(FormId::from_parts(
            resolved.plugin_id(),
            resolved.object_id(),
        ))
    }
}
