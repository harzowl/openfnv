//! Inventory, equipment and container commands.

use crate::vm::command::arguments::*;
use openfnv_core::FormId;

use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Form ID of the caps item returned by `GetGold`.
const GOLD_ITEM: FormId = FormId::from_raw(0x0000_000f);

/// Optional referenced-object argument defaulting to no form.
const NO_FORM: FormId = FormId::from_raw(0);

mod equipment;
mod state;

/// Adds one or more items to the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x002,
    name = "AddItem",
    owner,
    description = "Adds an item to a reference inventory.",
    docs = "https://geckwiki.com/index.php/AddItem",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct AddItem {
    /// Item base form to add.
    #[arg(reference)]
    item: FormId,

    /// Positive stack count added in one transaction.
    #[arg(integer)]
    count: CountArg,

    /// Optional non-zero silent flag.
    #[arg(integer, optional, default = 0)]
    silent: SilentArg,
}

impl ExecuteCommand for AddItem {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let _ = self.silent.value();
        context
            .host
            .add_item(owner, self.item, self.count.value(), None)?;

        Ok(0.0)
    }
}

/// Adds one or more items at a condition percentage.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1bc,
    name = "AddItemHealthPercent",
    owner,
    description = "Adds items with a condition percentage.",
    docs = "https://geckwiki.com/index.php/AddItemHealthPercent",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct AddItemHealthPercent {
    /// Item form added with the requested condition.
    #[arg(reference)]
    item_base: FormId,

    /// Positive stack count receiving the supplied condition.
    #[arg(integer)]
    quantity: QuantityArg,

    /// Condition fraction, where one is full health.
    #[arg(number)]
    condition: ConditionArg,

    /// Optional non-zero silent flag.
    #[arg(integer, optional, default = 0)]
    silent_flag: SilentFlagArg,
}

impl ExecuteCommand for AddItemHealthPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let health = Some(self.condition.value() as f32);
        let _ = self.silent_flag.value();
        context
            .host
            .add_item(owner, self.item_base, self.quantity.value(), health)?;

        Ok(0.0)
    }
}

/// Returns the total count of one item held by the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x02f,
    name = "GetItemCount",
    owner,
    description = "Returns the count of an item in a reference inventory.",
    docs = "https://geckwiki.com/index.php/GetItemCount",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetItemCount {
    /// Item base form to count.
    #[arg(reference)]
    item: FormId,
}

impl ExecuteCommand for GetItemCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        Ok(f64::from(context.host.item_count(owner, self.item)?))
    }
}

/// Returns the owning reference's caps count.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x030,
    name = "GetGold",
    owner,
    description = "Returns caps held by a reference.",
    docs = "https://geckwiki.com/index.php/GetGold",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetGold {}

impl ExecuteCommand for GetGold {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let count = context.host.item_count(context.owner()?, GOLD_ITEM)?;

        Ok(f64::from(count))
    }
}

/// Removes items from the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x052,
    name = "RemoveItem",
    owner,
    description = "Removes an item from a reference inventory.",
    docs = "https://geckwiki.com/index.php/RemoveItem",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct RemoveItem {
    /// Item base form to remove.
    #[arg(reference)]
    removed_item: FormId,

    /// Maximum stack count removed from available items.
    #[arg(integer)]
    amount: AmountArg,

    /// Optional non-zero silent flag.
    #[arg(integer, optional, default = 0)]
    quiet_flag: QuietFlagArg,
}

impl ExecuteCommand for RemoveItem {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.quiet_flag.value();
        let removed =
            context
                .host
                .remove_item(context.owner()?, self.removed_item, self.amount.value())?;
        let _ = removed;

        Ok(0.0)
    }
}

