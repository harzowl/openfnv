//! Reference, cell, form-type and state query commands.

use super::super::prelude::*;
use super::super::{axis_value, flag};
use crate::vm::reference::encode_form;

/// Converts an optional form ID to a script result.
fn optional_form(form: Option<FormId>) -> f64 {
    form.map_or(0.0, encode_form)
}

/// Reports whether the calling reference and another reference share a cell.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x020, name = "GetInSameCell", owner)]
struct GetInSameCell {
    /// Reference compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetInSameCell {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_cell(context.owner()?, self.target)
            .map(flag)
    }
}

/// Reports whether the calling reference's base form is the given form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x048, name = "GetIsID", owner)]
struct GetIsId {
    /// Base form compared with the caller's base form.
    #[arg(reference)]
    base: FormId,
}

impl ExecuteCommand for GetIsId {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .reference_base_is(context.owner()?, self.base)
            .map(flag)
    }
}

/// Reports whether the calling reference is the supplied reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x088, name = "GetIsReference", owner)]
struct GetIsReference {
    /// Reference compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetIsReference {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.owner()? == self.target))
    }
}

/// Returns the heading angle from the caller to a target in degrees.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x063, name = "GetHeadingAngle", owner)]
struct GetHeadingAngle {
    /// Target reference whose direction is measured.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetHeadingAngle {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.heading_angle(context.owner()?, self.target)
    }
}

/// Returns one axis of the reference's original position.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x00a, name = "GetStartingPos", owner)]
struct GetStartingPos {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,
}

impl ExecuteCommand for GetStartingPos {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let position = context.host.starting_position(context.owner()?)?;

        Ok(match self.axis {
            b'X' => f64::from(position.x),
            b'Y' => f64::from(position.y),
            b'Z' => f64::from(position.z),
            _ => 0.0,
        })
    }
}

/// Returns one axis of the reference's original rotation in degrees.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x00b, name = "GetStartingAngle", owner)]
struct GetStartingAngle {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,
}

impl ExecuteCommand for GetStartingAngle {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let angles = context.host.starting_angles(context.owner()?)?;

        Ok(axis_value(self.axis, angles))
    }
}

/// Reports whether the caller's base form has the given record signature.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1aa, name = "GetIsFormType", owner)]
struct GetIsFormType {
    /// Four-character record signature.
    #[arg(string)]
    form_type: String,
}

impl ExecuteCommand for GetIsFormType {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let signature = context
            .host
            .reference_form_type_signature(context.owner()?)?;

        Ok(flag(signature.eq_ignore_ascii_case(&self.form_type)))
    }
}

/// Reports whether the caller's base form has the given numeric form type.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b1, name = "GetIsObjectType", owner)]
struct GetIsObjectType {
    /// Engine form-type code.
    #[arg(integer)]
    form_type: i32,
}

impl ExecuteCommand for GetIsObjectType {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let form_type = context.host.reference_form_type_id(context.owner()?)?;

        Ok(flag(form_type == self.form_type as u32))
    }
}

/// Reports whether the caller's cell has the same name as a cell form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x043, name = "GetInCell", owner)]
struct GetInCell {
    /// Cell form compared by name.
    #[arg(reference)]
    cell: FormId,
}

impl ExecuteCommand for GetInCell {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .in_cell_named(Some(context.owner()?), self.cell)
            .map(flag)
    }
}

/// Reports whether a reference or caller is in a named cell.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e6, name = "GetInCellParam")]
struct GetInCellParam {
    /// Cell form compared by name.
    #[arg(reference)]
    cell: FormId,

    /// Reference whose cell is checked, or zero for the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetInCellParam {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let target = if self.target.raw() != 0 {
            Some(self.target)
        } else {
            context.owner
        };

        context.host.in_cell_named(target, self.cell).map(flag)
    }
}

/// Reports whether the calling reference is in a worldspace.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x136, name = "GetInWorldspace", owner)]
struct GetInWorldspace {
    /// Worldspace form compared with the caller's cell worldspace.
    #[arg(reference)]
    worldspace: FormId,
}

