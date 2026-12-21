//! Equipment, armor value and item-value commands.

use crate::vm::command::arguments::*;
use openfnv_core::FormId;

use super::super::flag;
use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Equips an item on the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0ee,
    name = "EquipItem",
    owner,
    alias = "EquipObject",
    description = "Equips an item on a reference.",
    docs = "https://geckwiki.com/index.php/EquipItem",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct EquipItem {
    /// Item base form to equip.
    #[arg(reference)]
    item_form: FormId,

    /// Optional non-zero equip flag.
    #[arg(integer, optional, default = 0)]
    equipped_flag: EquippedFlagArg,

    /// Optional non-zero message flag.
    #[arg(integer, optional, default = 0)]
    message_flag: MessageFlagArg,
}

impl ExecuteCommand for EquipItem {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.equipped_flag.value(), self.message_flag.value());
        context
            .host
            .equip_item(context.owner()?, self.item_form, true)?;

        Ok(0.0)
    }
}

/// Unequips an item on the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0ef,
    name = "UnequipItem",
    owner,
    alias = "UnEquipObject",
    description = "Unequips an item on a reference.",
    docs = "https://geckwiki.com/index.php/UnequipItem",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct UnequipItem {
    /// Item base form to unequip.
    #[arg(reference)]
    base_item: FormId,

    /// Optional non-zero unequip flag.
    #[arg(integer, optional, default = 0)]
    unequip_flag: UnequipFlagArg,

    /// Optional non-zero message flag.
    #[arg(integer, optional, default = 0)]
    message_flag: MessageFlagArg,
}

impl ExecuteCommand for UnequipItem {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.unequip_flag.value(), self.message_flag.value());
        context
            .host
            .equip_item(context.owner()?, self.base_item, false)?;

        Ok(0.0)
    }
}

/// Returns whether an item is equipped on the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0b6,
    name = "GetEquipped",
    owner,
    description = "Returns whether an item is equipped.",
    docs = "https://geckwiki.com/index.php/GetEquipped",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetEquipped {
    /// Item base form to check.
    #[arg(reference)]
    item: FormId,
}

impl ExecuteCommand for GetEquipped {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let equipped = context.host.is_equipped(context.owner()?, self.item)?;

        Ok(flag(equipped))
    }
}

/// Returns the total equipped armor rating for the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x051,
    name = "GetArmorRating",
    owner,
    description = "Returns equipped armor rating.",
    docs = "https://geckwiki.com/index.php/GetArmorRating",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetArmorRating {}

impl ExecuteCommand for GetArmorRating {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.armor_rating(context.owner()?)
    }
}

/// Returns the upper-body armor class for the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x112,
    name = "GetArmorRatingUpperBody",
    owner,
    description = "Returns worn upper-body armor class.",
    docs = "https://geckwiki.com/index.php/GetArmorRatingUpperBody",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetArmorRatingUpperBody {}

impl ExecuteCommand for GetArmorRatingUpperBody {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.armor_rating_upper_body(context.owner()?)
    }
}

/// Returns the owning item reference's base item value after script overrides.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x155,
    name = "SetItemValue",
    owner,
    description = "Sets an item form base value.",
    docs = "https://geckwiki.com/index.php/SetItemValue",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct SetItemValue {
    /// New base item value.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetItemValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_item_value(context.owner()?, self.value)?;

        Ok(0.0)
    }
}

/// Returns the owning actor's equipped armor clothing value.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x029,
    name = "GetClothingValue",
    owner,
    description = "Returns worn armor clothing value.",
    docs = "https://geckwiki.com/index.php/GetClothingValue",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetClothingValue {}

impl ExecuteCommand for GetClothingValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.clothing_value(context.owner()?)
    }
}

/// Returns whether the owning reference is a stolen horse, always false in FNV.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x11a,
    name = "IsHorseStolen",
    owner,
    description = "Returns whether a horse is stolen; always false.",
    docs = "https://geckwiki.com/index.php/IsHorseStolen",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct IsHorseStolen {}

impl ExecuteCommand for IsHorseStolen {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(0.0)
    }
}
