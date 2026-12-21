//! Defaulted tuning policy for bounded background job services.

/// Default bound on queued job responses when a service does not override it.
const DEFAULT_RESPONSE_QUEUE: usize = 4;

/// Default automatic retry count for failed jobs.
const DEFAULT_MAX_RETRIES: u32 = 1;

/// Tuning policy for bounded background job services.
///
/// Callers that only need the standard service behavior omit the policy; a
/// deliberate override uses [`JobPolicy::builder`] and leaves omitted fields at
/// the service defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobPolicy {
    /// Maximum queued responses retained for the caller.
    response_capacity: usize,

    /// Maximum automatic retries after the first attempt.
    max_retries: u32,
}

impl Default for JobPolicy {
    fn default() -> Self {
        Self::builder().build()
    }
}

#[bon::bon]
impl JobPolicy {
    /// Builds a job policy with optional response-queue and retry overrides.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn configure(
        #[builder(default = DEFAULT_RESPONSE_QUEUE)] response_capacity: usize,
        #[builder(default = DEFAULT_MAX_RETRIES)] max_retries: u32,
    ) -> Self {
        Self {
            response_capacity: response_capacity.max(1),
            max_retries,
        }
    }

    /// Returns the maximum queued responses retained for the caller.
    #[must_use]
    pub const fn response_capacity(&self) -> usize {
        self.response_capacity
    }

    /// Returns the maximum automatic retries after the first attempt.
    #[must_use]
    pub const fn max_retries(&self) -> u32 {
        self.max_retries
    }
}
