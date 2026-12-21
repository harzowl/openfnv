//! Session-facing script host trait, view and reference/global state.

use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, GameTime, Position};
use openfnv_data::Rotation;

pub(crate) mod actor;
mod adapter;
mod adapter_helpers;
mod adapter_opening;
mod inventory;
mod world;

mod core_trait;
mod inventory_trait;
mod script_trait;
mod view;

pub use core_trait::ScriptCoreHost;
pub use inventory_trait::InventoryHost;
pub use script_trait::ScriptHost;
pub use view::{ActivatorVisual, ActiveActivator, ScriptAngles};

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

/// Cell, weather and timing flags exposed to scripts for one frame.
#[derive(Clone, Copy, Default)]
pub struct ScriptViewContext {
    /// Whether the player's current cell is an interior cell.
    pub interior: bool,

    /// Whether the sky's rain condition currently holds.
    pub raining: bool,

    /// Whether the sky's snow condition currently holds.
    pub snowing: bool,

    /// Share of the current weather in the active transition.
    pub weather_percent: f32,

    /// Current day of week for `GetDayOfWeek`, zero for Sunday.
    pub day_of_week: u32,

    /// Player level used by leveled-list inventory selection.
    pub player_level: u32,

    /// Frame delta in seconds used by per-second script animation commands.
    pub frame_delta: f32,
}

/// Read-only session inputs the script host exposes to commands.
#[derive(Clone, Copy)]
pub struct ScriptView {
    /// Player reference origin at the actor's feet.
    pub feet: Position,

    /// Player reference rotation in record angle order.
    pub rotation: Rotation,

    /// Cell, weather and timing flags.
    pub context: ScriptViewContext,

    /// Active current weather form, when the sky has one.
    pub current_weather: Option<FormId>,

    /// Current game clock time for `GetCurrentTime`.
    pub game_time: GameTime,

    /// Container reference associated with the running script, when any.
    pub container: Option<FormId>,

    /// Cell FormID currently containing the player, when loaded.
    pub player_cell: Option<FormId>,
}

impl Deref for ScriptView {
    type Target = ScriptViewContext;

    fn deref(&self) -> &Self::Target {
        &self.context
    }
}

impl DerefMut for ScriptView {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.context
    }
}

/// Ownership-retention and form-type filters for one typed inventory removal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TypedItemOptions {
    /// Whether moved stacks keep their original owner form.
    pub retain_ownership: bool,

    /// Engine form type; zero removes nothing and negative removes all types.
    pub item_type: i32,
}

/// Parameters for one typed inventory removal or transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedItemFilter {
    /// Reference whose inventory is edited.
    pub owner: FormId,

    /// Optional destination container reference.
    pub target: Option<FormId>,

    /// Ownership and form-type filter options.
    pub options: TypedItemOptions,

    /// Optional holdout form list excluded from the removal.
    pub exception: Option<FormId>,
}

impl Deref for TypedItemFilter {
    type Target = TypedItemOptions;

    fn deref(&self) -> &Self::Target {
        &self.options
    }
}

impl DerefMut for TypedItemFilter {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.options
    }
}
