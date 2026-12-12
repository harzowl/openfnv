//! Background NIF preparation for streaming cells and LOD.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use openfnv_engine::{AssetConversion, PreparedNif, PreparedTextures, prepare_nif};
use openfnv_formats::asset::{AssetPath, AssetSource};

use super::super::query;
use super::super::static_models::reference_models;
use super::super::target::CellCoord;
use super::cell::PendingCell;
use super::model::NifCache;
use super::ring::ring_distance;
use super::stream::{CellRingState, find_ring_cell};
use super::{AssetWorld, CellInput, CellOutput, LoadSources, lod_stream};

/// Most preparation tasks allowed at once.
const MAX_PREFETCH_TASKS: usize = 8;

/// Extra rings prepared ahead of the active ring.
const PREFETCH_MARGIN: i32 = 1;

/// Main-thread time allowed for inserting prepared assets per frame.
const APPLY_BUDGET: Duration = Duration::from_micros(500);

/// A NIF prepared off the main thread.
type PreparedTask = Task<(AssetPath, Option<PreparedNif>)>;

/// Tracks background model preparation.
#[derive(Resource, Default)]
pub(super) struct ModelPrefetch {
    /// Running preparation tasks.
    tasks: Vec<PreparedTask>,

    /// Paths currently being prepared.
    pending: HashSet<AssetPath>,

    /// Paths that are ready to use.
    ready: HashSet<AssetPath>,

    /// Paths that could not be prepared.
    failed: HashSet<AssetPath>,

    /// Model paths required by each queued cell.
    cell_paths: HashMap<CellCoord, Vec<AssetPath>>,

    /// Cells whose preparation has started.
    started: HashSet<CellCoord>,

    /// The NIF whose assets are being inserted one item at a time.
    applying: Option<PreparedNif>,

    /// Decoded textures shared by preparation tasks.
    textures: PreparedTextures,
}

impl ModelPrefetch {
    /// Starts preparing one model path if it is not already known.
    pub(super) fn prefetch(&mut self, source: &Arc<AssetSource>, path: &AssetPath) {
        if self.pending.contains(path) || self.ready.contains(path) || self.failed.contains(path) {
            return;
        }

        if self.tasks.len() >= MAX_PREFETCH_TASKS {
            return;
        }

        let source = Arc::clone(source);
        let task_path = path.clone();
        let textures = self.textures.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let prepared = prepare_nif(&source, &task_path, &textures);

            (task_path, prepared)
        });

        self.pending.insert(path.clone());
        self.tasks.push(task);
    }

    /// Records the model paths needed by one cell.
    ///
    /// `pump_paths` starts them in nearest-cell order.
    pub(super) fn start_cell(&mut self, coord: CellCoord, paths: Vec<AssetPath>) {
        if !self.started.insert(coord) {
            return;
        }

        self.cell_paths.insert(coord, paths);
    }

    /// Starts any queued cell paths that fit under the task limit.
    ///
    /// Cells nearest the ring centre are prepared first.
    pub(super) fn pump_paths(&mut self, source: &Arc<AssetSource>, center: CellCoord) {
        let mut cells: Vec<(i64, Vec<AssetPath>)> = self
            .cell_paths
            .iter()
            .map(|(coord, paths)| (ring_distance(*coord, center), paths.clone()))
            .collect();
        cells.sort_by_key(|(distance, _)| *distance);

        for (_, paths) in cells {
            for path in paths {
                if self.tasks.len() >= MAX_PREFETCH_TASKS {
                    return;
                }

                self.prefetch(source, &path);
            }
        }
    }

    /// Returns whether one LOD path is ready.
    pub(super) fn path_ready(&self, path: &AssetPath) -> bool {
        self.ready.contains(path) || self.failed.contains(path)
    }

    /// Drops per-cell bookkeeping for cells that left the ring.
    pub(super) fn retain(&mut self, state: &CellRingState) {
        let ahead: HashSet<CellCoord> = state
            .center
            .map(|center| super::ring::coords(center, state.radius + PREFETCH_MARGIN).collect())
            .unwrap_or_default();
        self.cell_paths.retain(|coord, _| {
            state.pending.contains_key(coord)
                || state.loaded.contains_key(coord)
                || ahead.contains(coord)
        });
        self.started.retain(|coord| {
            state.pending.contains_key(coord)
                || state.loaded.contains_key(coord)
                || ahead.contains(coord)
        });
    }

    /// Inserts prepared assets and polls finished tasks until the apply budget runs out.
    pub(super) fn apply(
        &mut self,
        conversion: &mut AssetConversion,
        nif: &mut NifCache,
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
    ) {
        let started = Instant::now();

        loop {
            if let Some(prepared) = self.applying.as_mut() {
                if prepared.apply_next(conversion, meshes, images)
                    && let Some(prepared) = self.applying.take()
                {
                    nif.insert(prepared.path.clone(), Arc::clone(&prepared.file));
                    self.pending.remove(&prepared.path);
                    self.ready.insert(prepared.path);
                }
            } else if !self.start_next_ready() {
                break;
            }

            if started.elapsed() >= APPLY_BUDGET {
                break;
            }
        }
    }

    /// Starts the next completed preparation task.
    fn start_next_ready(&mut self) -> bool {
        let mut finished = None;

        for (index, task) in self.tasks.iter_mut().enumerate() {
            if let Some((path, prepared)) = block_on(poll_once(task)) {
                match prepared {
                    Some(prepared) => {
                        self.applying = Some(prepared);
                    }
                    None => {
                        self.failed.insert(path.clone());
                        self.pending.remove(&path);
                    }
                }

                finished = Some(index);
                break;
            }
        }

        if let Some(index) = finished {
            drop(self.tasks.swap_remove(index));

            return true;
        }

        false
    }
}

