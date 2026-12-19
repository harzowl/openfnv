//! Session-facing script host trait, view and reference/global state.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::{GameSettingValue, Rotation};

use super::error::ScriptError;
use super::state::{DisabledControls, PlayerProfile, ScriptAction};

pub(crate) mod actor;
mod adapter;
mod adapter_helpers;
mod adapter_opening;
mod inventory;
mod world;

mod view;

pub use view::{ActiveActivator, ScriptAngles};

pub use actor::{
    ActorFactionEditHost, ActorFactionQueryHost, ActorHost, ActorQueryHost, ActorStateEditHost,
    ActorValueEditHost,
};
pub(crate) use adapter::HostAdapter;
pub(crate) use adapter_helpers::perform_move;
pub(crate) use inventory::ensure_inventory;
pub(crate) use world::support::in_my_owned_cell;
pub use world::{WorldEditHost, WorldHost, WorldQueryHost};

/// Script-level form ID that names the player reference in compiled data.
pub(crate) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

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

/// Command side of the script VM, implemented by the session host adapter.
pub trait ScriptHost: ScriptCoreHost + InventoryHost + WorldHost + ActorHost {
    /// Queues one session or host action raised by a script.
    fn push_action(&mut self, _action: ScriptAction) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns the selected message-box button and clears it.
    fn take_button_pressed(&mut self) -> i32 {
        -1
    }

    /// Returns the current player identity and character-creation profile.
    fn player_profile(&self) -> PlayerProfile {
        PlayerProfile::default()
    }

    /// Replaces the current player profile.
    fn set_player_profile(&mut self, _profile: PlayerProfile) {}

    /// Changes one actor's sex, updating the player profile for the player.
    fn sex_change(&mut self, _actor: FormId, _male: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns whether the player is currently in character generation.
    fn in_chargen(&self) -> bool {
        false
    }

    /// Records whether the player is in character generation.
    fn set_in_chargen(&mut self, _value: bool) {}

    /// Returns whether one skill is a current player tag skill.
    fn is_player_tag_skill(&self, _skill: openfnv_data::ActorValue) -> bool {
        false
    }

    /// Sets one player class tag-skill slot.
    fn set_player_tag_skill(
        &mut self,
        _skill: openfnv_data::ActorValue,
        _slot: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns whether Hardcore mode is enabled.
    fn is_hardcore(&self) -> bool {
        false
    }

    /// Enables or disables Hardcore survival rules.
    fn set_hardcore(&mut self, _enabled: bool) {}

    /// Returns the disabled player control categories.
    fn player_controls(&self) -> DisabledControls {
        DisabledControls::default()
    }

    /// Replaces the disabled player control categories.
    fn set_player_controls(&mut self, _controls: DisabledControls) {}

    /// Returns whether an actor is currently talking.
    fn is_talking(&self, _actor: FormId) -> bool {
        false
    }

    /// Returns whether a reference is the current event action reference.
    fn is_action_ref(&self, _owner: FormId, _target: FormId) -> bool {
        false
    }

    /// Returns the furniture reference currently used by an actor.
    fn current_furniture_ref(&self, _actor: FormId) -> Option<FormId> {
        None
    }

    /// Returns whether an actor currently uses a furniture reference.
    fn is_current_furniture_ref(&self, actor: FormId, furniture: FormId) -> bool {
        self.current_furniture_ref(actor) == Some(furniture)
    }

    /// Returns whether an image-space modifier form is active.
    fn is_image_space_active(&self, _modifier: FormId) -> bool {
        false
    }

    /// Applies one image-space modifier to the active list.
    fn apply_image_space(
        &mut self,
        _modifier: FormId,
        _duration: Option<Seconds>,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Removes one image-space modifier from the active list.
    fn remove_image_space(&mut self, _modifier: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns the quest stage, or zero before any stage is set.
    fn quest_stage(&self, _quest: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether one quest stage was set.
    fn stage_done(&self, _quest: FormId, _stage: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether a quest is running.
    fn quest_running(&self, _quest: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether a quest is completed.
    fn quest_completed(&self, _quest: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Sets a quest stage and queues its stage script.
    fn set_stage(&mut self, _quest: FormId, _stage: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Starts a quest.
    fn start_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Stops a quest.
    fn stop_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Completes a quest.
    fn complete_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Marks one quest objective visible in the HUD.
    fn set_objective_displayed(
        &mut self,
        _quest: FormId,
        _objective: i32,
        _state: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Marks one quest objective complete on the quest tracker.
    fn set_objective_completed(
        &mut self,
        _quest: FormId,
        _objective: i32,
        _state: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Reports whether one quest objective is visible in the HUD.
    fn objective_displayed(&self, _quest: FormId, _objective: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Reports whether one quest objective is marked complete.
    fn objective_completed(&self, _quest: FormId, _objective: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Completes every objective on a quest.
    fn complete_all_objectives(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets whether objectives display automatically.
    fn set_auto_display_objectives(&mut self, _enabled: bool) {}
}
