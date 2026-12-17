//! Typed outcomes, phases, status and responses for background jobs.

use std::fmt;

/// Result produced by a worker closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobOutcome<T, E> {
    /// The job completed with a usable result.
    Completed {
        /// Result produced by the worker closure.
        value: T,
    },

    /// The job failed with a typed error that the service may retry.
    Failed {
        /// Typed failure returned by the worker closure.
        error: E,
    },

    /// The job observed cancellation and produced no result.
    Cancelled,
}

/// Lifecycle phase reported for the latest accepted request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobPhase {
    /// No request has been accepted yet.
    Idle,

    /// The latest request is waiting for the worker.
    Queued,

    /// The latest request is being built.
    Running,

    /// The latest request completed and produced a result.
    Ready,

    /// The latest request failed and may be retried.
    Retrying,

    /// The latest request failed after the retry limit.
    Failed,
}

/// Observable status of the service's latest request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobStatus {
    /// Current lifecycle phase of the latest request.
    pub phase: JobPhase,

    /// Generation assigned to the latest accepted request.
    pub generation: u64,

    /// Number of automatic retries already attempted for this request.
    pub retries: u32,

    /// Most recent failure message, kept for status reporting.
    pub last_error: Option<String>,
}

/// One completed response returned by the service.
pub struct JobResponse<K, T, E> {
    /// Caller-defined key identifying the job.
    pub key: K,

    /// Generation assigned when the request was accepted.
    pub generation: u64,

    /// Result after retries were exhausted or the job completed.
    pub result: Result<T, E>,
}

impl<K, T: fmt::Debug, E: fmt::Debug> fmt::Debug for JobResponse<K, T, E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("JobResponse")
            .field("generation", &self.generation)
            .field("result", &self.result)
            .finish_non_exhaustive()
    }
}
