//! The original fixed-step accumulator.

use openfnv_core::Seconds;

/// The largest elapsed time kept in the accumulator, 166.67 ms.
const MAX_ACCUMULATED_SECONDS: f32 = 0.166_67;

/// The ordinary step cap.
const MAX_STEPS: u32 = 3;

/// The quick-sim step cap.
const QUICK_SIM_STEPS: u32 = 1;

/// 60 Hz nominal step before the time scale is applied.
const DEFAULT_STEP_BASE: f32 = 1.0 / 60.0;

/// Number of fixed steps to run for one clock advance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepCount {
    /// Fixed steps to run.
    value: u32,
}

impl StepCount {
    /// Wraps a fixed-step count.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    /// Returns the fixed-step count.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.value
    }
}

/// The result of one clock advance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepPlan {
    /// Number of fixed steps to run.
    pub steps: StepCount,

    /// Length of each step in seconds.
    pub quantum: Seconds,
}

/// The original accumulator and step policy.
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsClock {
    /// Unconsumed elapsed time.
    accumulator: f32,

    /// Multiplier applied to the nominal step before clamping.
    time_scale: f32,

    /// Nominal step before the time scale.
    step_base: f32,

    /// Whether quick-sim limits the step count to one.
    quick_sim: bool,
}

impl Default for PhysicsClock {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsClock {
    /// Creates a clock with time scale one and a 1/60 s base step.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            accumulator: 0.0,
            time_scale: 1.0,
            step_base: DEFAULT_STEP_BASE,
            quick_sim: false,
        }
    }

    /// Sets the global time scale, which stretches the step quantum.
    pub fn set_time_scale(&mut self, time_scale: f32) {
        self.time_scale = time_scale;
    }

    /// Sets the nominal step before the time scale.
    pub fn set_step_base(&mut self, step_base: Seconds) {
        self.step_base = step_base.value();
    }

    /// Enables or disables quick-sim, which caps a frame at one step.
    pub fn set_quick_sim(&mut self, quick_sim: bool) {
        self.quick_sim = quick_sim;
    }

    /// Returns the unconsumed elapsed time.
    #[must_use]
    pub const fn accumulator(&self) -> Seconds {
        Seconds::new(self.accumulator)
    }

    /// Adds elapsed time and returns the steps to run.
    ///
    /// Non-finite or negative deltas are ignored, and the accumulator is
    /// clamped to 166.67 ms.
    ///
    /// ```
    /// # use openfnv_core::Seconds;
    /// # use openfnv_physics::PhysicsClock;
    /// let mut clock = PhysicsClock::new();
    /// let plan = clock.advance(Seconds::new(1.0 / 30.0));
    ///
    /// for _ in 0..plan.steps.value() {
    ///     // Step the world by `plan.quantum` seconds.
    /// }
    /// ```
    pub fn advance(&mut self, delta: Seconds) -> StepPlan {
        let delta = delta.value();

        if delta.is_finite() && delta > 0.0 {
            self.accumulator = (self.accumulator + delta).min(MAX_ACCUMULATED_SECONDS);
        }

        let quantum = self.step_base * self.time_scale;

        if !quantum.is_finite() || quantum <= 0.0 {
            return StepPlan {
                steps: StepCount::new(0),
                quantum: Seconds::ZERO,
            };
        }

        let available = (self.accumulator / quantum).floor() as u32;
        let limit = if self.quick_sim {
            QUICK_SIM_STEPS
        } else {
            MAX_STEPS
        };
        let steps = available.min(limit);

        if steps > 0 {
            self.accumulator = (self.accumulator - steps as f32 * quantum).max(0.0);
        }

        StepPlan {
            steps: StepCount::new(steps),
            quantum: Seconds::new(quantum),
        }
    }
}