/// Starts preparation for every queued cell.
pub(super) fn start_cells(
    input: CellInput,
    state: Res<CellRingState>,
    mut prefetch: ResMut<ModelPrefetch>,
) {
    let Some(source) = input.source.as_deref() else {
        return;
    };
    let Some((sources, worldspace, _)) = lod_stream::sources_for(&input) else {
        return;
    };

    prefetch.retain(&state);

    for (&coord, pending) in &state.pending {
        let PendingCell::Waiting { cell } = pending else {
            continue;
        };

        if prefetch.started.contains(&coord) {
            continue;
        }

        let paths = cell_model_paths(&sources, cell);
        prefetch.start_cell(coord, paths);
    }

    if let Some(center) = state.center {
        let index = state.cells.clone();

        for coord in super::ring::coords(center, state.radius + PREFETCH_MARGIN) {
            if state.pending.contains_key(&coord)
                || state.loaded.contains_key(&coord)
                || prefetch.started.contains(&coord)
            {
                continue;
            }

            let Some(cell) =
                find_ring_cell(sources.plugin, worldspace.as_ref(), index.as_deref(), coord)
            else {
                continue;
            };

            let paths = cell_model_paths(&sources, &cell);
            prefetch.start_cell(coord, paths);
        }

        prefetch.pump_paths(&source.source, center);
    }
}

/// Collects every model path a cell can spawn.
fn cell_model_paths(sources: &LoadSources<'_>, cell: &query::LocatedCell) -> Vec<AssetPath> {
    let records = query::cell_records(sources.plugin, cell.form_id);
    let mut paths = BTreeSet::new();

    for info in records.iter() {
        let Some(reference) = query::parse_reference(sources.plugin, info) else {
            continue;
        };

        for model in reference_models(sources.order, sources.plugin, &reference) {
            if let Ok(path) = AssetPath::model(&model.path) {
                paths.insert(path);
            }
        }
    }

    paths.into_iter().collect()
}

/// Inserts completed background work into the asset caches.
pub(super) fn apply_prepared_assets(
    mut prefetch: ResMut<ModelPrefetch>,
    mut output: CellOutput,
    mut assets: AssetWorld,
) {
    prefetch.apply(
        &mut output.conversion,
        &mut output.nif,
        &mut assets.meshes,
        &mut assets.images,
    );
}
