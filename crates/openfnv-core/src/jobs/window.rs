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

/// Radius and world revision shared by window request keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSpec {
    /// Radius in cells around the centre.
    radius: i32,

    /// World payload revision that must be reflected in the prepared window.
    revision: u64,
}

impl WindowSpec {
    /// Pairs a window radius with the world payload revision it targets.
    fn new(radius: i32, revision: u64) -> Self {
        Self { radius, revision }
    }

    /// Returns the radius in cells around the centre.
    #[must_use]
    pub const fn radius(&self) -> i32 {
        self.radius
    }

    /// Returns the world payload revision targeted by the request.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }
}

/// Cell and radius key shared by scene and collision window requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowKey {
    /// Cell at the centre of the requested window.
    pub cell: FormId,

    /// Radius and world revision requested around the centre.
    pub spec: WindowSpec,
}

impl WindowKey {
    /// Builds a key for one centered cell window and world revision.
    fn new(cell: FormId, radius: i32, revision: u64) -> Self {
        Self {
            cell,
            spec: WindowSpec::new(radius, revision),
        }
    }

    /// Returns the radius in cells around the centre.
    #[must_use]
    pub const fn radius(&self) -> i32 {
        self.spec.radius()
    }

    /// Returns the world payload revision targeted by the request.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.spec.revision()
    }
}

/// Metadata and typed result attached to one completed window request.
pub struct WindowResult<T, E> {
    /// Radius in cells around the built window.
    radius: i32,

    /// Sequence number of the request that produced this response.
    generation: u64,

    /// Built payload or the typed failure after retries were exhausted.
    result: Result<T, E>,
}

impl<T, E> WindowResult<T, E> {
    /// Builds response metadata with the request generation and outcome.
    fn new(radius: i32, generation: u64, result: Result<T, E>) -> Self {
        Self {
            radius,
            generation,
            result,
        }
    }

    /// Returns the built window radius in cells.
    #[must_use]
    pub const fn radius(&self) -> i32 {
        self.radius
    }

    /// Returns the generation of the request that produced this result.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns the built outcome or typed failure by reference.
    #[must_use]
    pub const fn result(&self) -> &Result<T, E> {
        &self.result
    }

    /// Consumes the metadata and returns the built outcome.
    pub fn into_result(self) -> Result<T, E> {
        self.result
    }
}

/// Completed window response with key metadata and typed result.
pub struct WindowResponse<T, E> {
    /// Cell at the centre of the built window.
    pub cell: FormId,

    /// Radius, generation and typed result of the completed window.
    pub result: WindowResult<T, E>,
}

impl<T, E> WindowResponse<T, E> {
    /// Returns the built window radius in cells.
    #[must_use]
    pub const fn radius(&self) -> i32 {
        self.result.radius()
    }

    /// Returns the generation of the request that produced this response.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.result.generation()
    }

    /// Consumes the response and returns the built result.
    pub fn into_result(self) -> Result<T, E> {
        self.result.into_result()
    }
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
        let key = WindowKey::new(cell, radius, revision);
        let _generation = self.jobs.submit_if_changed(key, key);
    }

    /// Polls one current-generation response without blocking.
    pub fn poll(&mut self) -> Option<WindowResponse<T, E>> {
        let response = self.jobs.poll()?;

        Some(WindowResponse {
            cell: response.key.cell,
            result: WindowResult::new(response.key.radius(), response.generation, response.result),
        })
    }
}
