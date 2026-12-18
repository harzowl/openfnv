//! Bounded latest-request-wins background jobs with cancellation and retries.
//!
//! Each service owns one named worker thread and a single-slot mailbox. A newer
//! request cancels the running job and replaces any queued request, so stale
//! work stops instead of running to completion. Responses are bounded and
//! dropped oldest-first if the main thread falls behind.

use std::collections::VecDeque;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

mod policy;
mod types;
mod window;

pub use policy::JobPolicy;
pub use types::{JobOutcome, JobPhase, JobResponse, JobStatus};
pub use window::{KeyedService, WindowError, WindowKey, WindowResponse};

/// Cooperative cancellation flag passed to a running job.
#[derive(Clone)]
pub struct CancelToken {
    /// Set by the service when another request supersedes this job.
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    /// Creates an uncancelled token.
    fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Requests cooperative cancellation.
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Returns whether the service has superseded this job.
    ///
    /// Long jobs should poll this between cells, references or other units of
    /// work and return [`JobOutcome::Cancelled`] when it becomes true.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Request envelope stored in the single pending slot.
struct Pending<Re, K> {
    /// Caller-defined key echoed in the response.
    key: Arc<K>,

    /// Generation assigned to the request.
    generation: u64,

    /// Request payload shared between the queue and retry state.
    request: Arc<Re>,

    /// Cancellation flag shared with the worker.
    cancel: CancelToken,
}

/// Single-slot mailbox between the main thread and the worker.
struct Mailbox<Re, K> {
    /// Pending request and closed flag, guarded by the job service.
    state: Mutex<MailboxState<Re, K>>,

