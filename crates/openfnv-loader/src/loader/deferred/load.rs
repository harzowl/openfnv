//! Deferred library indexing and cell-record materialisation.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_esm::{PluginLibrary, PluginRecordSource, RecordInfo};
use openfnv_world::{CellHandle, World};

use crate::LoadStats;
use crate::error::{LoadError, Result};
use crate::loader::components;
use crate::loader::group;

use super::{DeferredCells, DeferredKind, RecordOutcome};

/// Resolves a file-local FormID using a library and plugin index.
fn resolve_library(library: &PluginLibrary, plugin: usize, id: FormId) -> Result<FormId> {
    let resolved = library.resolve(plugin, id)?;

    Ok(FormId::from_parts(
        resolved.plugin_id(),
        resolved.object_id(),
    ))
}

/// Resolves the cell handle and resolved FormID owning a child record.
fn cell_of_library(
    plugin: &openfnv_formats_esm::Plugin,
    library: &PluginLibrary,
    plugin_index: usize,
    world: &World,
    id: FormId,
    group_index: Option<usize>,
) -> Result<(CellHandle, FormId)> {
    let cell_label = group::cell(plugin.groups(), group_index)
        .ok_or(LoadError::MissingCellGroup { record: id })?;
    let cell_id = resolve_library(library, plugin_index, cell_label)?;
    let cell = world
        .cell_by_id(cell_id)
        .ok_or(LoadError::MissingCell { cell: cell_id })?;

    Ok((cell, cell_id))
}

impl DeferredCells {
    /// Indexes the library eagerly while recording per-cell payload ranges.
    pub(crate) fn load_library(
        library: PluginLibrary,
        world: &mut World,
    ) -> Result<(Self, LoadStats)> {
        let _span = tracing::info_span!("load_plugins").entered();
        let plugin_count = library.len();
        let mut deferred = Self::new(library);
        let mut stats = LoadStats::default();

        for index in 0..plugin_count {
            let plugin = deferred.library().open_index(index)?;

            for info in plugin.records() {
                let id = resolve_library(deferred.library(), index, info.form_id)?;
                let new_form = world.form(id).is_none();
                crate::loader::Loader::add_form(
                    &plugin,
                    deferred.library().load_order(),
                    world,
                    info,
                )?;

                if new_form {
                    deferred.note_form(id, index);
                }
            }

            deferred.scan_components(&plugin, index, world, &mut stats)?;
            deferred.scan_references(&plugin, index, world)?;
        }

        crate::loader::Loader::log_stats(&stats);
        tracing::info!(
            deferred_records = deferred.pending_records(),
            "cell payload deferred"
        );

        Ok((deferred, stats))
    }

    /// Scans one plugin body's shared components and queues landscapes.
    fn scan_components(
        &mut self,
        plugin: &openfnv_formats_esm::Plugin,
        index: usize,
        world: &mut World,
        stats: &mut LoadStats,
    ) -> Result<()> {
        for info in plugin.records() {
            let Some(kind) = RecordKind::from_signature(info.signature) else {
                continue;
            };
            let id = resolve_library(&self.library, index, info.form_id)?;

            match kind {
                RecordKind::Reference => {}
                RecordKind::Landscape => {
                    let (_, cell_id) =
                        cell_of_library(plugin, &self.library, index, world, id, info.group)?;
                    self.record_landscape(index, *info, cell_id, id);
                }
                _ => crate::loader::Loader::load_component(
                    plugin,
                    self.library.load_order(),
                    world,
                    info,
                    stats,
                )?,
            }
        }

        Ok(())
    }

    /// Scans one plugin body's reference placements and queues them.
    fn scan_references(
        &mut self,
        plugin: &openfnv_formats_esm::Plugin,
        index: usize,
        world: &World,
    ) -> Result<()> {
        for info in plugin.records() {
            if RecordKind::from_signature(info.signature) != Some(RecordKind::Reference) {
                continue;
            }

            let id = resolve_library(&self.library, index, info.form_id)?;
            let (_, cell_id) =
                cell_of_library(plugin, &self.library, index, world, id, info.group)?;
            let persistent = group::persistent(plugin.groups(), info.group);
            self.record_reference(index, *info, cell_id, id, persistent);
        }

        Ok(())
    }

