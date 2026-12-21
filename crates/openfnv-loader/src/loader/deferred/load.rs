//! Deferred library indexing and cell-record materialisation.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_esm::{PluginLibrary, PluginRecordSource, RecordInfo};
use openfnv_world::World;

use crate::LoadStats;
use crate::error::{LoadError, Result};
use crate::loader::components;
use crate::loader::group;

use super::{
    DecodedBatch, DecodedPayload, DeferredCells, DeferredKind, DeferredLoad, DeferredRecord,
    ReferencePayload,
};

/// Resolves a file-local FormID using a library and plugin index.
fn resolve_library(library: &PluginLibrary, plugin: usize, id: FormId) -> Result<FormId> {
    let resolved = library.resolve(plugin, id)?;

    Ok(FormId::from_parts(
        resolved.plugin_id(),
        resolved.object_id(),
    ))
}

/// Resolves and validates the cell FormID owning a child record.
fn cell_id_of_library(
    plugin: &openfnv_formats_esm::Plugin,
    library: &PluginLibrary,
    plugin_index: usize,
    world: &World,
    id: FormId,
    group_index: Option<usize>,
) -> Result<FormId> {
    let cell_label = group::cell(plugin.groups(), group_index)
        .ok_or(LoadError::MissingCellGroup { record: id })?;
    let cell_id = resolve_library(library, plugin_index, cell_label)?;

    world
        .cell_by_id(cell_id)
        .ok_or(LoadError::MissingCell { cell: cell_id })?;

    Ok(cell_id)
}

#[bon::bon]
impl DeferredLoad {
    /// Indexes the library eagerly while recording per-cell payload ranges.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn load_library(library: PluginLibrary, world: &mut World) -> Result<Self> {
        let _span = tracing::info_span!("load_plugins").entered();
        let plugin_count = library.len();
        let mut deferred = DeferredCells::new(library);
        let mut stats = LoadStats::default();

        for index in 0..plugin_count {
            let plugin = deferred.library().open_index(index)?;

            for info in plugin.records() {
                let id = resolve_library(deferred.library(), index, info.form_id)?;
                let new_form = world.form(id).is_none();
                crate::loader::add_form(&plugin, deferred.library().load_order(), world, info)?;

                if new_form {
                    deferred.note_form(id, index);
                }
            }

            deferred.scan_components(&plugin, index, world, &mut stats)?;
            deferred.scan_references(&plugin, index, world)?;
        }

        stats.log_summary();
        tracing::info!(
            deferred_records = deferred.pending_records(),
            "cell payload deferred"
        );

        Ok(Self {
            cells: deferred,
            stats,
        })
    }
}

impl DeferredCells {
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
            let id = resolve_library(&self.source.library, index, info.form_id)?;

            match kind {
                kind if kind.is_reference() => {}
                RecordKind::Landscape => {
                    let cell_id = cell_id_of_library(
                        plugin,
                        &self.source.library,
                        index,
                        world,
                        id,
                        info.group,
                    )?;
                    self.record_landscape(index, *info, cell_id, id);
                }
                _ => stats.load_component(plugin, self.source.library.load_order(), world, info)?,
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
            if !RecordKind::from_signature(info.signature).is_some_and(RecordKind::is_reference) {
                continue;
            }

            let id = resolve_library(&self.source.library, index, info.form_id)?;
            let cell_id =
                cell_id_of_library(plugin, &self.source.library, index, world, id, info.group)?;
            let persistent = group::persistent(plugin.groups(), info.group);
            self.record_reference(index, *info, cell_id, id, persistent);
        }

