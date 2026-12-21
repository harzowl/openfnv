//! Reference state and form-list editing commands.

use super::super::prelude::*;
use crate::vm::command::arguments::*;

/// Sets or clears the calling reference's destroyed state.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0cc,
    name = "SetDestroyed",
    owner,
    description = "Sets whether the reference is destroyed.",
    docs = "https://geckwiki.com/index.php/SetDestroyed",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetDestroyed {
    /// Non-zero marks the reference destroyed.
    #[arg(integer)]
    destroyed: i32,
}

impl ExecuteCommand for SetDestroyed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_destroyed(context.owner()?, self.destroyed != 0)?;

        Ok(0.0)
    }
}

/// Clears the calling reference's destruction state.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1d8,
    name = "ClearDestruction",
    owner,
    description = "Clears the reference's destruction state.",
    docs = "https://geckwiki.com/index.php/ClearDestruction",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct ClearDestruction {}

impl ExecuteCommand for ClearDestruction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.clear_destruction(context.owner()?)?;

        Ok(0.0)
    }
}

/// Sets whether the calling reference is open by default.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0d8,
    name = "SetDefaultOpen",
    owner,
    description = "A value of 1 will make the object open by default.",
    docs = "https://geckwiki.com/index.php/SetDefaultOpen",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetDefaultOpen {
    /// Non-zero marks the reference open by default.
    #[arg(integer)]
    open: i32,
}

impl ExecuteCommand for SetDefaultOpen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_default_open(context.owner()?, self.open != 0)?;

        Ok(0.0)
    }
}

/// Sets the calling reference open or closed.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0dd,
    name = "SetOpenState",
    owner,
    description = "A value of 1 will make the object open.",
    docs = "https://geckwiki.com/index.php/SetOpenState",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetOpenState {
    /// Non-zero opens the reference.
    #[arg(integer)]
    open: i32,
}

impl ExecuteCommand for SetOpenState {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_open_state(context.owner()?, self.open != 0)?;

        Ok(0.0)
    }
}

/// Locks the calling reference at an optional level.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x072, name = "Lock", owner, console_result = silent, description = "Locks the reference at an optional lock level.", docs = "https://geckwiki.com/index.php/Lock", audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs")]
struct Lock {
    /// Byte from `XLOC`; nonzero values replace the existing lockpick difficulty.
    #[arg(integer, optional, default = 0)]
    level: i32,

    /// Optional positive as-owner flag.
    #[arg(integer, optional, default = 0)]
    as_owner: i32,
}

impl ExecuteCommand for Lock {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .lock_reference(context.owner()?, self.level, self.as_owner > 0)?;

        Ok(0.0)
    }
}

/// Unlocks the calling reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x073, name = "UnLock", owner, console_result = silent, description = "Unlocks the reference.", docs = "https://geckwiki.com/index.php/UnLock", audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs")]
struct UnLock {
    /// Optional positive as-owner flag.
    #[arg(integer, optional, default = 0)]
    as_owner: i32,
}

impl ExecuteCommand for UnLock {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .unlock_reference(context.owner()?, self.as_owner > 0)?;

        Ok(0.0)
    }
}

/// Changes a cell's public-place flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0bb,
    name = "SetCellPublicFlag",
    alias = "setpublic",
    description = "Set public flag on cell. [setpublic MyCell 1]",
    docs = "https://geckwiki.com/index.php/SetCellPublicFlag",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetCellPublicFlag {
    /// Cell form whose public flag changes.
    #[arg(reference)]
    cell: FormId,

    /// Non-zero marks the cell public.
    #[arg(integer)]
    flag: FlagArg,
}

impl ExecuteCommand for SetCellPublicFlag {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_cell_public(self.cell, self.flag.value() > 0)?;

        Ok(0.0)
    }
}

/// Appends one form to a form list.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x233,
    name = "AddFormToFormList",
    description = "Adds a form to a form list.",
    docs = "https://geckwiki.com/index.php/AddFormToFormList",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct AddFormToFormList {
    /// Form list receiving the form.
    #[arg(reference)]
    list: FormId,

    /// Form appended to the list.
    #[arg(reference)]
    form: FormId,
}

impl ExecuteCommand for AddFormToFormList {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.add_form_to_form_list(self.list, self.form)?;

        Ok(0.0)
    }
}

/// Appends one entry to a leveled item list.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x236,
    name = "AddItemToLeveledList",
    description = "Adds an item entry to a leveled item list.",
    docs = "https://geckwiki.com/index.php/AddItemToLeveledList",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct AddItemToLeveledList {
    /// Leveled item list receiving the entry.
    #[arg(reference)]
    list: FormId,

    /// Item form added to the list.
    #[arg(reference)]
    item: FormId,

    /// Lowest selection level eligible for this entry.
    #[arg(integer)]
    level: LevelArg,

    /// Entry stack count.
    #[arg(integer)]
    count: CountArg,

    /// Entry health percentage.
    #[arg(number)]
    health_percent: HealthPercentArg,
}

impl ExecuteCommand for AddItemToLeveledList {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.add_item_to_leveled_list(
            self.list,
            self.item,
            self.level.value(),
            self.count.value(),
            self.health_percent.value() as f32,
        )?;

        Ok(0.0)
    }
}

/// Remaps one water type form to another.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x237,
    name = "RemapWaterType",
    description = "Remaps one water type to another.",
    docs = "https://geckwiki.com/index.php/RemapWaterType",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct RemapWaterType {
    /// Original water type form.
    #[arg(reference)]
    source: FormId,

    /// Replacement water type form.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for RemapWaterType {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.remap_water_type(self.source, self.target)?;

        Ok(0.0)
    }
}

/// Records the last exterior door activated by the player.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x230,
    name = "SetLastExtDoorActivated",
    description = "Records the last exterior door activated by the player.",
    docs = "https://geckwiki.com/index.php/SetLastExtDoorActivated",
    audit = "openfnv-obscript/src/vm/command/commands/world/state.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetLastExtDoorActivated {
    /// Door reference recorded as the last exterior door.
    #[arg(reference)]
    door: FormId,
}

impl ExecuteCommand for SetLastExtDoorActivated {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_last_exterior_door(self.door)?;

        Ok(0.0)
    }
}
