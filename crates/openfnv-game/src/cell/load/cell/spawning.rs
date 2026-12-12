//! Incremental spawning of one cell's references.

use std::collections::BTreeSet;
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::TerrainMaterial;
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetPath;
use openfnv_formats::esm::RecordInfo;

use super::super::super::query;
use super::super::super::static_models::reference_models;
use super::super::model::{CellCounts, ReferenceFilter, ReferenceSpawn, spawn_reference};
use super::super::prefetch::ModelPrefetch;
use super::super::{AssetWorld, CellOutput, LoadSources};
use super::LoadedCell;

/// A cell that is queued or partially spawned.
pub(crate) enum PendingCell {
    /// The cell is located but has no entities yet.
    Waiting {
        /// The located cell.
        cell: query::LocatedCell,
    },

    /// Terrain is spawned and references are being processed.
    Spawning {
        /// The incremental spawn state.
        cell: SpawningCell,
    },
}

impl PendingCell {
    /// Returns the editor ID for the overlay.
    pub(crate) fn editor_id(&self) -> Option<&str> {
        match self {
            Self::Waiting { cell } => cell.editor_id.as_deref(),
            Self::Spawning { cell } => cell.editor_id.as_deref(),
        }
    }

    /// Returns the loaded cell when entities exist, or `None` while waiting.
    pub(crate) fn into_loaded(self) -> Option<LoadedCell> {
        match self {
            Self::Waiting { .. } => None,
            Self::Spawning { cell } => Some(cell.finish().1),
        }
    }
}

/// Mutable inputs shared by the incremental reference spawn.
pub(crate) struct SpawnState<'a, 's, 'o, 'w> {
    /// Cell loader sources.
    sources: &'a LoadSources<'s>,

    /// Cell output resources.
    output: &'a mut CellOutput<'o>,

    /// Asset resources.
    assets: &'a mut AssetWorld<'w>,

    /// Persistent references already spawned.
    persistent_seen: &'a mut BTreeSet<FormId>,
}

impl<'a, 's, 'o, 'w> SpawnState<'a, 's, 'o, 'w> {
    /// Bundles the mutable spawn inputs.
    pub(crate) fn new(
        sources: &'a LoadSources<'s>,
        output: &'a mut CellOutput<'o>,
        assets: &'a mut AssetWorld<'w>,
        persistent_seen: &'a mut BTreeSet<FormId>,
    ) -> Self {
        Self {
            sources,
            output,
            assets,
            persistent_seen,
        }
    }
}

/// One cell's incremental spawn state.
pub(crate) struct SpawningCell {
    /// Root entity for terrain and temporary references.
    pub(crate) root: Entity,

    /// Temporary colliders spawned so far.
    pub(crate) colliders: Vec<openfnv_engine::ColliderHandle>,

    /// Landscape textures this cell contributed.
    pub(crate) textures: BTreeSet<FormId>,

    /// Landscape materials owned by this cell.
    pub(crate) terrain_materials: Vec<Handle<TerrainMaterial>>,

    /// Weight textures owned by this cell's landscape materials.
    pub(crate) terrain_weights: Vec<Handle<Image>>,

    /// Editor ID for the overlay.
    pub(crate) editor_id: Option<String>,

    /// Whether the cell's encounter zone vetoes resets.
    pub(crate) never_reset: bool,

    /// Records still to visit.
    pub(crate) records: Arc<[RecordInfo]>,

    /// Next record index.
    pub(crate) next: usize,

    /// Records whose models are not prepared yet.
    pub(crate) deferred: Vec<RecordInfo>,

    /// Counts produced so far.
    pub(crate) counts: CellCounts,

    /// Parent for persistent references.
    pub(crate) persistent_root: Entity,
}

impl SpawningCell {
    /// Spawns one prepared reference and returns whether work was available.
    pub(crate) fn spawn_next_reference(
        &mut self,
        commands: &mut Commands,
        state: &mut SpawnState<'_, '_, '_, '_>,
        prefetch: Option<&ModelPrefetch>,
    ) -> bool {
        if let Some(index) = self
            .deferred
            .iter()
            .position(|info| reference_ready(state.sources, info, prefetch))
        {
            let info = self.deferred.swap_remove(index);
            self.spawn_info(commands, state, &info);

            return true;
        }

        while let Some(info) = self.records.get(self.next).copied() {
            self.next += 1;

            if !reference_ready(state.sources, &info, prefetch) {
                self.deferred.push(info);

                continue;
            }

            self.spawn_info(commands, state, &info);

            return true;
        }

        false
    }

    /// Spawns one record's reference.
    fn spawn_info(
        &mut self,
        commands: &mut Commands,
        state: &mut SpawnState<'_, '_, '_, '_>,
        info: &RecordInfo,
    ) {
        let Some(reference) = query::parse_reference(state.sources.plugin, info) else {
            return;
        };

        let persistent = reference.flags.is_persistent();
        let filter = if persistent {
            ReferenceFilter::Persistent
        } else {
            ReferenceFilter::Temporary
        };
        let parent = if persistent {
            self.persistent_root
        } else {
            self.root
        };
        let spawn = ReferenceSpawn {
            sources: state.sources,
            filter,
            parent,
        };
        let mut ignored = Vec::new();
        let colliders = if persistent {
            &mut ignored
        } else {
            &mut self.colliders
        };
        let counts = spawn_reference(
            commands,
            state.output,
            state.assets,
            &reference,
            colliders,
            state.persistent_seen,
            spawn,
        );
        self.counts.static_references += counts.static_references;
        self.counts.colliders += counts.colliders;
    }

    /// Returns whether every record has been visited.
    pub(crate) fn done(&self) -> bool {
        self.next >= self.records.len() && self.deferred.is_empty()
    }

    /// Finishes the cell and returns its counts and loaded state.
    pub(crate) fn finish(self) -> (CellCounts, LoadedCell) {
        let loaded = LoadedCell {
            root: self.root,
            colliders: self.colliders,
            textures: self.textures,
            terrain_materials: self.terrain_materials,
            terrain_weights: self.terrain_weights,
            editor_id: self.editor_id,
            never_reset: self.never_reset,
        };

        (self.counts, loaded)
    }
}

/// Returns whether a reference's model files are prepared.
fn reference_ready(
    sources: &LoadSources<'_>,
    info: &RecordInfo,
    prefetch: Option<&ModelPrefetch>,
) -> bool {
    let Some(prefetch) = prefetch else {
        return true;
    };
    let Some(reference) = query::parse_reference(sources.plugin, info) else {
        return true;
    };

    reference_models(sources.order, sources.plugin, &reference)
        .iter()
        .all(|model| AssetPath::model(&model.path).map_or(true, |path| prefetch.path_ready(&path)))
}
