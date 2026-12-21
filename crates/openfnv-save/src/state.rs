//! Session state stored in an OpenFNV save.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::{CellGrid, InventoryStackCore, Transform};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::header::Header;

mod character;
mod script;

pub use character::*;
pub use script::*;

/// Where the player was when the save was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// An interior cell with a fixed FormID.
    Interior {
        /// Cell FormID.
        #[serde(with = "crate::serde_fields::form_id")]
        cell: FormId,
    },

    /// An exterior cell addressed by worldspace and grid square.
    Exterior {
        /// Worldspace FormID.
        #[serde(with = "crate::serde_fields::form_id")]
        worldspace: FormId,

        /// Exterior cell grid coordinates.
        #[serde(with = "crate::serde_fields::cell_grid")]
        grid: CellGrid,
    },
}

/// Numeric value stored for one changed global.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct GlobalValue {
    /// Saved numeric value.
    #[serde(default)]
    pub value: f32,
}

/// One changed global value stored in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChangedGlobal {
    /// Global FormID.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Saved numeric value.
    #[serde(flatten)]
    pub amount: GlobalValue,
}

impl Deref for ChangedGlobal {
    type Target = GlobalValue;

    fn deref(&self) -> &Self::Target {
        &self.amount
    }
}

impl DerefMut for ChangedGlobal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.amount
    }
}

/// One saved inventory stack on a holder reference.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedInventoryStack {
    /// Shared item, state and source links.
    pub core: InventoryStackCore,
}

impl Deref for SavedInventoryStack {
    type Target = InventoryStackCore;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for SavedInventoryStack {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

/// Saved runtime inventory for one holder form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedInventory {
    /// FormID of the reference owning this inventory.
    #[serde(with = "crate::serde_fields::form_id")]
    pub holder: FormId,

    /// Saved stacks in order.
    #[serde(default)]
    pub stacks: Vec<SavedInventoryStack>,
}

/// Overridden numeric value of one item base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemBaseValue {
    /// Overridden base value.
    #[serde(default)]
    pub value: i32,
}

/// Saved item base value override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedItemValue {
    /// Form of the item whose base value is overridden.
    #[serde(with = "crate::serde_fields::form_id")]
    pub item: FormId,

    /// Overridden base value.
    #[serde(flatten)]
    pub amount: ItemBaseValue,
}

impl Deref for SavedItemValue {
    type Target = ItemBaseValue;

    fn deref(&self) -> &Self::Target {
        &self.amount
    }
}

impl DerefMut for SavedItemValue {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.amount
    }
}

/// Saved inventory-related reference overrides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedReferenceInventory {
    /// FormID of the reference holding the override.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Barter gold override, when set.
    #[serde(default)]
    pub barter_gold: Option<i32>,

    /// Merchant container override, when set.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub merchant_container: Option<FormId>,

    /// Door minimal-use override, when set.
    #[serde(default)]
    pub minimal_use: Option<bool>,
}

/// Dynamic inventory, equipment and barter state stored in a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveInventoryState {
    /// Runtime inventories keyed by holder form.
    #[serde(default)]
    pub inventories: Vec<SavedInventory>,

    /// Item base value overrides.
    #[serde(default)]
    pub item_values: Vec<SavedItemValue>,

    /// Inventory-specific reference overrides.
    #[serde(default)]
    pub references: Vec<SavedReferenceInventory>,

    /// Cumulative value of stolen goods sold by the player.
    #[serde(default)]
    pub amount_sold_stolen: i32,

    /// Whether the player can use power armor.
    #[serde(default)]
    pub pc_can_use_power_armor: bool,
}

impl SaveInventoryState {
    /// Returns whether every inventory field is at its default value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inventories.is_empty()
            && self.item_values.is_empty()
            && self.references.is_empty()
            && self.amount_sold_stolen == 0
            && !self.pc_can_use_power_armor
    }
}

/// Reference-space state restored from a save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveState {
    /// Cell or exterior grid containing the player.
    pub place: Place,

    /// Player feet position and reference rotation.
    #[serde(with = "crate::serde_fields::transform")]
    pub transform: Transform,

    /// Changed global values referenced by FormID.
    pub globals: Vec<ChangedGlobal>,

    /// Dynamic inventory, equipment and barter state.
    #[serde(default, skip_serializing_if = "SaveInventoryState::is_empty")]
    pub inventory: SaveInventoryState,

    /// Player identity, character creation and progression state.
    #[serde(default, skip_serializing_if = "SaveCharacterState::is_empty")]
    pub character: SaveCharacterState,

    /// Script runtime, quest, reference and furniture state.
    #[serde(default, skip_serializing_if = "SaveScriptState::is_empty")]
    pub script: SaveScriptState,

    /// Opening dialogue and trigger state.
    #[serde(default, skip_serializing_if = "SaveOpeningState::is_empty")]
    pub opening: SaveOpeningState,
}

/// Legacy name kept for callers that describe the restored state.
pub type State = SaveState;

/// Inputs for writing one OpenFNV save file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveDocument {
    /// Header shown in the save list and written to the file.
    pub header: Header,

    /// Plugin load order recorded in the save.
    pub plugins: Vec<String>,

    /// Place and player pose.
    pub state: SaveState,
}

impl SaveDocument {
    /// Returns the current OpenFNV save wire version.
    #[must_use]
    pub const fn format_version() -> u32 {
        crate::codec::VERSION
    }

    /// Returns the OpenFNV save filename extension.
    #[must_use]
    pub const fn file_extension() -> &'static str {
        crate::naming::EXTENSION
    }

    /// Serializes the document to the OpenFNV MessagePack format.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        self.encode()
    }

    /// Parses a complete OpenFNV save document.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
}

/// One complete save parsed back into domain state.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSave {
    /// Save header metadata.
    pub header: Header,

    /// Restored state.
    pub state: SaveState,

    /// Plugin names recorded by the save.
    pub plugins: Vec<String>,
}