impl ExecuteCommand for GetInWorldspace {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .in_worldspace(context.owner()?, self.worldspace)
            .map(flag)
    }
}

/// Returns the caller's linked reference form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x16b, name = "GetLinkedRef", owner)]
struct GetLinkedRef {}

impl ExecuteCommand for GetLinkedRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let form = context.host.reference_linked_ref(context.owner()?)?;

        Ok(optional_form(form))
    }
}

/// Returns the caller's enable-state parent reference form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x113, name = "GetParentRef", owner)]
struct GetParentRef {}

impl ExecuteCommand for GetParentRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let form = context.host.reference_parent_ref(context.owner()?)?;

        Ok(optional_form(form))
    }
}

/// Reports whether the caller's base form is in a form list.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x174, name = "IsInList", owner)]
struct IsInList {
    /// Form list checked for the caller's base form.
    #[arg(reference)]
    list: FormId,
}

impl ExecuteCommand for IsInList {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .in_form_list(context.owner()?, self.list)
            .map(flag)
    }
}

/// Reports whether the caller exists and differs from the target reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19f, name = "Exists", owner)]
struct Exists {
    /// Target reference compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for Exists {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let distinct = context.owner().is_ok_and(|owner| owner != self.target);

        Ok(flag(distinct))
    }
}

/// Reports whether the calling reference is marked destroyed.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0cb, name = "GetDestroyed", owner)]
struct GetDestroyed {}

impl ExecuteCommand for GetDestroyed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.destroyed(context.owner()?).map(flag)
    }
}

/// Returns the caller's open-close state code.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09d, name = "GetOpenState", owner)]
struct GetOpenState {}

impl ExecuteCommand for GetOpenState {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.open_state(context.owner()?).map(f64::from)
    }
}

/// Reports whether the caller is open by default.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d7, name = "GetDefaultOpen", owner)]
struct GetDefaultOpen {}

impl ExecuteCommand for GetDefaultOpen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.default_open(context.owner()?).map(flag)
    }
}

/// Returns the caller's lock access state.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x005, name = "GetLocked", owner)]
struct GetLocked {}

impl ExecuteCommand for GetLocked {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.locked(context.owner()?).map(f64::from)
    }
}

/// Returns the caller's raw lock level.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x041, name = "GetLockLevel", owner)]
struct GetLockLevel {}

impl ExecuteCommand for GetLockLevel {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.lock_level(context.owner()?).map(f64::from)
    }
}

/// Reports whether the caller's lock is broken.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x20a, name = "GetIsLockBroken", owner)]
struct GetIsLockBroken {}

impl ExecuteCommand for GetIsLockBroken {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.lock_broken(context.owner()?).map(flag)
    }
}

/// Returns whether the current runtime is an Xbox build.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x135, name = "IsXBox")]
struct IsXBox {}

impl ExecuteCommand for IsXBox {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(0.0)
    }
}

/// Counts persistent references in the loaded world.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x276, name = "PersistentRefCount")]
struct PersistentRefCount {}

impl ExecuteCommand for PersistentRefCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let count = context.host.persistent_ref_count()?;

        Ok(count as f64)
    }
}

/// Reports whether the player occupies a region.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x260, name = "IsPlayerInRegion")]
struct IsPlayerInRegion {
    /// Region form tested against the player position.
    #[arg(reference)]
    region: FormId,
}

impl ExecuteCommand for IsPlayerInRegion {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        region_result(context, self.region)
    }
}

/// Reports whether the player occupies a region.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x264, name = "PlayerInRegion")]
struct PlayerInRegion {
    /// Region form tested against the player position.
    #[arg(reference)]
    region: FormId,
}

impl ExecuteCommand for PlayerInRegion {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        region_result(context, self.region)
    }
}

/// Evaluates the shared player-region predicate.
fn region_result(context: &mut CommandContext<'_>, region: FormId) -> Result<f64, ScriptError> {
    context.host.player_in_region(region).map(flag)
}