    /// Wakes the worker when a request arrives or the service closes.
    wake: Condvar,
}

impl<Re, K> Mailbox<Re, K> {
    /// Waits for the next pending request or returns `None` when closed.
    fn receive(&self) -> Option<Pending<Re, K>> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        loop {
            if let Some(pending) = state.pending.take() {
                return Some(pending);
            }

            if state.closed {
                return None;
            }

            state = self
                .wake
                .wait(state)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// Mutable mailbox fields.
struct MailboxState<Re, K> {
    /// Latest queued request; older queued requests are overwritten.
    pending: Option<Pending<Re, K>>,

    /// Set when the service is dropped so the worker exits.
    closed: bool,
}

/// Bounded response queue that keeps the newest responses.
struct Responses<Re> {
    /// In-flight and queued responses, bounded by capacity.
    queue: Mutex<VecDeque<Re>>,

    /// Maximum queued responses.
    capacity: usize,
}

impl<Re> Responses<Re> {
    /// Pushes one response, dropping the oldest entry when full.
    fn push(&self, response: Re) {
        let mut queue = self
            .queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        while queue.len() >= self.capacity {
            queue.pop_front();
        }

        queue.push_back(response);
    }

    /// Removes the oldest queued response without blocking.
    fn pop(&self) -> Option<Re> {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pop_front()
    }
}

/// Shared worker and caller state for one bounded job service.
pub struct JobService<K, Re, T, E> {
    /// Caller-defined key of the latest accepted request.
    key: Option<Arc<K>>,

    /// Last key accepted through [`Self::submit_if_changed`].
    accepted_key: Option<K>,

    /// Generation of the latest accepted request.
    generation: u64,

    /// Request payload kept so a failed job can be retried without cloning it.
    last_request: Option<Arc<Re>>,

    /// Retry attempts already scheduled for the latest generation.
    retries: u32,

    /// Maximum automatic retries after the initial attempt.
    max_retries: u32,

    /// Cancellation token for the currently running or queued attempt.
    current_cancel: Option<CancelToken>,

    /// Shared mailbox to the worker.
    mailbox: Arc<Mailbox<Re, K>>,

    /// Bounded worker response queue.
    responses: Arc<Responses<JobResponse<K, T, E>>>,

    /// Whether the worker is currently executing a job.
    running: Arc<AtomicBool>,

    /// Latest lifecycle phase tracked by the service.
    phase: JobPhase,

    /// Most recent failure message, when a retry or failure occurred.
    last_error: Option<String>,

    /// Worker thread joined when the service is dropped.
    worker: Option<JoinHandle<()>>,
}

#[bon::bon]
impl<K, Re, T, E> JobService<K, Re, T, E>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    Re: Send + Sync + 'static,
    T: Send + 'static,
    E: fmt::Display + Send + 'static,
{
    /// Starts a named worker thread with the supplied job closure.
    ///
    /// The required thread name and job closure are enforced by the builder.
    /// Omitted policy fields use [`JobPolicy::default`].
    #[builder]
    pub fn new<F>(
        thread_name: impl Into<String>,

        #[builder(default)] policy: JobPolicy,
        mut worker: F,
    ) -> std::io::Result<Self>
    where
        F: FnMut(&Re, &CancelToken) -> JobOutcome<T, E> + Send + 'static,
    {
        let mailbox = Arc::new(Mailbox {
            state: Mutex::new(MailboxState {
                pending: None,
                closed: false,
            }),
            wake: Condvar::new(),
        });
        let capacity = policy.response_capacity();
        let responses = Arc::new(Responses {
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
        });
        let running = Arc::new(AtomicBool::new(false));
        let worker_mailbox = Arc::clone(&mailbox);
        let worker_responses = Arc::clone(&responses);
        let worker_running = Arc::clone(&running);

        let worker = std::thread::Builder::new()
            .name(thread_name.into())
            .spawn(move || {
                worker_loop(
                    &worker_mailbox,
                    &worker_responses,
                    &worker_running,
                    &mut worker,
                );
            })?;

        Ok(Self {
            key: None,
            accepted_key: None,
            generation: 0,
            last_request: None,
            retries: 0,
            max_retries: policy.max_retries(),
            current_cancel: None,
            mailbox,
            responses,
            running,
            phase: JobPhase::Idle,
            last_error: None,
            worker: Some(worker),
        })
    }

    /// Accepts one request, superseding any pending or running job.
    ///
    /// Returns the new generation assigned to the accepted request. Direct
    /// submission always allocates a new generation so a scan can refresh the
    /// same key.
    pub fn submit(&mut self, key: K, request: Re) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.retries = 0;
        self.last_error = None;

        let generation = self.generation;
        self.enqueue(Arc::new(key), Arc::new(request), generation);

        generation
    }

    /// Accepts a request only when its key differs from the last accepted key.
    ///
    /// Returns the new generation when accepted, or `None` when the key was
    /// unchanged. Scene and collision windows use this to suppress repeated
    /// per-frame updates for the same cell and radius until a new key arrives.
    pub fn submit_if_changed(&mut self, key: K, request: Re) -> Option<u64> {
        if self.accepted_key.as_ref() == Some(&key) {
            return None;
        }

        self.accepted_key = Some(key.clone());

        Some(self.submit(key, request))
    }

    /// Queues one attempt and cancels the previous attempt.
    fn enqueue(&mut self, key: Arc<K>, request: Arc<Re>, generation: u64) {
        if let Some(previous) = self.current_cancel.take() {
            previous.cancel();
        }

        let cancel = CancelToken::new();
        let pending = Pending {
            key: Arc::clone(&key),
            generation,
            request: Arc::clone(&request),
            cancel: cancel.clone(),
        };

        {
            let mut state = self
                .mailbox
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            if let Some(previous) = state.pending.take() {
                previous.cancel.cancel();
            }

            state.pending = Some(pending);
            self.mailbox.wake.notify_one();
        }

        self.key = Some(key);
        self.last_request = Some(request);
        self.current_cancel = Some(cancel);
        self.phase = JobPhase::Queued;
    }

    /// Returns the latest accepted generation.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns a snapshot of the latest request's lifecycle state.
    #[must_use]
    pub fn status(&self) -> JobStatus {
        let phase = if self.running.load(Ordering::Acquire)
            && matches!(self.phase, JobPhase::Queued | JobPhase::Running)
        {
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

    /// Polls the oldest queued response, scheduling a retry or discarding stale work.
    ///
    /// Returns only current-generation completed or exhausted results. Stale
    /// generations and cancelled jobs are dropped, and failed jobs are retried
    /// until `max_retries` is reached.
    pub fn poll(&mut self) -> Option<JobResponse<K, T, E>> {
        loop {
            let response = self.responses.pop()?;

            if response.generation != self.generation {
                continue;
            }

            match response.result {
                Ok(value) => {
                    self.phase = JobPhase::Ready;

                    return Some(JobResponse {
                        key: response.key,
                        generation: response.generation,
                        result: Ok(value),
                    });
                }
                Err(error) => {
                    let message = error.to_string();
                    self.last_error = Some(message);

                    if self.retries < self.max_retries {
                        self.retries += 1;
                        self.phase = JobPhase::Retrying;

                        if let (Some(key), Some(request)) =
                            (self.key.take(), self.last_request.clone())
                        {
                            self.enqueue(key, request, self.generation);
                        }

                        continue;
                    }

                    self.phase = JobPhase::Failed;

                    return Some(JobResponse {
                        key: response.key,
                        generation: response.generation,
                        result: Err(error),
                    });
                }
            }
        }
    }
}

impl<K, Re, T, E> Drop for JobService<K, Re, T, E> {
    /// Cancels queued and running work, closes the mailbox and joins the worker.
    fn drop(&mut self) {
        if let Some(cancel) = self.current_cancel.take() {
            cancel.cancel();
        }

        {
            let mut state = self
                .mailbox
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            if let Some(pending) = state.pending.take() {
                pending.cancel.cancel();
            }

            state.closed = true;
        }

        self.mailbox.wake.notify_all();

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Runs the worker loop until the mailbox closes.
fn worker_loop<K, Re, T, E, F>(
    mailbox: &Mailbox<Re, K>,
    responses: &Responses<JobResponse<K, T, E>>,
    running: &AtomicBool,
    worker: &mut F,
) where
    K: Clone + Send + Sync + 'static,
    Re: Send + Sync + 'static,
    T: Send + 'static,
    E: Send + 'static,
    F: FnMut(&Re, &CancelToken) -> JobOutcome<T, E>,
{
    while let Some(pending) = mailbox.receive() {
        if pending.cancel.is_cancelled() {
            continue;
        }

        running.store(true, Ordering::Release);

        let outcome = worker(pending.request.as_ref(), &pending.cancel);
        running.store(false, Ordering::Release);

        if pending.cancel.is_cancelled() {
            continue;
        }

        let result = match outcome {
            JobOutcome::Completed { value } => Ok(value),
            JobOutcome::Failed { error } => Err(error),
            JobOutcome::Cancelled => continue,
        };

        let key = Arc::try_unwrap(pending.key).unwrap_or_else(|key| (*key).clone());
        responses.push(JobResponse {
            key,
            generation: pending.generation,
            result,
        });
    }
}

#[cfg(test)]
mod tests;
