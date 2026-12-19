//! Session state stored in an OpenFNV save.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, ByteRgba, CellGrid, Transform};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::header::Header;

mod script;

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

/// One changed global value stored in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChangedGlobal {
    /// Global FormID.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Saved numeric value.
    pub value: f32,
}

/// One saved inventory stack on a holder reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedInventoryStack {
    /// Base item form.
    #[serde(with = "crate::serde_fields::form_id")]
    pub item: FormId,

    /// Stack count.
    pub count: i32,

    /// Condition fraction.
    pub condition: f32,

    /// Whether the stack was equipped.
    pub equipped: bool,

    /// Optional owner form attached to the stack.
    #[serde(with = "crate::serde_fields::option_form_id")]
    pub owner: Option<FormId>,

    /// Optional leveled item list source.
    #[serde(with = "crate::serde_fields::option_form_id")]
    pub leveled_item: Option<FormId>,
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

/// Saved item base value override.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedItemValue {
    /// Item base form.
    #[serde(with = "crate::serde_fields::form_id")]
    pub item: FormId,

    /// Overridden base value.
    pub value: i32,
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

/// Saved weather selection, transition and deterministic roll state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveWeatherState {
    /// Active climate form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub climate: Option<FormId>,

    /// Weighted default weather form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub default_weather: Option<FormId>,

    /// Active weather region form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub region: Option<FormId>,

    /// Forced override weather form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub override_weather: Option<FormId>,

    /// Current weather form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub current: Option<FormId>,

    /// Previous weather form during a transition.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub previous: Option<FormId>,

    /// Game hour when the current weather or refresh started.
    #[serde(default)]
    pub last_update: f32,

    /// Share of the current weather.
    #[serde(default)]
    pub percent: f32,

    /// Accelerated fade share during a script transition.
    #[serde(default)]
    pub sped_up: Option<f32>,

    /// Whether the next update must reroll climate and region weather.
    #[serde(default)]
    pub reroll: bool,

    /// Deterministic roll seed state.
    #[serde(default)]
    pub random: u32,

    /// Lightning flash strength.
    #[serde(default)]
    pub flash: f32,
}

impl SaveWeatherState {
    /// Returns whether the weather state carries no meaningful values.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.current.is_none()
            && self.previous.is_none()
            && self.override_weather.is_none()
            && self.last_update == 0.0
            && self.percent == 0.0
            && self.flash == 0.0
            && self.random == 0
    }
}

/// Saved player sex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SavedSex {
    /// Male player.
    #[default]
    Male,

    /// Female player.
    Female,
}

/// Saved seven SPECIAL attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedSpecial {
    /// Strength SPECIAL score driving melee damage and carry weight.
    #[serde(default)]
    pub strength: u8,

    /// Perception SPECIAL score governing accuracy and exploration skills.
    #[serde(default)]
    pub perception: u8,

    /// Endurance SPECIAL score driving health and survival skills.
    #[serde(default)]
    pub endurance: u8,

    /// Charisma SPECIAL score governing dialogue and barter skills.
    #[serde(default)]
    pub charisma: u8,

    /// Intelligence SPECIAL score governing technical and medical skills.
    #[serde(default)]
    pub intelligence: u8,

    /// Agility SPECIAL score driving action points and ranged skills.
    #[serde(default)]
    pub agility: u8,

    /// Luck SPECIAL score affecting critical chance and all skills.
    #[serde(default)]
    pub luck: u8,
}

/// Saved committed appearance preset selections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedAppearance {
    /// Selected face preset index.
    #[serde(default)]
    pub face_preset: u16,

    /// Selected hair style form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub hair_style: Option<FormId>,

    /// Hair colour as packed red, green, blue and alpha bytes.
    #[serde(default, with = "crate::serde_fields::byte_rgba")]
    pub hair_color: ByteRgba,

    /// Selected eye colour form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub eye_color: Option<FormId>,

    /// Selected skin tone index.
    #[serde(default)]
    pub skin_tone: u8,
}

/// Saved player identity, character creation and progression state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveCharacterState {
    /// Player full name.
    #[serde(default)]
    pub name: String,

    /// Player sex.
    #[serde(default)]
    pub sex: SavedSex,

    /// Player race form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub race: Option<FormId>,

    /// Allocated SPECIAL attributes.
    #[serde(default)]
    pub special: SavedSpecial,

    /// Committed tag skills in selection order.
    #[serde(default, with = "crate::serde_fields::actor_value_list")]
    pub tags: Vec<ActorValue>,

    /// Selected trait perk forms.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub traits: Vec<FormId>,

    /// Whether Hardcore survival mechanics are enabled.
    #[serde(default)]
    pub hardcore: bool,

    /// Character level.
    #[serde(default)]
    pub level: u32,

    /// Current experience points.
    #[serde(default)]
    pub xp: u32,

    /// Committed appearance preset selections.
    #[serde(default)]
    pub appearance: SavedAppearance,
}

impl Default for SaveCharacterState {
    fn default() -> Self {
        Self {
            name: String::new(),
            sex: SavedSex::Male,
            race: None,
            special: SavedSpecial::default(),
            tags: Vec::new(),
            traits: Vec::new(),
            hardcore: false,
            level: 0,
            xp: 0,
            appearance: SavedAppearance::default(),
        }
    }
}

impl SaveCharacterState {
    /// Returns whether every field is at its default empty value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
            && self.sex == SavedSex::Male
            && self.race.is_none()
            && self.special == SavedSpecial::default()
            && self.tags.is_empty()
            && self.traits.is_empty()
            && !self.hardcore
            && self.level == 0
            && self.xp == 0
            && self.appearance == SavedAppearance::default()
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

    /// Weather selection and transition state.
    #[serde(default, skip_serializing_if = "SaveWeatherState::is_empty")]
    pub weather: SaveWeatherState,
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
        crate::codec::encode_document(self)
    }

    /// Parses a complete OpenFNV save document.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        crate::codec::decode_document(bytes)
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
