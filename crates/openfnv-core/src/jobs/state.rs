//! Request lifecycle state owned by one bounded job service.

use std::sync::Arc;

use super::{CancelToken, JobPhase, JobStatus};

/// Request envelope stored in the single pending slot.
pub(super) struct Pending<Re, K> {
    /// Caller-defined key echoed in the response.
    pub(super) key: Arc<K>,

    /// Generation assigned to the request.
    pub(super) generation: u64,

    /// Request payload shared between the queue and retry state.
    pub(super) request: Arc<Re>,

    /// Cancellation flag shared with the worker.
    pub(super) cancel: CancelToken,
}

/// Lifecycle state for the latest accepted job request.
pub(super) struct JobState<K, Re> {
    /// Caller-defined key of the latest accepted request.
    key: Option<Arc<K>>,

    /// Last key accepted through `submit_if_changed`.
    accepted_key: Option<K>,

    /// Generation of the latest accepted request.
    generation: u64,

    /// Request payload kept so a failed job can be retried without cloning it.
    last_request: Option<Arc<Re>>,

    /// Retry attempts already scheduled for the latest generation.
    retries: u32,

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
            generation: 0,
            last_request: None,
            retries: 0,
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
        self.generation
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
            generation: self.generation,
            retries: self.retries,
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
        self.generation = self.generation.wrapping_add(1);
        self.retries = 0;
        self.last_error = None;

        let key = Arc::new(key);
        let request = Arc::new(request);
        let cancel = CancelToken::new();
        let pending = Pending {
            key: Arc::clone(&key),
            generation: self.generation,
            request: Arc::clone(&request),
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
        if self.retries >= max_retries {
            self.phase = JobPhase::Failed;

            return None;
        }

        self.retries += 1;
        self.phase = JobPhase::Retrying;

        let key = self.key.take()?;
        let request = self.last_request.clone()?;
        let cancel = CancelToken::new();
        let pending = Pending {
            key,
            generation: self.generation,
            request,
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

        assert_eq!(first.generation, 1);
        assert_eq!(state.generation(), 1);
        assert_eq!(state.status(true).phase, JobPhase::Running);

        let retry = state.retry(1).expect("retry");
        let retry_key = *retry.key;
        let retry_request = *retry.request;
        let retry_generation = retry.generation;
        let retry_cancel = retry.cancel.clone();

        assert_eq!(retry_key, 1);
        assert_eq!(retry_request, 10);
        assert_eq!(retry_generation, 1);
        assert_eq!(state.status(false).retries, 1);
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
