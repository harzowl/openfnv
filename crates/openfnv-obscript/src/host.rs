//! Session-facing script host trait, view and reference/global state.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::{GameSettingValue, Rotation, Transform};

use super::error::ScriptError;

mod actor;
mod actor_edit;
mod actor_faction_edit;
mod actor_faction_query;
mod actor_faction_query_impl;
mod actor_query;
mod actor_query_impl;
mod actor_query_support;
mod actor_state_edit;
pub(crate) mod actor_support;
mod actor_value_edit;
mod adapter;
mod inventory;
mod world;
mod world_edit;
mod world_query;
mod world_support;

pub use actor::ActorHost;
pub use actor_edit::{ActorFactionEditHost, ActorStateEditHost, ActorValueEditHost};
pub use actor_faction_query::ActorFactionQueryHost;
pub use actor_query::ActorQueryHost;
pub(crate) use adapter::{HostAdapter, perform_move};
pub(crate) use inventory::ensure_inventory;
pub use world::{WorldEditHost, WorldHost, WorldQueryHost};
pub(crate) use world_support::in_my_owned_cell;

/// Script-level form ID that names the player reference in compiled data.
pub(crate) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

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

    /// Container reference associated with the running script, when any.
    pub container: Option<FormId>,

    /// Player level used by leveled-list inventory selection.
    pub player_level: u32,

    /// Cell FormID currently containing the player, when loaded.
    pub player_cell: Option<FormId>,

    /// Frame delta in seconds used by per-second script animation commands.
    pub frame_delta: f32,
}

/// Parameters for one typed inventory removal or transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedItemFilter {
    /// Reference whose inventory is edited.
    pub owner: FormId,

    /// Optional destination container reference.
    pub target: Option<FormId>,

    /// Whether moved stacks keep their original owner form.
    pub retain_ownership: bool,

    /// Engine form type; zero removes nothing and negative removes all types.
    pub item_type: i32,

    /// Optional holdout form list excluded from the removal.
    pub exception: Option<FormId>,
}

/// Inventory, equipment and container operations exposed to commands.
pub trait InventoryHost {
    /// Returns the total count of one item held by a reference.
    fn item_count(&mut self, owner: FormId, item: FormId) -> Result<i32, ScriptError>;

    /// Adds one item stack to a reference inventory.
    fn add_item(
        &mut self,
        owner: FormId,
        item: FormId,
        count: i32,
        health: Option<f32>,
    ) -> Result<(), ScriptError>;

    /// Removes up to `count` items and returns the removed quantity.
    fn remove_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<i32, ScriptError>;

    /// Moves or clears every item in a reference inventory.
    fn remove_all_items(
        &mut self,
        owner: FormId,
        target: Option<FormId>,
        retain_ownership: bool,
    ) -> Result<(), ScriptError>;

    /// Copies every item in a reference inventory to another inventory.
    fn duplicate_all_items(
        &mut self,
        owner: FormId,
        target: FormId,
        retain_ownership: bool,
    ) -> Result<(), ScriptError>;

    /// Moves or clears items matching one form type or all types.
    fn remove_all_typed_items(&mut self, filter: TypedItemFilter) -> Result<(), ScriptError>;

    /// Restores a reference inventory to its base container contents.
    fn reset_inventory(&mut self, owner: FormId) -> Result<(), ScriptError>;

    /// Returns the number of distinct positive item stacks.
    fn inventory_count(&mut self, owner: FormId) -> Result<i32, ScriptError>;

    /// Marks one item stack equipped or unequipped.
    fn equip_item(
        &mut self,
        owner: FormId,
        item: FormId,
        equipped: bool,
    ) -> Result<(), ScriptError>;

    /// Returns whether one item is equipped on a reference.
    fn is_equipped(&mut self, owner: FormId, item: FormId) -> Result<bool, ScriptError>;

    /// Sets one item base form's value through an item reference.
    fn set_item_value(&mut self, item_ref: FormId, value: i32) -> Result<(), ScriptError>;

    /// Returns a reference's barter gold override or default.
    fn barter_gold(&self, form: FormId) -> Result<i32, ScriptError>;

    /// Sets a reference's barter gold.
    fn set_barter_gold(&mut self, form: FormId, value: i32) -> Result<(), ScriptError>;

    /// Adds a delta to a reference's barter gold.
    fn mod_barter_gold(&mut self, form: FormId, delta: i32) -> Result<(), ScriptError>;

    /// Returns the player's cumulative amount sold stolen.
    fn amount_sold_stolen(&self) -> i32;

    /// Adds a delta to the player's amount sold stolen.
    fn mod_amount_sold_stolen(&mut self, delta: i32);

    /// Sets whether the player can use power armor.
    fn set_pc_can_use_power_armor(&mut self, enabled: bool);

    /// Sets or clears a reference's merchant container.
    fn set_merchant_container(
        &mut self,
        form: FormId,
        container: Option<FormId>,
    ) -> Result<(), ScriptError>;

    /// Sets a door reference's minimal-use flag.
    fn set_minimal_use(&mut self, form: FormId, minimal: bool) -> Result<(), ScriptError>;

    /// Returns the container passed to the running script, when any.
    fn script_container(&self) -> Option<FormId>;

    /// Returns the total equipped armor rating for a reference.
    fn armor_rating(&mut self, owner: FormId) -> Result<f64, ScriptError>;

    /// Returns the upper-body armor class for a reference.
    fn armor_rating_upper_body(&mut self, owner: FormId) -> Result<f64, ScriptError>;

    /// Returns the equipped armor and clothing value for a reference.
    fn clothing_value(&mut self, owner: FormId) -> Result<f64, ScriptError>;
}

/// Command side of the script VM, implemented by the session host adapter.
pub trait ScriptHost: InventoryHost + WorldHost + ActorHost {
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
