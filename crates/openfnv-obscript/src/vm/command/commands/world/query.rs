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
#[command(
    index = 0x020,
    name = "GetInSameCell",
    owner,
    description = "Returns whether two references share a cell.",
    docs = "https://geckwiki.com/index.php/GetInSameCell",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x048,
    name = "GetIsID",
    owner,
    description = "Returns whether the reference's base form matches a form.",
    docs = "https://geckwiki.com/index.php/GetIsID",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x088,
    name = "GetIsReference",
    owner,
    description = "Returns whether the calling reference is the given reference.",
    docs = "https://geckwiki.com/index.php/GetIsReference",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x063,
    name = "GetHeadingAngle",
    owner,
    description = "Returns the angle to a target reference in degrees.",
    docs = "https://geckwiki.com/index.php/GetHeadingAngle",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x00a,
    name = "GetStartingPos",
    owner,
    description = "Returns one original position axis of the reference.",
    docs = "https://geckwiki.com/index.php/GetStartingPos",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x00b,
    name = "GetStartingAngle",
    owner,
    description = "Returns one original rotation axis of the reference in degrees.",
    docs = "https://geckwiki.com/index.php/GetStartingAngle",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x1aa,
    name = "GetIsFormType",
    owner,
    description = "Returns whether the reference's base form has a record signature.",
    docs = "https://geckwiki.com/index.php/GetIsFormType",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x1b1,
    name = "GetIsObjectType",
    owner,
    description = "Returns whether the reference's base form has an object type code.",
    docs = "https://geckwiki.com/index.php/GetIsObjectType",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x043,
    name = "GetInCell",
    owner,
    description = "Returns whether the reference is in a named cell.",
    docs = "https://geckwiki.com/index.php/GetInCell",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x0e6,
    name = "GetInCellParam",
    description = "Returns whether a reference is in a named cell.",
    docs = "https://geckwiki.com/index.php/GetInCellParam",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x136,
    name = "GetInWorldspace",
    owner,
    description = "Returns whether the reference is in a worldspace.",
    docs = "https://geckwiki.com/index.php/GetInWorldspace",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x16b,
    name = "GetLinkedRef",
    owner,
    description = "Returns the reference's linked reference form.",
    docs = "https://geckwiki.com/index.php/GetLinkedRef",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetLinkedRef {}

impl ExecuteCommand for GetLinkedRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let form = context.host.reference_linked_ref(context.owner()?)?;

        Ok(optional_form(form))
    }
}

/// Returns the caller's enable-state parent reference form.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x113,
    name = "GetParentRef",
    owner,
    description = "Returns the reference's enable-state parent reference.",
    docs = "https://geckwiki.com/index.php/GetParentRef",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetParentRef {}

impl ExecuteCommand for GetParentRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let form = context.host.reference_parent_ref(context.owner()?)?;

        Ok(optional_form(form))
    }
}

/// Reports whether the caller's base form is in a form list.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x174,
    name = "IsInList",
    owner,
    description = "Returns whether the reference's base form is in a form list.",
    docs = "https://geckwiki.com/index.php/IsInList",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x19f,
    name = "Exists",
    owner,
    description = "Returns whether the calling reference exists and differs from the target.",
    docs = "https://geckwiki.com/index.php/Exists",
    audit = "openfnv-obscript/src/vm/command/commands/world/query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
