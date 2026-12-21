//! Request lifecycle state owned by one bounded job service.

use std::sync::Arc;

use super::{CancelToken, JobCounters, JobPhase, JobStatus};

/// One accepted request payload and the generation assigned to it.
pub(super) struct PendingRequest<K, Re> {
    /// Caller-defined key echoed in the response.
    key: Arc<K>,

    /// Generation assigned to the request.
    generation: u64,

    /// Request payload shared between the queue and retry state.
    request: Arc<Re>,
}

impl<K, Re> PendingRequest<K, Re> {
    /// Pairs a caller key and payload with the generation that accepted them.
    fn new(key: Arc<K>, generation: u64, request: Arc<Re>) -> Self {
        Self {
            key,
            generation,
            request,
        }
    }

    /// Returns the generation assigned to this request.
    pub(super) const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns the request payload by reference.
    pub(super) fn request(&self) -> &Re {
        &self.request
    }

    /// Unwraps the caller-defined key for a completed response.
    pub(super) fn into_key(self) -> Arc<K> {
        self.key
    }
}

/// Request envelope stored in the single pending slot.
pub(super) struct Pending<Re, K> {
    /// Accepted request payload with its key and generation.
    pub(super) accepted: PendingRequest<K, Re>,

    /// Cancellation flag shared with the worker.
    pub(super) cancel: CancelToken,
}

/// Lifecycle state for the latest accepted job request.
pub(super) struct JobState<K, Re> {
    /// Caller-defined key of the latest accepted request.
    key: Option<Arc<K>>,

    /// Last key accepted through `submit_if_changed`.
    accepted_key: Option<K>,

    /// Generation and retry counters for the latest generation.
    counters: JobCounters,

    /// Request payload kept so a failed job can be retried without cloning it.
    last_request: Option<Arc<Re>>,

    /// Cancellation token for the currently running or queued attempt.
    current_cancel: Option<CancelToken>,

    /// Latest lifecycle phase tracked by the service.
    phase: JobPhase,

    /// Most recent failure message, when a retry or failure occurred.
    last_error: Option<String>,
}

impl<K, Re> Default for JobState<K, Re> {
    fn default() -> Self {
        Self {
            key: None,
            accepted_key: None,
            counters: JobCounters::default(),
            last_request: None,
            current_cancel: None,
            phase: JobPhase::Idle,
            last_error: None,
        }
    }
}

impl<K, Re> JobState<K, Re> {
    /// Creates idle request lifecycle state.
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Stores the latest failure message.
    pub(super) fn record_error(&mut self, message: String) {
        self.last_error = Some(message);
    }

    /// Marks the current request ready after a successful result.
    pub(super) fn finish_success(&mut self) {
        self.phase = JobPhase::Ready;
    }

    /// Marks the current request failed after exhausting retries.
    pub(super) fn fail(&mut self) {
        self.phase = JobPhase::Failed;
    }

    /// Returns the latest accepted generation.
    pub(super) fn generation(&self) -> u64 {
        self.counters.generation()
    }

    /// Builds the observable lifecycle status, upgrading queued work to running.
    pub(super) fn status(&self, running: bool) -> JobStatus {
        let phase = if running && matches!(self.phase, JobPhase::Queued | JobPhase::Running) {
            JobPhase::Running
        } else {
            self.phase
        };

        JobStatus {
            phase,
            counters: self.counters,
            last_error: self.last_error.clone(),
        }
    }

    /// Takes the cancellation token for the active attempt during shutdown.
    pub(super) fn take_cancel(&mut self) -> Option<CancelToken> {
        self.current_cancel.take()
    }
}

impl<K: Clone + PartialEq, Re> JobState<K, Re> {
    /// Accepts one request, superseding the previous attempt's token.
    pub(super) fn accept(&mut self, key: K, request: Re) -> Pending<Re, K> {
        let generation = self.counters.begin_generation();
        self.last_error = None;

        let key = Arc::new(key);
        let request = Arc::new(request);
        let cancel = CancelToken::new();
        let pending = Pending {
            accepted: PendingRequest::new(Arc::clone(&key), generation, Arc::clone(&request)),
            cancel: cancel.clone(),
        };

        self.key = Some(key);
        self.last_request = Some(request);
        self.replace_cancel(cancel);
        self.phase = JobPhase::Queued;

        pending
    }

    /// Records a changed key for conditional submissions.
    pub(super) fn accept_changed(&mut self, key: &K) -> bool {
        if self.accepted_key.as_ref() == Some(key) {
            return false;
        }

        self.accepted_key = Some(key.clone());

        true
    }

    /// Schedules the next retry attempt, or fails once retries are exhausted.
    pub(super) fn retry(&mut self, max_retries: u32) -> Option<Pending<Re, K>> {
        if !self.counters.try_retry(max_retries) {
            self.phase = JobPhase::Failed;

            return None;
        }

        self.phase = JobPhase::Retrying;

        let key = self.key.take()?;
        let request = self.last_request.clone()?;
        let cancel = CancelToken::new();
        let pending = Pending {
            accepted: PendingRequest::new(key, self.counters.generation(), request),
            cancel: cancel.clone(),
        };

        self.replace_cancel(cancel);
        self.phase = JobPhase::Queued;

        Some(pending)
    }

    /// Cancels the previous attempt token and stores the new one.
    fn replace_cancel(&mut self, cancel: CancelToken) {
        if let Some(previous) = self.current_cancel.replace(cancel) {
            previous.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_lifecycle_transitions_without_a_worker() {
        let mut state = JobState::<u32, u32>::new();

        assert_eq!(state.status(false).phase, JobPhase::Idle);

        let first = state.accept(1, 10);

        assert_eq!(first.accepted.generation(), 1);
        assert_eq!(state.generation(), 1);
        assert_eq!(state.status(true).phase, JobPhase::Running);

        let retry = state.retry(1).expect("retry");
        let retry_key = *retry.accepted.key;
        let retry_request = *retry.accepted.request();
        let retry_generation = retry.accepted.generation();
        let retry_cancel = retry.cancel.clone();

        assert_eq!(retry_key, 1);
        assert_eq!(retry_request, 10);
        assert_eq!(retry_generation, 1);
        assert_eq!(state.status(false).retries(), 1);
        assert_eq!(state.status(false).phase, JobPhase::Queued);

        state.record_error("transient".to_owned());
        assert_eq!(state.status(false).last_error.as_deref(), Some("transient"));
        assert!(state.retry(1).is_none());
        assert_eq!(state.status(false).phase, JobPhase::Failed);

        let accepted = state.accept(2, 20);
        assert!(first.cancel.is_cancelled());
        assert!(!accepted.cancel.is_cancelled());
        assert!(retry_cancel.is_cancelled());
        state.finish_success();
        assert_eq!(state.status(false).phase, JobPhase::Ready);
    }
}
