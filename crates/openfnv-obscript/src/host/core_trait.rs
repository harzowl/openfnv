//! Core time, global, reference-transform and weather host operations.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::GameSettingValue;

use super::super::error::ScriptError;
use super::ScriptAngles;

/// Core host state for time, globals, reference transforms and weather.
pub trait ScriptCoreHost {
    /// Returns whether the sky's rain condition holds.
    fn is_raining(&self) -> bool;

    /// Returns whether the sky's snow condition holds.
    fn is_snowing(&self) -> bool;

    /// Returns the current weather form, when present.
    fn current_weather(&self) -> Option<FormId>;

    /// Returns the active weather transition percentage.
    fn weather_percent(&self) -> f32;

    /// Returns the time value for `GetSecondsPassed`.
    fn seconds_passed(&self) -> f64;

    /// Returns the current game clock time.
    fn game_time(&self) -> GameTime;

    /// Returns the current day of week, zero for Sunday.
    fn day_of_week(&self) -> u32;

    /// Draws one random percentage from zero through ninety-nine.
    fn random_percent(&mut self) -> u32;

    /// Reads a global variable by form ID.
    fn global_value(&self, form: FormId) -> Result<f64, ScriptError>;

    /// Reads one loaded game setting by editor ID.
    fn game_setting_value(&self, editor_id: &str) -> Option<GameSettingValue>;

    /// Writes a global variable float value.
    fn set_global(&mut self, form: FormId, value: f32) -> Result<(), ScriptError>;

    /// Requests a global time multiplier and audio ignore flag.
    fn set_time_multiplier(
        &mut self,
        multiplier: f32,
        ignore_audio: bool,
    ) -> Result<(), ScriptError>;

    /// Reads a local variable from another quest script.
    fn remote_variable(&self, form: FormId, kind: u8, id: u16) -> Result<f64, ScriptError>;

    /// Writes one local variable in another quest script for this frame.
    fn set_remote_variable(
        &mut self,
        _form: FormId,
        _kind: u8,
        _id: u16,
        _value: f64,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Reads a reference's world position.
    fn reference_position(&self, form: FormId) -> Result<Position, ScriptError>;

    /// Reads a reference's rotation as X, Y and Z degrees.
    fn reference_angles(&self, form: FormId) -> Result<ScriptAngles, ScriptError>;

    /// Reads a reference's uniform scale.
    fn reference_scale(&self, form: FormId) -> Result<f32, ScriptError>;

    /// Sets one world-position component.
    fn set_reference_position(
        &mut self,
        form: FormId,
        axis: u8,
        value: GameUnits,
    ) -> Result<(), ScriptError>;

    /// Sets one rotation angle in degrees.
    fn set_reference_angle(
        &mut self,
        form: FormId,
        axis: u8,
        value: Degrees,
    ) -> Result<(), ScriptError>;

    /// Sets a reference's uniform scale.
    fn set_reference_scale(&mut self, form: FormId, scale: f32) -> Result<(), ScriptError>;

    /// Returns whether a reference is disabled, including pending actions.
    fn reference_disabled(&self, form: FormId) -> Result<bool, ScriptError>;

    /// Queues or applies an enable or disable with its fade flag.
    fn set_reference_enabled(
        &mut self,
        form: FormId,
        enabled: bool,
        fade: bool,
    ) -> Result<(), ScriptError>;

    /// Moves a reference to a target plus offsets.
    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: Offset,
    ) -> Result<(), ScriptError>;

    /// Returns whether moves go through the task queue.
    fn task_queue_active(&self) -> bool;

    /// Sets a quest's script processing delay.
    fn set_quest_delay(&mut self, form: FormId, delay: Seconds) -> Result<(), ScriptError>;

    /// Requests one non-forcing weather change.
    fn set_weather(&mut self, weather: FormId, override_others: bool) -> Result<(), ScriptError>;

    /// Requests one immediate weather change.
    fn force_weather(&mut self, weather: FormId, override_mode: bool) -> Result<(), ScriptError>;

    /// Requests releasing a pinned weather override.
    fn release_weather_override(&mut self) -> Result<(), ScriptError>;

    /// Returns whether a reference's cell is an interior cell.
    fn is_in_interior(&self, form: FormId) -> Result<bool, ScriptError>;
}