/// Moves or clears all items in the owning reference inventory.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0ad,
    name = "RemoveAllItems",
    owner,
    description = "Removes or transfers all inventory items.",
    docs = "https://geckwiki.com/index.php/RemoveAllItems",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct RemoveAllItems {
    /// Optional destination container reference.
    #[arg(reference, optional, default = NO_FORM)]
    target: FormId,

    /// Optional non-zero flag retaining item ownership.
    #[arg(integer, optional, default = 0)]
    retain_ownership: RetainOwnershipArg,

    /// Optional non-zero flag suppressing messages.
    #[arg(integer, optional, default = 0)]
    no_message: NoMessageArg,
}

impl ExecuteCommand for RemoveAllItems {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let target = (self.target != NO_FORM).then_some(self.target);
        let _ = self.no_message.value();
        context
            .host
            .remove_all_items(owner, target, self.retain_ownership.value() != 0)?;

        Ok(0.0)
    }
}

/// Copies every item in the owning inventory to another container.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x14b,
    name = "DuplicateAllItems",
    owner,
    description = "Copies all inventory items to a container.",
    docs = "https://geckwiki.com/index.php/DuplicateAllItems",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct DuplicateAllItems {
    /// Optional destination container reference.
    #[arg(reference, optional, default = NO_FORM)]
    destination: FormId,

    /// Optional non-zero flag retaining item ownership.
    #[arg(integer, optional, default = 0)]
    keep_ownership: KeepOwnershipArg,
}

impl ExecuteCommand for DuplicateAllItems {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        if self.destination == NO_FORM {
            return Ok(0.0);
        }

        let owner = context.owner()?;
        context.host.duplicate_all_items(
            owner,
            self.destination,
            self.keep_ownership.value() != 0,
        )?;

        Ok(0.0)
    }
}

/// Moves or clears items matching one form type, or all types.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x249,
    name = "RemoveAllTypedItems",
    owner,
    description = "Removes or transfers items of one form type.",
    docs = "https://geckwiki.com/index.php/RemoveAllTypedItems",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct RemoveAllTypedItems {
    /// Optional destination container reference.
    #[arg(reference, optional, default = NO_FORM)]
    transfer_to: FormId,

    /// Optional non-zero flag retaining item ownership.
    #[arg(integer, optional, default = 0)]
    keep_owner: KeepOwnerArg,

    /// Optional non-zero flag suppressing messages.
    #[arg(integer, optional, default = 0)]
    quiet: QuietArg,

    /// Optional engine form type, minus one for all types.
    #[arg(integer, optional, default = -1)]
    form_type: FormTypeArg,

    /// Optional holdout form list whose items stay in place.
    #[arg(reference, optional, default = NO_FORM)]
    holdout: FormId,
}

impl ExecuteCommand for RemoveAllTypedItems {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let filter = crate::host::TypedItemFilter {
            owner: context.owner()?,
            target: (self.transfer_to != NO_FORM).then_some(self.transfer_to),
            options: crate::host::TypedItemOptions {
                retain_ownership: self.keep_owner.value() != 0,
                item_type: self.form_type.value(),
            },
            exception: (self.holdout != NO_FORM).then_some(self.holdout),
        };
        let _ = self.quiet.value();
        context.host.remove_all_typed_items(filter)?;

        Ok(0.0)
    }
}

/// Restores the owning reference inventory to its base container state.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1ed,
    name = "ResetInventory",
    owner,
    description = "Resets a container to its base inventory.",
    docs = "https://geckwiki.com/index.php/ResetInventory",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct ResetInventory {}

impl ExecuteCommand for ResetInventory {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.reset_inventory(context.owner()?)?;

        Ok(0.0)
    }
}

/// Returns the number of distinct item stacks in the owning container.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x27a,
    name = "GetContainerInventoryCount",
    description = "Get number of items in a container",
    docs = "https://geckwiki.com/index.php/GetContainerInventoryCount",
    audit = "openfnv-obscript/src/vm/command/commands/inventory.rs;openfnv-obscript/src/tests/inventory.rs"
)]
struct GetContainerInventoryCount {}

impl ExecuteCommand for GetContainerInventoryCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let Some(owner) = context.owner else {
            return Ok(0.0);
        };

        Ok(f64::from(context.host.inventory_count(owner).unwrap_or(0)))
    }
}