        Ok(())
    }

    /// Decodes one batch of deferred records without mutating the world.
    pub(super) fn decode_records(&self, pending: &[usize]) -> Result<DecodedBatch> {
        let mut records = Vec::with_capacity(pending.len());

        for &index in pending {
            let record = &self.records[index];

            if record.kind == DeferredKind::Reference
                && self.latest_references.get(&record.form) != Some(&index)
            {
                continue;
            }

            records.push(*record);
        }

        match DecodedBatch::decode_pending(&self.source.library, &records, &|| false)? {
            Some(batch) => Ok(batch),
            None => Ok(DecodedBatch::default()),
        }
    }

    /// Validates and applies one decoded batch atomically, committing stats on success.
    pub(super) fn apply_decoded(&mut self, world: &mut World, batch: DecodedBatch) -> Result<()> {
        let _span = tracing::trace_span!("apply_cell_payload").entered();
        let counts = self.validate_payloads(world, &batch.payloads)?;
        let skipped_references = batch.counts.skipped_references;
        let skipped_landscapes = batch.counts.skipped_landscapes;
        let landscapes = self.apply_payloads(world, batch.payloads)?;
        self.stats.references += counts.references;
        self.stats.landscapes += landscapes;
        self.stats.skipped_references += skipped_references + counts.skipped_references;
        self.stats.skipped_landscapes += skipped_landscapes;
        tracing::trace!(
            references = counts.references,
            landscapes,
            skipped_references = skipped_references + counts.skipped_references,
            skipped_landscapes = skipped_landscapes,
            "cell payload applied"
        );

        Ok(())
    }

    /// Validates every decoded payload before mutating the world.
    fn validate_payloads(&self, world: &World, payloads: &[DecodedPayload]) -> Result<LoadStats> {
        let mut counts = LoadStats::default();

        for payload in payloads {
            match payload {
                DecodedPayload::Landscape { cell, .. } => {
                    if world.cell_by_id(*cell).is_none() {
                        return Err(LoadError::MissingCell { cell: *cell });
                    }
                }
                DecodedPayload::Reference {
                    cell,
                    form,
                    payload,
                } => {
                    let ReferencePayload { plugin, data } = payload;

                    if world.cell_by_id(*cell).is_none() {
                        return Err(LoadError::MissingCell { cell: *cell });
                    }

                    if world.form(*form).is_none() {
                        return Err(LoadError::MissingForm { form: *form });
                    }

                    if self.reference_available(world, *plugin, data.base) {
                        counts.references += 1;
                    } else {
                        counts.skipped_references += 1;
                    }
                }
            }
        }

        Ok(counts)
    }

    /// Applies validated payloads, returning the placed landscape count.
    fn apply_payloads(&self, world: &mut World, payloads: Vec<DecodedPayload>) -> Result<usize> {
        let mut landscapes = 0usize;

        for payload in payloads {
            match payload {
                DecodedPayload::Landscape { cell, data } => {
                    let cell = world
                        .cell_by_id(cell)
                        .ok_or(LoadError::MissingCell { cell })?;
                    world.set_landscape(cell, data)?;
                    landscapes += 1;
                }
                DecodedPayload::Reference {
                    cell,
                    form,
                    payload,
                } => {
                    let ReferencePayload { plugin, data } = payload;
                    self.place_reference(world, plugin, cell, form, data)?;
                }
            }
        }

        Ok(landscapes)
    }

    /// Places one validated reference when its base is available from eager headers.
    fn place_reference(
        &self,
        world: &mut World,
        plugin: usize,
        cell: FormId,
        form: FormId,
        data: openfnv_data::Reference,
    ) -> Result<()> {
        if !self.reference_available(world, plugin, data.base) {
            return Ok(());
        }

        let cell = world
            .cell_by_id(cell)
            .ok_or(LoadError::MissingCell { cell })?;
        let base = world.form(data.base).ok_or(LoadError::MissingBase {
            reference: form,
            base: data.base,
        })?;
        let form = world.form(form).ok_or(LoadError::MissingForm { form })?;

        world.place_reference(form, base, cell, data)?;

        Ok(())
    }

    /// Returns whether a reference base exists and was introduced by an earlier plugin.
    fn reference_available(&self, world: &World, plugin: usize, base: FormId) -> bool {
        world.form(base).is_some()
            && self
                .form_origins
                .get(&base)
                .is_some_and(|origin| *origin <= plugin)
    }
}

