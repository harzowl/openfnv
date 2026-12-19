//! Reference and cell ownership commands.

use crate::host::actor_support::PLAYER_BASE;

use super::super::prelude::*;

/// Optional owner argument omitted from the command line.
const NO_FORM: FormId = FormId::from_raw(0);

/// Resolves an omitted or zero owner to the player base form.
fn owner_or_player(owner: FormId) -> FormId {
    if owner.raw() == 0 { PLAYER_BASE } else { owner }
}

/// Returns whether the calling reference is owned by an actor or faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x116, name = "IsOwner", owner, console_result = flag)]
struct IsOwner {
    /// Optional owner base form; omitted defaults to the player base.
    #[arg(reference, optional, default = NO_FORM)]
    owner: FormId,
}

impl ExecuteCommand for IsOwner {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let target = context.owner()?;
        let owner = owner_or_player(self.owner);
        let current = context.host.reference_owner(target)?;

        Ok(super::super::flag(current == Some(owner)))
    }
}

/// Sets the calling reference's runtime owner override.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x117, name = "SetOwnership", owner, console_result = silent)]
struct SetOwnership {
    /// Owner base form; omitted defaults to the player base.
    #[arg(reference, optional, default = NO_FORM)]
    owner: FormId,
}

impl ExecuteCommand for SetOwnership {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let target = context.owner()?;
        context
            .host
            .set_reference_owner(target, owner_or_player(self.owner))?;

        Ok(0.0)
    }
}

/// Clears the calling reference's ownership.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18c, name = "ClearOwnership", owner, console_result = silent)]
struct ClearOwnership {}

impl ExecuteCommand for ClearOwnership {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.clear_reference_owner(context.owner()?)?;

        Ok(0.0)
    }
}

/// Returns whether a cell is owned by an actor or faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x118, name = "IsCellOwner", owner, console_result = flag)]
struct IsCellOwner {
    /// Cell whose owner is queried.
    #[arg(reference)]
    cell: FormId,

    /// Optional owner base form; omitted defaults to the player base.
    #[arg(reference, optional, default = NO_FORM)]
    owner: FormId,
}

impl ExecuteCommand for IsCellOwner {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = owner_or_player(self.owner);
        let current = context.host.cell_owner(self.cell)?;

        Ok(super::super::flag(current == Some(owner)))
    }
}

/// Sets a cell's runtime owner override.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x119, name = "SetCellOwnership", console_result = silent)]
struct SetCellOwnership {
    /// Cell receiving the owner.
    #[arg(reference)]
    cell: FormId,

    /// Owner base form; omitted defaults to the player base.
    #[arg(reference, optional, default = NO_FORM)]
    owner: FormId,
}

impl ExecuteCommand for SetCellOwnership {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_cell_owner(self.cell, owner_or_player(self.owner))?;

        Ok(0.0)
    }
}

/// Returns whether the calling actor is in a cell that it owns.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x092, name = "IsInMyOwnedCell", owner, console_result = flag)]
struct IsInMyOwnedCell {}

impl ExecuteCommand for IsInMyOwnedCell {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.is_in_my_owned_cell(context.owner()?)?;

        Ok(super::super::flag(value))
    }
}
