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
mod state;
mod types;
mod window;

use state::{JobState, Pending};

pub use policy::JobPolicy;
pub use types::{JobCounters, JobOutcome, JobPhase, JobResponse, JobStatus};
pub use window::{KeyedService, WindowError, WindowKey, WindowResponse, WindowResult, WindowSpec};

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

/// Shared mailbox, response queue and worker activity flag.
struct JobChannels<Re, K, T, E> {
    /// Shared mailbox to the worker.
    mailbox: Arc<Mailbox<Re, K>>,

    /// Bounded worker response queue.
    responses: Arc<Responses<JobResponse<K, T, E>>>,

    /// Whether the worker is currently executing a job.
    running: Arc<AtomicBool>,
}

impl<Re, K, T, E> Clone for JobChannels<Re, K, T, E> {
    fn clone(&self) -> Self {
        Self {
            mailbox: Arc::clone(&self.mailbox),
            responses: Arc::clone(&self.responses),
            running: Arc::clone(&self.running),
        }
    }
}

impl<Re, K, T, E> JobChannels<Re, K, T, E> {
    /// Creates the shared mailbox, response queue and running flag.
    fn new(capacity: usize) -> Self {
        Self {
            mailbox: Arc::new(Mailbox {
                state: Mutex::new(MailboxState {
                    pending: None,
                    closed: false,
                }),
                wake: Condvar::new(),
            }),
            responses: Arc::new(Responses {
                queue: Mutex::new(VecDeque::with_capacity(capacity)),
                capacity,
            }),
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Queues one accepted attempt, cancelling any pending mailbox request.
    fn enqueue(&self, pending: Pending<Re, K>) {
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

    /// Closes the mailbox, cancels pending work and wakes the worker.
    fn close(&self) {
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
    }

    /// Records whether the worker is executing a job.
    fn set_running(&self, running: bool) {
        self.running.store(running, Ordering::Release);
    }

    /// Returns whether the worker is currently executing a job.
    fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }
}

/// Shared worker and caller state for one bounded job service.
pub struct JobService<K, Re, T, E> {
    /// Retry and response queue policy supplied at construction.
    policy: JobPolicy,

    /// Request lifecycle state for the latest accepted request.
    state: JobState<K, Re>,

    /// Shared mailbox, response queue and worker activity flag.
    channels: JobChannels<Re, K, T, E>,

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
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn spawn<F>(
        thread_name: impl Into<String>,

        #[builder(default = JobPolicy::default())] policy: JobPolicy,
        mut worker: F,
    ) -> std::io::Result<Self>
    where
        F: FnMut(&Re, &CancelToken) -> JobOutcome<T, E> + Send + 'static,
    {
        let channels = JobChannels::new(policy.response_capacity());
        let worker_channels = channels.clone();

        let worker = std::thread::Builder::new()
            .name(thread_name.into())
            .spawn(move || {
                worker_loop(&worker_channels, &mut worker);
            })?;

        Ok(Self {
            policy,
            state: JobState::new(),
            channels,
            worker: Some(worker),
        })
    }

    /// Accepts one request, superseding any pending or running job.
    ///
    /// Returns the new generation assigned to the accepted request. Direct
    /// submission always allocates a new generation so a scan can refresh the
    /// same key.
    pub fn submit(&mut self, key: K, request: Re) -> u64 {
        let pending = self.state.accept(key, request);
        let generation = pending.accepted.generation();

        self.channels.enqueue(pending);

        generation
    }

    /// Accepts a request only when its key differs from the last accepted key.
    ///
    /// Returns the new generation when accepted, or `None` when the key was
    /// unchanged. Scene and collision windows use this to suppress repeated
    /// per-frame updates for the same cell and radius until a new key arrives.
    pub fn submit_if_changed(&mut self, key: K, request: Re) -> Option<u64> {
        if !self.state.accept_changed(&key) {
            return None;
        }

        Some(self.submit(key, request))
    }

    /// Returns the latest accepted generation.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.state.generation()
    }

    /// Returns a snapshot of the latest request's lifecycle state.
    #[must_use]
    pub fn status(&self) -> JobStatus {
        self.state.status(self.channels.is_running())
    }

    /// Polls the oldest queued response, scheduling a retry or discarding stale work.
    ///
    /// Returns only current-generation completed or exhausted results. Stale
    /// generations and cancelled jobs are dropped, and failed jobs are retried
    /// until `max_retries` is reached.
    pub fn poll(&mut self) -> Option<JobResponse<K, T, E>> {
        loop {
            let response = self.channels.responses.pop()?;

            if response.generation != self.state.generation() {
                continue;
            }

            match response.result {
                Ok(value) => {
                    self.state.finish_success();

                    return Some(JobResponse {
                        key: response.key,
                        generation: response.generation,
                        result: Ok(value),
                    });
                }
                Err(error) => {
                    self.state.record_error(error.to_string());

                    if let Some(pending) = self.state.retry(self.policy.max_retries()) {
                        self.channels.enqueue(pending);

                        continue;
                    }

                    self.state.fail();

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
        if let Some(cancel) = self.state.take_cancel() {
            cancel.cancel();
        }

        self.channels.close();

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Runs the worker loop until the mailbox closes.
fn worker_loop<K, Re, T, E, F>(channels: &JobChannels<Re, K, T, E>, worker: &mut F)
where
    K: Clone + Send + Sync + 'static,
    Re: Send + Sync + 'static,
    T: Send + 'static,
    E: Send + 'static,
    F: FnMut(&Re, &CancelToken) -> JobOutcome<T, E>,
{
    while let Some(pending) = channels.mailbox.receive() {
        if pending.cancel.is_cancelled() {
            continue;
        }

        channels.set_running(true);

        let outcome = worker(pending.accepted.request(), &pending.cancel);
        channels.set_running(false);

        if pending.cancel.is_cancelled() {
            continue;
        }

        let result = match outcome {
            JobOutcome::Completed { value } => Ok(value),
            JobOutcome::Failed { error } => Err(error),
            JobOutcome::Cancelled => continue,
        };

        let generation = pending.accepted.generation();
        let key = Arc::try_unwrap(pending.accepted.into_key()).unwrap_or_else(|key| (*key).clone());
        channels.responses.push(JobResponse {
            key,
            generation,
            result,
        });
    }
}

#[cfg(test)]
mod tests;