impl DecodedBatch {
    /// Decodes a staged list of deferred records without mutating the world.
    ///
    /// Checks cancellation between records so a superseded window stops occupying
    /// the worker thread instead of delaying the latest cell request.
    pub(super) fn decode_pending(
        library: &openfnv_formats_esm::PluginLibrary,
        pending: &[DeferredRecord],
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<Self>> {
        let mut sources: Vec<Option<PluginRecordSource>> =
            (0..library.len()).map(|_| None).collect();
        let _span = tracing::trace_span!(
            "decode_cell_payload",
            records = pending.len(),
            references = tracing::field::Empty,
            landscapes = tracing::field::Empty
        )
        .entered();
        let mut batch = Self::default();

        for record in pending {
            if cancelled() {
                return Ok(None);
            }

            match decode_record(library, &mut sources, record)? {
                DecodedRecord::Payload { payload } => batch.payloads.push(payload),
                DecodedRecord::SkippedLandscape => batch.skipped_landscapes += 1,
                DecodedRecord::SkippedReference => batch.skipped_references += 1,
            }
        }

        _span.record("references", batch.references);
        _span.record("landscapes", batch.landscapes);

        Ok(Some(batch))
    }
}

/// Result of decoding one staged deferred record.
enum DecodedRecord {
    /// A decoded payload ready for validation and application.
    Payload {
        /// The decoded payload waiting for validation and application.
        payload: DecodedPayload,
    },

    /// A corrupt landscape was skipped.
    SkippedLandscape,

    /// A reference without a usable base or transform was skipped.
    SkippedReference,
}

/// Decodes one deferred record using its plugin's seek-based record source.
fn decode_record(
    library: &openfnv_formats_esm::PluginLibrary,
    sources: &mut [Option<PluginRecordSource>],
    record: &DeferredRecord,
) -> Result<DecodedRecord> {
    let plugin = record.plugin;

    if sources[plugin].is_none() {
        sources[plugin] = Some(library.open_record_source(plugin)?);
    }

    let Some(source) = sources[plugin].as_mut() else {
        return Ok(DecodedRecord::SkippedReference);
    };

    match record.kind {
        DeferredKind::Landscape => decode_landscape_record(library, source, plugin, record),
        DeferredKind::Reference => decode_reference_record(library, source, plugin, record),
    }
}

/// Decodes and wraps one deferred landscape record.
fn decode_landscape_record(
    library: &openfnv_formats_esm::PluginLibrary,
    source: &mut PluginRecordSource,
    plugin: usize,
    record: &DeferredRecord,
) -> Result<DecodedRecord> {
    let Some(data) = decode_landscape(library, source, plugin, &record.info)? else {
        return Ok(DecodedRecord::SkippedLandscape);
    };

    Ok(DecodedRecord::Payload {
        payload: DecodedPayload::Landscape {
            cell: record.cell,
            data,
        },
    })
}

/// Decodes and wraps one deferred reference record.
fn decode_reference_record(
    library: &openfnv_formats_esm::PluginLibrary,
    source: &mut PluginRecordSource,
    plugin: usize,
    record: &DeferredRecord,
) -> Result<DecodedRecord> {
    let Some(data) = decode_reference(library, source, plugin, &record.info, record.form)? else {
        return Ok(DecodedRecord::SkippedReference);
    };

    Ok(DecodedRecord::Payload {
        payload: DecodedPayload::Reference {
            cell: record.cell,
            form: record.form,
            payload: ReferencePayload { plugin, data },
        },
    })
}

/// Decodes one landscape without touching the world.
fn decode_landscape(
    library: &openfnv_formats_esm::PluginLibrary,
    source: &mut PluginRecordSource,
    plugin: usize,
    info: &RecordInfo,
) -> Result<Option<openfnv_data::Landscape>> {
    let subrecords = match source.subrecords(info) {
        Ok(subrecords) => subrecords,
        Err(_) => return Ok(None),
    };
    let Some(data) = components::decode_landscape(&subrecords) else {
        return Ok(None);
    };

    Ok(Some(components::resolve_landscape_with(data, |id| {
        resolve_library(library, plugin, id)
    })?))
}

/// Decodes one reference without touching the world.
fn decode_reference(
    library: &openfnv_formats_esm::PluginLibrary,
    source: &mut PluginRecordSource,
    plugin: usize,
    info: &RecordInfo,
    _form_id: FormId,
) -> Result<Option<openfnv_data::Reference>> {
    let subrecords = source.subrecords(info)?;

    components::decode_reference(info, &subrecords, |link| {
        resolve_library(library, plugin, link)
    })
}
