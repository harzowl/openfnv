//! Session-facing script host trait, view and reference/global state.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::{GameSettingValue, Rotation, Transform};

use super::error::ScriptError;

mod adapter;

pub(crate) use adapter::{HostAdapter, perform_move};

/// Script-level form ID that names the player reference in compiled data.
pub(super) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// One script-driven activator reference that should render now.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveActivator {
    /// Placed reference form that owns this activator.
    pub form: FormId,

    /// Model path relative to `Data\Meshes`.
    pub model: String,

    /// Placed world position and rotation.
    pub transform: Transform,

    /// Uniform reference scale.
    pub scale: f32,
}

/// Reference rotation angles in degrees with named axes.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScriptAngles {
    /// Rotation around X in degrees.
    pub x: f64,

    /// Rotation around Y in degrees.
    pub y: f64,

    /// Rotation around Z in degrees.
    pub z: f64,
}

/// Read-only session inputs the script host exposes to commands.
#[derive(Clone, Copy)]
pub struct ScriptView {
    /// Player reference origin at the actor's feet.
    pub feet: Position,

    /// Player reference rotation in record angle order.
    pub rotation: Rotation,

    /// Whether the player's current cell is an interior cell.
    pub interior: bool,

    /// Whether the sky's rain condition currently holds.
    pub raining: bool,

    /// Whether the sky's snow condition currently holds.
    pub snowing: bool,

    /// Active current weather form, when the sky has one.
    pub current_weather: Option<FormId>,

    /// Share of the current weather in the active transition.
    pub weather_percent: f32,

    /// Current game clock time for `GetCurrentTime`.
    pub game_time: GameTime,

    /// Current day of week for `GetDayOfWeek`, zero for Sunday.
    pub day_of_week: u32,
}

/// Command side of the script VM, implemented by the session host adapter.
pub trait ScriptHost {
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
