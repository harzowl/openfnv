//! Shared keyed window service built on the bounded job worker.

use std::fmt;

use crate::FormId;

use super::{CancelToken, JobOutcome, JobPolicy, JobService, JobStatus};

/// Typed failure shared by window-oriented background services.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowError {
    /// The requested centre cell is not present in the loaded world.
    MissingCell {
        /// Centre cell FormID that failed to resolve.
        cell: FormId,
    },
}

impl fmt::Display for WindowError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCell { cell } => {
                write!(formatter, "window cell {:#x} is missing", cell.raw())
            }
        }
    }
}

impl std::error::Error for WindowError {}

/// Cell and radius key shared by scene and collision window requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowKey {
    /// Cell at the centre of the requested window.
    pub cell: FormId,

    /// Radius in cells around the centre.
    pub radius: i32,

    /// World payload revision that must be reflected in the prepared window.
    pub revision: u64,
}

/// Completed window response with key metadata and typed result.
pub struct WindowResponse<T, E> {
    /// Cell at the centre of the built window.
    pub cell: FormId,

    /// Radius in cells around the built window.
    pub radius: i32,

    /// Sequence number of the request that produced this response.
    pub generation: u64,

    /// Built result or the typed failure after retries were exhausted.
    pub result: Result<T, E>,
}

/// Latest-request-wins service keyed by cell and radius.
///
/// Scene and collision workers use this shared state machine so request
/// suppression, cancellation, retries and generation checks follow one path.
pub struct KeyedService<T, E> {
    /// Bounded worker shared by every caller of this service.
    jobs: JobService<WindowKey, WindowKey, T, E>,
}

#[bon::bon]
impl<T, E> KeyedService<T, E>
where
    T: Send + 'static,
    E: fmt::Display + Send + Sync + 'static,
{
    /// Starts a keyed window worker with shared policy defaults.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn start<F>(
        thread_name: impl Into<String>,

        #[builder(default = JobPolicy::default())] policy: JobPolicy,
        worker: F,
    ) -> std::io::Result<Self>
    where
        F: FnMut(&WindowKey, &CancelToken) -> JobOutcome<T, E> + Send + 'static,
    {
        let jobs = JobService::builder()
            .thread_name(thread_name)
            .policy(policy)
            .worker(worker)
            .build()?;

        Ok(Self { jobs })
    }

    /// Returns the latest accepted request generation.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.jobs.generation()
    }

    /// Returns the latest request status for diagnostics and tests.
    #[must_use]
    pub fn status(&self) -> JobStatus {
        self.jobs.status()
    }

    /// Submits a new cell window unless the same key is already accepted.
    pub fn request(&mut self, cell: FormId, radius: i32) {
        self.request_revision(cell, radius, 0);
    }

    /// Submits a cell window tied to a world payload revision.
    pub fn request_revision(&mut self, cell: FormId, radius: i32, revision: u64) {
        let key = WindowKey {
            cell,
            radius,
            revision,
        };
        let _generation = self.jobs.submit_if_changed(key, key);
    }

    /// Polls one current-generation response without blocking.
    pub fn poll(&mut self) -> Option<WindowResponse<T, E>> {
        let response = self.jobs.poll()?;

        Some(WindowResponse {
            cell: response.key.cell,
            radius: response.key.radius,
            generation: response.generation,
            result: response.result,
        })
    }
}
