//! Background worker for materialising deferred cell payloads.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use openfnv_core::{CancelToken, JobOutcome, JobPolicy, JobService};
use openfnv_formats_esm::PluginLibrary;
use openfnv_world::{CellHandle, World};

use crate::LoadStats;
use crate::error::{LoadError, Result};

use super::{DeferredCells, DeferredRecord};

/// One deferred cell-window request handled by the background worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DeferredRequest {
    /// Centre cell of the requested window.
    center: CellHandle,

    /// Window radius in cells.
    radius: i32,
}

/// Named worker owning deferred cell decoding and world application.
pub struct DeferredCellWorker {
    /// Deferred payload store shared with the worker thread.
    cells: Arc<Mutex<DeferredCells>>,

    /// Bounded latest-request-wins job service.
    jobs: Option<JobService<DeferredRequest, DeferredRequest, LoadStats, LoadError>>,

    /// Last submitted window request, used to suppress duplicate work.
    requested: Option<DeferredRequest>,

    /// Last worker failure message for diagnostics.
    last_error: Option<String>,

    /// Revision bumped after each successfully applied payload batch.
    revision: Arc<AtomicU64>,
}

#[bon::bon]
impl DeferredCellWorker {
    /// Starts the named deferred-cell worker thread.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn start(world: Arc<RwLock<World>>, cells: DeferredCells) -> std::io::Result<Self> {
        let cells = Arc::new(Mutex::new(cells));
        let worker_cells = Arc::clone(&cells);
        let revision = Arc::new(AtomicU64::new(0));
        let worker_revision = Arc::clone(&revision);
        let jobs = JobService::builder()
            .thread_name("openfnv-deferred-cells")
            .policy(JobPolicy::default())
            .worker(move |request: &DeferredRequest, cancel: &CancelToken| {
                materialise_window(&world, &worker_cells, &worker_revision, *request, cancel)
            })
            .build()?;

        Ok(Self {
            cells,
            jobs: Some(jobs),
            requested: None,
            last_error: None,
            revision,
        })
    }

    /// Returns whether this worker can accept requests.
    #[must_use]
    pub fn is_available(&self) -> bool {
        self.jobs.is_some()
    }

    /// Requests one cell window, skipping duplicates already submitted.
    pub fn request_window(&mut self, center: CellHandle, radius: i32) {
        let request = DeferredRequest { center, radius };

        if self.requested == Some(request) {
            return;
        }

        let Some(jobs) = self.jobs.as_mut() else {
            return;
        };

        if jobs.submit_if_changed(request, request).is_some() {
            self.requested = Some(request);
        }
    }

    /// Returns whether a window request is still queued or running.
    #[must_use]
    pub fn is_window_pending(&self) -> bool {
        self.requested.is_some()
    }

    /// Polls completed work and returns its stats or typed failure.
    pub fn poll(&mut self) -> Option<Result<LoadStats>> {
        let response = self.jobs.as_mut()?.poll()?;
        self.requested = None;

        match response.result {
            Ok(stats) => Some(Ok(stats)),
            Err(error) => {
                self.last_error = Some(error.to_string());

                Some(Err(error))
            }
        }
    }

    /// Returns the last worker failure message.
    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// Returns how many deferred records still await their cell load.
    #[must_use]
    pub fn pending_records(&self) -> usize {
        self.cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pending_records()
    }

    /// Returns accumulated loader counts.
    #[must_use]
    pub fn stats(&self) -> LoadStats {
        self.cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .stats()
    }

    /// Returns how many cells have had their payload materialised.
    #[must_use]
    pub fn loaded_cell_count(&self) -> usize {
        self.cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .loaded_cell_count()
    }

    /// Returns the owning cell form of a deferred reference when known.
    #[must_use]
    pub fn reference_cell(&self, reference: openfnv_core::FormId) -> Option<openfnv_core::FormId> {
        self.cells
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .reference_cell(reference)
    }

    /// Returns the applied payload revision.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }
}

/// Materialises one requested window on the worker thread.
fn materialise_window(
    world: &Arc<RwLock<World>>,
    cells: &Arc<Mutex<DeferredCells>>,
    revision: &AtomicU64,
    request: DeferredRequest,
    cancel: &CancelToken,
) -> JobOutcome<LoadStats, LoadError> {
    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    let Some(inputs) = capture_window_inputs(world, cells, request) else {
        return JobOutcome::Failed {
            error: LoadError::MissingCell {
                cell: openfnv_core::FormId::from_raw(0),
            },
        };
    };
    let batch = match decode_staged(&inputs.library, &inputs.pending, cancel) {
        Ok(Some(batch)) => batch,
        Ok(None) => return JobOutcome::Cancelled,
        Err(error) => {
            return JobOutcome::Failed { error };
        }
    };

    if cancel.is_cancelled() {
        return JobOutcome::Cancelled;
    }

    match apply_window_batch(world, cells, inputs.wanted, batch) {
        Ok(()) => {
            revision.fetch_add(1, Ordering::Release);

            let stats = cells.lock().unwrap_or_else(PoisonError::into_inner).stats();

            JobOutcome::Completed { value: stats }
        }
        Err(error) => JobOutcome::Failed { error },
    }
}

/// Snapshot of the cells, records and library needed to decode one window.
struct WindowInputs {
    /// Cell FormIDs belonging to the requested window, including neighbours.
    wanted: std::collections::HashSet<openfnv_core::FormId>,

    /// Unloaded record entries staged for decoding outside the cell lock.
    pending: Vec<DeferredRecord>,

    /// Shared plugin library used to open seek-based record sources.
    library: Arc<PluginLibrary>,
}

/// Copies the window's unloaded records and shares the plugin library.
fn capture_window_inputs(
    world: &Arc<RwLock<World>>,
    cells: &Arc<Mutex<DeferredCells>>,
    request: DeferredRequest,
) -> Option<WindowInputs> {
    let world = world.read().unwrap_or_else(PoisonError::into_inner);

    world.cell(request.center)?;

    let cells = cells.lock().unwrap_or_else(PoisonError::into_inner);
    let wanted = cells.wanted_cells(&world, request.center, request.radius);
    let pending = cells.pending_records_for(&wanted);
    let library = cells.library_handle();

    Some(WindowInputs {
        wanted,
        pending,
        library,
    })
}

/// Applies a decoded batch under a short world write lock and marks its cells.
fn apply_window_batch(
    world: &Arc<RwLock<World>>,
    cells: &Arc<Mutex<DeferredCells>>,
    wanted: std::collections::HashSet<openfnv_core::FormId>,
    batch: super::DecodedBatch,
) -> Result<()> {
    let mut world = world.write().unwrap_or_else(PoisonError::into_inner);
    let mut cells = cells.lock().unwrap_or_else(PoisonError::into_inner);
    cells.apply_decoded(&mut world, batch)?;
    cells.mark_loaded(&wanted);

    Ok(())
}

/// Decodes staged records without holding the cells or world lock.
fn decode_staged(
    library: &PluginLibrary,
    pending: &[DeferredRecord],
    cancel: &CancelToken,
) -> Result<Option<super::DecodedBatch>> {
    super::DecodedBatch::decode_pending(library, pending, &|| cancel.is_cancelled())
}
