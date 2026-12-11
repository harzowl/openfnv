//! The own-format quicksave state.

use bevy::prelude::Vec3;
use openfnv_formats::FormId;
use openfnv_game::{ActiveAidEffect, ActorSnapshot, MapSnapshot, PlayerAmmo, WeaponState};
use serde::{Deserialize, Serialize};

/// The loop state carried by a quicksave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveState {
    /// Capsule centre in game units.
    pub position: Vec3,

    /// Yaw around world Y, in radians.
    pub yaw: f32,

    /// Pitch around the local X axis, in radians.
    pub pitch: f32,

    /// Player health.
    pub health: HealthSave,

    /// Player inventory stacks.
    pub inventory: Vec<SavedItem>,

    /// Equipped items.
    pub equipment: EquipmentSave,

    /// Equipped weapon magazine state.
    pub ammo: PlayerAmmo,

    /// Active timed aid effects.
    pub aid: Vec<ActiveAidEffect>,

    /// Live container state.
    pub containers: Vec<ContainerSave>,

    /// Containers saved when their cell detached.
    pub detached: Vec<DetachedContainerSave>,

    /// Game clock and weather identity.
    pub clock: ClockSave,

    /// Seen grids and discovered markers.
    pub map: MapSnapshot,

    /// Placed actor state.
    pub actors: Vec<ActorSnapshot>,

    /// World item references the player has taken.
    pub picked_up: Vec<FormId>,

    /// Worldspace editor ID.
    pub worldspace: String,

    /// Cell editor ID.
    pub cell: String,

    /// Whether the saved cell is an interior.
    pub interior: bool,
}

/// Player health values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HealthSave {
    /// Current health.
    pub current: f32,

    /// Maximum health.
    pub max: f32,
}

/// Equipped item FormIDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentSave {
    /// Equipped weapon instance.
    pub weapon: Option<u64>,

    /// Equipped apparel.
    pub apparel: Option<FormId>,
}

/// One inventory stack's saved identity and count.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedItem {
    /// The item base FormID.
    pub item: FormId,

    /// The stack count.
    pub count: i32,

    /// Weapon instance ID, when the entry is a weapon.
    #[serde(default)]
    pub instance: Option<u64>,

    /// Weapon condition, ammo and mods, when the entry is a weapon.
    #[serde(default)]
    pub weapon: Option<WeaponState>,
}

/// One live container's saved state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContainerSave {
    /// The reference FormID.
    pub reference: FormId,

    /// Remaining item stacks.
    pub items: Vec<SavedItem>,

    /// Whether the player emptied it.
    pub looted: bool,
}

/// One detached container in the save payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetachedContainerSave {
    /// The saved reference FormID.
    pub reference: FormId,

    /// Saved item stacks.
    pub items: Vec<SavedItem>,

    /// Whether the container was emptied.
    pub looted: bool,

    /// Saved game hour when the cell detached.
    pub detached_at: f64,

    /// Whether the zone vetoes resets.
    pub never_reset: bool,
}

/// Game clock and weather identity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClockSave {
    /// Absolute game hours since the session started.
    pub total_hours: f64,

    /// Time of day in hours.
    pub hour: f32,

    /// Game minutes per real minute.
    pub timescale: f32,

    /// Weather Editor ID.
    pub label: Option<String>,

    /// Climate Editor ID.
    pub climate: Option<String>,
}
