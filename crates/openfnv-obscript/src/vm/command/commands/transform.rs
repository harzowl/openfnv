//! Reference transform and movement commands.

use crate::vm::command::arguments::*;
use openfnv_core::{Degrees, FormId, GameUnits, Offset};

use super::axis_value;
use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Sets one position axis of the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x007,
    name = "SetPos",
    owner,
    description = "Set a reference's position on an axis.",
    docs = "https://geckwiki.com/index.php/SetPos",
    audit = "openfnv-obscript/src/vm/command/commands/transform.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct SetPos {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,

    /// New coordinate in game units.
    #[arg(number)]
    value: f64,
}

impl ExecuteCommand for SetPos {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_reference_position(
            context.owner()?,
            self.axis,
            GameUnits::new(self.value as f32),
        )?;

        Ok(0.0)
    }
}

/// Returns one rotation angle axis of the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x008, name = "GetAngle", owner, console_result = axis, description = "Get a reference's angle on an axis.", docs = "https://geckwiki.com/index.php/GetAngle", audit = "openfnv-obscript/src/vm/command/commands/transform.rs;openfnv-obscript/src/tests/mod.rs")]
struct GetAngle {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,
}

impl ExecuteCommand for GetAngle {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let angles = context.host.reference_angles(context.owner()?)?;

        Ok(axis_value(self.axis, angles))
    }
}

/// Sets one rotation angle axis of the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x009,
    name = "SetAngle",
    owner,
    description = "Set a reference's angle on an axis.",
    docs = "https://geckwiki.com/index.php/SetAngle",
    audit = "openfnv-obscript/src/vm/command/commands/transform.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct SetAngle {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,

    /// New angle in degrees.
    #[arg(number)]
    value: f64,
}

impl ExecuteCommand for SetAngle {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_reference_angle(
            context.owner()?,
            self.axis,
            Degrees::new(self.value as f32),
        )?;

        Ok(0.0)
    }
}

/// Sets the owner scale.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x13c,
    name = "SetScale",
    owner,
    description = "Set the scale of an object",
    docs = "https://geckwiki.com/index.php/SetScale",
    audit = "openfnv-obscript/src/vm/command/commands/transform.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct SetScale {
    /// New uniform scale value.
    #[arg(number)]
    value: f64,
}

impl ExecuteCommand for SetScale {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_reference_scale(context.owner()?, self.value as f32)?;

        Ok(0.0)
    }
}

/// Moves the owning reference to another reference plus offsets.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x09e,
    name = "MoveToMarker",
    owner,
    alias = "MoveTo",
    description = "Move the reference to a marker.",
    docs = "https://geckwiki.com/index.php/MoveToMarker",
    audit = "openfnv-obscript/src/vm/command/commands/transform.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct MoveTo {
    /// Target reference whose origin anchors the move.
    #[arg(reference)]
    target: FormId,

    /// Optional X offset from the target origin.
    #[arg(number, optional, default = 0.0)]
    offset_x: ShiftXArg,

    /// Optional Y offset from the target origin.
    #[arg(number, optional, default = 0.0)]
    offset_y: ShiftYArg,

    /// Optional Z offset from the target origin.
    #[arg(number, optional, default = 0.0)]
    offset_z: ShiftZArg,
}

impl ExecuteCommand for MoveTo {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.move_reference(
            context.owner()?,
            self.target,
            Offset::new(
                self.offset_x.value() as f32,
                self.offset_y.value() as f32,
                self.offset_z.value() as f32,
            ),
        )?;

        Ok(0.0)
    }
}
