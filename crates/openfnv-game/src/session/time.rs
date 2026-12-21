use openfnv_core::{GameTime, Seconds};
use openfnv_physics::{PhysicsClock, StepPlan};

/// Calendar hour and elapsed days tracked by the session clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CalendarClock {
    /// Hour of day, clamped to `0..24` by clock advance.
    pub(crate) game_hour: f32,

    /// Whole game days passed since the session started.
    pub(crate) days_passed: u32,
}

/// Time-scale multipliers applied to the calendar and audio clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TimeScaleState {
    /// Game hours per real second from `TimeScale`.
    pub(crate) hours_per_second: f32,

    /// Global script time multiplier applied to simulation and scripts.
    pub(crate) global_time_multiplier: f32,

    /// Whether audio playback ignores the global time multiplier.
    pub(crate) audio_ignore_time_multiplier: bool,
}

/// Real play time accumulated for the save header.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlayTime {
    /// Total real play time for the save header, in seconds.
    pub(crate) seconds: f64,
}

/// Owns session time progression, time scale and play-time accounting.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SessionTime {
    /// Fixed-step physics clock.
    pub(crate) clock: PhysicsClock,

    /// Hour of day and elapsed game days.
    pub(crate) calendar: CalendarClock,

    /// Time scale and global multiplier settings.
    pub(crate) scale: TimeScaleState,

    /// Accumulated real play time.
    pub(crate) play_time: PlayTime,
}

impl SessionTime {
    /// Builds session time from the loaded `TimeScale` and initial hour.
    pub(crate) fn new(time_scale: f32, initial_hour: f32) -> Self {
        Self {
            clock: PhysicsClock::new(),
            calendar: CalendarClock {
                game_hour: initial_hour,
                days_passed: 0,
            },
            scale: TimeScaleState {
                hours_per_second: time_scale / 3600.0,
                global_time_multiplier: 1.0,
                audio_ignore_time_multiplier: false,
            },
            play_time: PlayTime { seconds: 0.0 },
        }
    }

    /// Advances play time and calendar clock for one host frame.
    ///
    /// Returns the scaled elapsed time used by simulation and scripts.
    pub(crate) fn advance(&mut self, delta: Seconds) -> f32 {
        let elapsed = delta.value();
        let scaled_elapsed = elapsed * self.simulation_time_multiplier();

        if elapsed.is_finite() && elapsed > 0.0 {
            self.play_time.seconds += f64::from(elapsed);
        }

        let advanced = self.calendar.game_hour + scaled_elapsed * self.scale.hours_per_second;
        let days = (advanced / 24.0).floor();

        if days >= 1.0 {
            self.calendar.days_passed = self.calendar.days_passed.wrapping_add(days as u32);
        }

        self.calendar.game_hour = advanced.rem_euclid(24.0);

        scaled_elapsed
    }

    /// Advances the fixed-step accumulator for one scaled frame interval.
    pub(crate) fn step_plan(&mut self, scaled_elapsed: f32) -> StepPlan {
        self.clock.advance(Seconds::new(scaled_elapsed))
    }

    /// Returns the non-negative time multiplier used for simulation steps.
    pub(crate) fn simulation_time_multiplier(&self) -> f32 {
        if self.scale.global_time_multiplier.is_finite() {
            self.scale.global_time_multiplier.max(0.0)
        } else {
            0.0
        }
    }

    /// Returns the session hour as a game time value.
    pub(crate) const fn game_time(&self) -> GameTime {
        GameTime::from_hours(self.calendar.game_hour)
    }

    /// Sets the hour of day, wrapping values outside `0..24`.
    pub(crate) fn set_game_time(&mut self, hour: GameTime) {
        self.calendar.game_hour = hour.wrapped().hours();
    }

    /// Returns whole seconds of play time for the save header.
    pub(crate) fn play_time_seconds_u32(&self) -> u32 {
        self.play_time
            .seconds
            .floor()
            .clamp(0.0, f64::from(u32::MAX)) as u32
    }

    /// Replaces the saved play-time seconds from an integer header value.
    pub(crate) fn set_play_time_header(&mut self, seconds: u32) {
        self.play_time.seconds = f64::from(seconds);
    }

    /// Sets the global time multiplier and audio ignore flag.
    pub(crate) fn set_global_time_multiplier(&mut self, multiplier: f32, ignore_audio: bool) {
        self.scale.global_time_multiplier = multiplier;
        self.scale.audio_ignore_time_multiplier = ignore_audio;
    }
}
