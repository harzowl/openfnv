//! Typed outcomes, phases, status and responses for background jobs.

use std::fmt;

/// Result produced by a worker closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobOutcome<T, E> {
    /// The job completed with a usable result.
    Completed {
        /// Payload produced by the worker closure.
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

/// Generation and retry counters for the latest accepted request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JobCounters {
    /// Generation assigned to the latest accepted request.
    generation: u64,

    /// Number of automatic retries already attempted for this request.
    retries: u32,
}

impl JobCounters {
    /// Returns the latest accepted generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns the retry attempts already scheduled for the latest generation.
    #[must_use]
    pub const fn retries(&self) -> u32 {
        self.retries
    }

    /// Starts a new generation and clears the retry count for it.
    pub(super) fn begin_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.retries = 0;

        self.generation
    }

    /// Schedules one retry when fewer than `max_retries` remain.
    pub(super) fn try_retry(&mut self, max_retries: u32) -> bool {
        if self.retries >= max_retries {
            return false;
        }

        self.retries += 1;

        true
    }
}

/// Observable status of the service's latest request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobStatus {
    /// Current lifecycle phase of the latest request.
    pub phase: JobPhase,

    /// Generation and retry counters for the latest request.
    pub counters: JobCounters,

    /// Most recent failure message, kept for status reporting.
    pub last_error: Option<String>,
}

impl JobStatus {
    /// Returns the generation assigned to the latest accepted request.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.counters.generation()
    }

    /// Returns the retries already attempted for the latest request.
    #[must_use]
    pub const fn retries(&self) -> u32 {
        self.counters.retries()
    }
}

/// One completed response returned by the service.
pub struct JobResponse<K, T, E> {
    /// Caller-defined key identifying the job.
    pub key: K,

    /// Generation assigned when the request was accepted.
    pub generation: u64,

    /// Outcome after retries were exhausted or the job completed.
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
