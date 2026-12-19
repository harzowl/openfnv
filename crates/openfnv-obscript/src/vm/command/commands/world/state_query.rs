//! Reference destruction, lock, open-state and region queries.

use super::super::flag;
use super::super::prelude::*;

/// Reports whether the calling reference is marked destroyed.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0cb,
    name = "GetDestroyed",
    owner,
    description = "Returns whether the reference is destroyed.",
    docs = "https://geckwiki.com/index.php/GetDestroyed",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetDestroyed {}

impl ExecuteCommand for GetDestroyed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.destroyed(context.owner()?).map(flag)
    }
}

/// Returns the caller's open-close state code.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x09d,
    name = "GetOpenState",
    owner,
    description = "Returns the reference's open or closed state.",
    docs = "https://geckwiki.com/index.php/GetOpenState",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetOpenState {}

impl ExecuteCommand for GetOpenState {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.open_state(context.owner()?).map(f64::from)
    }
}

/// Reports whether the caller is open by default.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0d7,
    name = "GetDefaultOpen",
    owner,
    description = "Returns 1 if this object is open by default.",
    docs = "https://geckwiki.com/index.php/GetDefaultOpen",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetDefaultOpen {}

impl ExecuteCommand for GetDefaultOpen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.default_open(context.owner()?).map(flag)
    }
}

/// Returns the caller's lock access state.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x005,
    name = "GetLocked",
    owner,
    description = "Returns the reference's lock access state.",
    docs = "https://geckwiki.com/index.php/GetLocked",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetLocked {}

impl ExecuteCommand for GetLocked {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.locked(context.owner()?).map(f64::from)
    }
}

/// Returns the caller's raw lock level.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x041,
    name = "GetLockLevel",
    owner,
    description = "Returns the reference's lock level.",
    docs = "https://geckwiki.com/index.php/GetLockLevel",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetLockLevel {}

impl ExecuteCommand for GetLockLevel {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.lock_level(context.owner()?).map(f64::from)
    }
}

/// Reports whether the caller's lock is broken.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x20a,
    name = "GetIsLockBroken",
    owner,
    description = "Returns whether the reference's lock is broken.",
    docs = "https://geckwiki.com/index.php/GetIsLockBroken",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct GetIsLockBroken {}

impl ExecuteCommand for GetIsLockBroken {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.lock_broken(context.owner()?).map(flag)
    }
}

/// Returns whether the current runtime is an Xbox build.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x135,
    name = "IsXBox",
    description = "Returns whether the game is running on Xbox.",
    docs = "https://geckwiki.com/index.php/IsXBox",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct IsXBox {}

impl ExecuteCommand for IsXBox {
    fn execute(self, _context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(0.0)
    }
}

/// Counts persistent references in the loaded world.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x276,
    name = "PersistentRefCount",
    alias = "prc",
    description = "Count Persistent References",
    docs = "https://geckwiki.com/index.php/PersistentRefCount",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
struct PersistentRefCount {}

impl ExecuteCommand for PersistentRefCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let count = context.host.persistent_ref_count()?;

        Ok(count as f64)
    }
}

/// Reports whether the player occupies a region.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x260,
    name = "IsPlayerInRegion",
    description = "Returns whether the player is in a region.",
    docs = "https://geckwiki.com/index.php/IsPlayerInRegion",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
#[command(
    index = 0x264,
    name = "PlayerInRegion",
    description = "Returns whether the player is in a region.",
    docs = "https://geckwiki.com/index.php/PlayerInRegion",
    audit = "openfnv-obscript/src/vm/command/commands/world/state_query.rs;openfnv-obscript/src/tests/world_commands.rs"
)]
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
