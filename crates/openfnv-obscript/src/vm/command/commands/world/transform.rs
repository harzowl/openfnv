//! Per-frame reference rotation and scale commands.

use super::super::axis_value;
use super::super::prelude::*;

/// Degrees-to-radians factor applied to the per-second rotation speed.
const DEGREES_TO_RADIANS: f32 = std::f32::consts::PI / 180.0;
use openfnv_core::{Degrees, GameUnits};

/// Adds a per-second rotation speed to one axis.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x004,
    name = "Rotate",
    owner,
    description = "Rotates the reference at a speed in degrees per second.",
    docs = "https://geckwiki.com/index.php/Rotate",
    audit = "openfnv-obscript/src/vm/command/commands/world/transform.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct Rotate {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,

    /// Rotation speed in degrees per second.
    #[arg(integer)]
    speed: i32,
}

impl ExecuteCommand for Rotate {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let angles = context.host.reference_angles(owner)?;
        let current = axis_value(self.axis, angles) as f32;
        let radians = current.to_radians()
            + self.speed as f32 * DEGREES_TO_RADIANS * context.host.frame_delta();
        let wrapped = radians.rem_euclid(std::f32::consts::TAU);
        let degrees = Degrees::new(wrapped.to_degrees());
        context
            .host
            .set_reference_angle(owner, self.axis, degrees)?;

        Ok(0.0)
    }
}

/// Adds a delta to the calling reference's scale, clamped to half and double.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x13d,
    name = "ModScale",
    owner,
    description = "Modify the scale of an object",
    docs = "https://geckwiki.com/index.php/ModScale",
    audit = "openfnv-obscript/src/vm/command/commands/world/transform.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct ModScale {
    /// Scale delta added to the current scale.
    #[arg(number)]
    delta: f64,
}

impl ExecuteCommand for ModScale {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let scale = context.host.reference_scale(owner)? + self.delta as f32;
        let clamped = scale.clamp(0.5, 2.0);
        context.host.set_reference_scale(owner, clamped)?;

        Ok(0.0)
    }
}

/// Restores the calling reference to its original position and rotation.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x011,
    name = "SetAtStart",
    owner,
    description = "Restores the reference to its starting position and rotation.",
    docs = "https://geckwiki.com/index.php/SetAtStart",
    audit = "openfnv-obscript/src/vm/command/commands/world/transform.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct SetAtStart {}

impl ExecuteCommand for SetAtStart {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let position = context.host.starting_position(owner)?;
        let angles = context.host.starting_angles(owner)?;

        for (axis, value) in [(b'X', position.x), (b'Y', position.y), (b'Z', position.z)] {
            context
                .host
                .set_reference_position(owner, axis, GameUnits::new(value))?;
        }

        for (axis, value) in [
            (b'X', angles.x as f32),
            (b'Y', angles.y as f32),
            (b'Z', angles.z as f32),
        ] {
            context
                .host
                .set_reference_angle(owner, axis, Degrees::new(value))?;
        }

        Ok(0.0)
    }
}