    /// Decodes one batch of deferred records and applies them in load order.
    pub(super) fn load_records(&mut self, world: &mut World, pending: &[usize]) -> Result<()> {
        let mut sources: Vec<Option<PluginRecordSource>> =
            (0..self.library.len()).map(|_| None).collect();
        let _span = tracing::trace_span!(
            "decode_cell_payload",
            records = pending.len(),
            references = tracing::field::Empty,
            landscapes = tracing::field::Empty
        )
        .entered();
        let mut references = 0usize;
        let mut landscapes = 0usize;

        for &index in pending {
            let record = &self.records[index];

            if record.kind == DeferredKind::Reference
                && self.latest_references.get(&record.form) != Some(&index)
            {
                continue;
            }

            let plugin = record.plugin;

            if sources[plugin].is_none() {
                sources[plugin] = Some(self.library.open_record_source(plugin)?);
            }

            let Some(source) = sources[plugin].as_mut() else {
                continue;
            };
            let kind = record.kind;
            let cell_id = record.cell;
            let form_id = record.form;
            let info = record.info;

            let outcome = match kind {
                DeferredKind::Landscape => {
                    self.load_landscape(world, source, plugin, &info, cell_id)?
                }
                DeferredKind::Reference => {
                    self.load_reference(world, source, plugin, &info, cell_id, form_id)?
                }
            };

            match (outcome, kind) {
                (RecordOutcome::Placed, DeferredKind::Landscape) => landscapes += 1,
                (RecordOutcome::Placed, DeferredKind::Reference) => references += 1,
                (RecordOutcome::SkippedLandscape, _) => self.stats.skipped_landscapes += 1,
                (RecordOutcome::SkippedReference, _) => self.stats.skipped_references += 1,
            }
        }

        self.stats.references += references;
        self.stats.landscapes += landscapes;
        _span.record("references", references);
        _span.record("landscapes", landscapes);

        Ok(())
    }

    /// Decodes and attaches one landscape, counting corrupt streams as skips.
    fn load_landscape(
        &self,
        world: &mut World,
        source: &mut PluginRecordSource,
        plugin: usize,
        info: &RecordInfo,
        cell_id: FormId,
    ) -> Result<RecordOutcome> {
        let subrecords = match source.subrecords(info) {
            Ok(subrecords) => subrecords,
            Err(_) => return Ok(RecordOutcome::SkippedLandscape),
        };
        let Some(data) = components::decode_landscape(&subrecords) else {
            return Ok(RecordOutcome::SkippedLandscape);
        };
        let data = components::resolve_landscape_with(data, |id| {
            resolve_library(&self.library, plugin, id)
        })?;
        let cell = world
            .cell_by_id(cell_id)
            .ok_or(LoadError::MissingCell { cell: cell_id })?;
        world.set_landscape(cell, data)?;

        Ok(RecordOutcome::Placed)
    }

    /// Decodes and places one reference when its base was available eagerly.
    fn load_reference(
        &self,
        world: &mut World,
        source: &mut PluginRecordSource,
        plugin: usize,
        info: &RecordInfo,
        cell_id: FormId,
        form_id: FormId,
    ) -> Result<RecordOutcome> {
        let cell = world
            .cell_by_id(cell_id)
            .ok_or(LoadError::MissingCell { cell: cell_id })?;
        let subrecords = source.subrecords(info)?;
        let Some(data) = components::decode_reference(info, &subrecords, |link| {
            resolve_library(&self.library, plugin, link)
        })?
        else {
            return Ok(RecordOutcome::SkippedReference);
        };
        let available = self
            .form_origins
            .get(&data.base)
            .is_some_and(|origin| *origin <= plugin);

        let Some(base) = world.form(data.base).filter(|_| available) else {
            return Ok(RecordOutcome::SkippedReference);
        };
        let Some(form) = world.form(form_id) else {
            return Err(LoadError::MissingForm { form: form_id });
        };

        world.place_reference(form, base, cell, data)?;

        Ok(RecordOutcome::Placed)
    }
}
