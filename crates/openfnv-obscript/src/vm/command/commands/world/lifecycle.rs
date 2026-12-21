//! Reference spawning, dropping and deletion commands.

use super::super::prelude::*;
use crate::vm::command::arguments::*;
use crate::vm::reference::encode_form;

/// Spawns one or more references at the calling reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x025, name = "PlaceAtMe", owner, console_result = reference, description = "Spawns references of a base form at the calling reference.", docs = "https://geckwiki.com/index.php/PlaceAtMe", audit = "openfnv-obscript/src/vm/command/commands/world/lifecycle.rs;openfnv-obscript/src/tests/world_commands.rs")]
struct PlaceAtMe {
    /// Base form to instantiate.
    #[arg(reference)]
    base: FormId,

    /// Positive quantity of references instantiated per call.
    #[arg(integer, optional, default = 1)]
    count: CountArg,

    /// Distance offset from the caller.
    #[arg(integer, optional, default = 0)]
    distance: DistanceArg,

    /// Direction mode for the distance offset.
    #[arg(integer, optional, default = 0)]
    direction: HeadingArg,
}

impl ExecuteCommand for PlaceAtMe {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        spawn_result(
            context,
            self.base,
            SpawnOptions {
                count: self.count.value(),
                distance: self.distance.value(),
                direction: self.direction.value(),
                health: None,
            },
        )
    }
}

/// Spawns references at a health percentage.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1bd, name = "PlaceAtMeHealthPercent", owner, console_result = reference, description = "Spawns references at a health percentage.", docs = "https://geckwiki.com/index.php/PlaceAtMeHealthPercent", audit = "openfnv-obscript/src/vm/command/commands/world/lifecycle.rs;openfnv-obscript/src/tests/world_commands.rs")]
struct PlaceAtMeHealthPercent {
    /// Base form to instantiate.
    #[arg(reference)]
    base: FormId,

    /// Health percentage applied to the spawned reference.
    #[arg(number)]
    health_percent: HealthPercentArg,

    /// Positive quantity of references instantiated per call.
    #[arg(integer, optional, default = 1)]
    spawn_count: SpawnCountArg,

    /// Distance offset from the caller.
    #[arg(integer, optional, default = 0)]
    offset: ShiftArg,

    /// Direction mode for the distance offset.
    #[arg(integer, optional, default = 0)]
    orientation: OrientationArg,
}

impl ExecuteCommand for PlaceAtMeHealthPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        spawn_result(
            context,
            self.base,
            SpawnOptions {
                count: self.spawn_count.value(),
                distance: self.offset.value(),
                direction: self.orientation.value(),
                health: Some(self.health_percent.value() as f32),
            },
        )
    }
}

/// Options passed from one spawn command to the shared host call.
struct SpawnOptions {
    /// Positive quantity of references instantiated per call.
    count: i32,

    /// Distance offset from the caller in game units.
    distance: i32,

    /// Direction mode selecting the offset axis and sign.
    direction: i32,

    /// Optional health percentage applied to spawned references.
    health: Option<f32>,
}

/// Runs one spawn command and encodes the returned reference FormID.
fn spawn_result(
    context: &mut CommandContext<'_>,
    base: FormId,
    options: SpawnOptions,
) -> Result<f64, ScriptError> {
    let owner = context.owner()?;
    let form = context.host.spawn_at_me(
        owner,
        base,
        options.count,
        options.distance,
        options.direction,
        options.health,
    )?;

    Ok(encode_form(form))
}

/// Drops items from the calling reference's inventory.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x057,
    name = "Drop",
    owner,
    description = "Drops items from the reference's inventory.",
    docs = "https://geckwiki.com/index.php/Drop",
    audit = "openfnv-obscript/src/vm/command/commands/world/lifecycle.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct Drop {
    /// Item form to drop.
    #[arg(reference)]
    item: FormId,

    /// Stack count to drop.
    #[arg(integer)]
    count: CountArg,
}

impl ExecuteCommand for Drop {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .drop_item(context.owner()?, self.item, self.count.value())?;

        Ok(0.0)
    }
}

/// Marks the calling reference for deletion.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1bb,
    name = "MarkForDelete",
    owner,
    description = "Marks the reference for deletion.",
    docs = "https://geckwiki.com/index.php/MarkForDelete",
    audit = "openfnv-obscript/src/vm/command/commands/world/lifecycle.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct MarkForDelete {}

impl ExecuteCommand for MarkForDelete {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.delete_reference(context.owner()?)?;

        Ok(0.0)
    }
}
