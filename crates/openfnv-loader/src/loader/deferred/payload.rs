//! Deferred record, payload and batch records shared by cell loading.

use openfnv_core::FormId;
use openfnv_data::{Landscape, Reference as ReferenceData};
use openfnv_formats_esm::RecordInfo;

use crate::LoadStats;

/// Load-order index of the plugin owning one deferred record.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DeferredRecordSource {
    /// Load-order index of the plugin that owns this record.
    pub(crate) plugin: usize,
}

impl std::ops::Deref for DeferredRecordSource {
    type Target = usize;

    fn deref(&self) -> &Self::Target {
        &self.plugin
    }
}

/// One deferred cell payload record and its plugin source location.
#[derive(Debug, Clone, Copy)]
pub(crate) struct DeferredRecord {
    /// Load-order index of the plugin that owns this record.
    pub(crate) source: DeferredRecordSource,

    /// Indexed header and byte range needed to read the record again.
    pub(crate) info: RecordInfo,

    /// Decode path selected by the record kind.
    pub(crate) kind: DeferredKind,

    /// Resolved owning cell FormID.
    pub(crate) cell: FormId,

    /// Resolved record FormID.
    pub(crate) form: FormId,
}

impl std::ops::Deref for DeferredRecord {
    type Target = DeferredRecordSource;

    fn deref(&self) -> &Self::Target {
        &self.source
    }
}

impl std::ops::DerefMut for DeferredRecord {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.source
    }
}

/// Kind of payload deferred until its cell is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeferredKind {
    /// A `LAND` terrain record.
    Landscape,

    /// A placed `REFR` record.
    Reference,
}

/// Plugin origin and decoded data of one deferred reference placement.
pub(crate) struct ReferencePayload {
    /// Load-order plugin index for origin filtering is resolved on apply.
    pub(crate) plugin: usize,

    /// Decoded and resolved reference data.
    pub(crate) data: ReferenceData,
}

/// One decoded deferred payload ready to apply to the world.
pub(crate) enum DecodedPayload {
    /// A decoded landscape for one cell.
    Landscape {
        /// Owning cell FormID.
        cell: FormId,

        /// Decoded and resolved landscape data.
        data: Landscape,
    },

    /// A decoded reference placement for one cell.
    Reference {
        /// Owning cell FormID.
        cell: FormId,

        /// Resolved reference FormID.
        form: FormId,

        /// Plugin origin and decoded reference data.
        payload: ReferencePayload,
    },
}

/// Decoded records and counts staged before applying one cell batch.
#[derive(Default)]
pub(crate) struct DecodedBatch {
    /// Payloads in load order.
    pub(crate) payloads: Vec<DecodedPayload>,

    /// Shared loader counts staged for this batch.
    pub(crate) counts: LoadStats,
}

impl std::ops::Deref for DecodedBatch {
    type Target = LoadStats;

    fn deref(&self) -> &Self::Target {
        &self.counts
    }
}

impl std::ops::DerefMut for DecodedBatch {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.counts
    }
}
