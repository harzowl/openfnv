//! Barter, stolen-total, container and reference-state commands.

use openfnv_core::FormId;

use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};
use crate::vm::reference::encode_form;

/// Returns the owning reference's barter gold.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x108,
    name = "GetBarterGold",
    owner,
    description = "Returns a reference barter gold.",
    docs = "https://geckwiki.com/index.php/GetBarterGold",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetBarterGold {}

impl ExecuteCommand for GetBarterGold {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.barter_gold(context.owner()?)?))
    }
}

/// Sets the owning reference's barter gold.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x107,
    name = "SetBarterGold",
    owner,
    description = "Sets a reference barter gold.",
    docs = "https://geckwiki.com/index.php/SetBarterGold",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct SetBarterGold {
    /// New barter gold amount.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetBarterGold {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_barter_gold(context.owner()?, self.value)?;

        Ok(0.0)
    }
}

/// Adds a delta to the owning reference's barter gold.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x106,
    name = "ModBarterGold",
    owner,
    description = "Adjusts a reference barter gold.",
    docs = "https://geckwiki.com/index.php/ModBarterGold",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct ModBarterGold {
    /// Delta applied to barter gold.
    #[arg(integer)]
    delta: i32,
}

impl ExecuteCommand for ModBarterGold {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.mod_barter_gold(context.owner()?, self.delta)?;

        Ok(0.0)
    }
}

/// Returns the player's cumulative amount sold stolen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0be,
    name = "GetAmountSoldStolen",
    description = "Returns total value sold as stolen.",
    docs = "https://geckwiki.com/index.php/GetAmountSoldStolen",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetAmountSoldStolen {}

impl ExecuteCommand for GetAmountSoldStolen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.amount_sold_stolen()))
    }
}

/// Adds a delta to the player's cumulative amount sold stolen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0bf,
    name = "ModAmountSoldStolen",
    description = "Adjusts total value sold as stolen.",
    docs = "https://geckwiki.com/index.php/ModAmountSoldStolen",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct ModAmountSoldStolen {
    /// Delta applied to the sold-stolen total.
    #[arg(integer)]
    delta: i32,
}

impl ExecuteCommand for ModAmountSoldStolen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.mod_amount_sold_stolen(self.delta);

        Ok(0.0)
    }
}

/// Returns the owning item reference's container, or zero when not contained.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0cf,
    name = "GetContainer",
    owner,
    description = "Returns the script container reference.",
    docs = "https://geckwiki.com/index.php/GetContainer",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetContainer {}

impl ExecuteCommand for GetContainer {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = context.owner()?;

        Ok(context.host.script_container().map_or(0.0, encode_form))
    }
}

/// Assigns a merchant container to the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1b7,
    name = "SetMerchantContainer",
    owner,
    description = "Sets a reference merchant container.",
    docs = "https://geckwiki.com/index.php/SetMerchantContainer",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct SetMerchantContainer {
    /// Merchant container reference to assign.
    #[arg(reference)]
    container: FormId,
}

impl ExecuteCommand for SetMerchantContainer {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_merchant_container(context.owner()?, Some(self.container))?;

        Ok(0.0)
    }
}

/// Clears the owning reference's merchant container.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1b8,
    name = "RemoveMerchantContainer",
    owner,
    description = "Clears a reference merchant container.",
    docs = "https://geckwiki.com/index.php/RemoveMerchantContainer",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct RemoveMerchantContainer {}

impl ExecuteCommand for RemoveMerchantContainer {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_merchant_container(context.owner()?, None)?;

        Ok(0.0)
    }
}

/// Sets a door reference's minimal-use flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x228,
    name = "SetMinimalUse",
    owner,
    description = "Sets a door minimal-use flag.",
    docs = "https://geckwiki.com/index.php/SetMinimalUse",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct SetMinimalUse {
    /// Non-zero enables minimal use.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for SetMinimalUse {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_minimal_use(context.owner()?, self.flag != 0)?;

        Ok(0.0)
    }
}

/// Sets whether the player can use power armor.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x229,
    name = "SetPCCanUsePowerArmor",
    description = "Sets whether the player can use power armor.",
    docs = "https://geckwiki.com/index.php/SetPCCanUsePowerArmor",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct SetPCCanUsePowerArmor {
    /// Non-zero allows power armor use.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for SetPCCanUsePowerArmor {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_pc_can_use_power_armor(self.flag != 0);

        Ok(0.0)
    }
}
