//! Console-side execution of canonical script command definitions.

use openfnv_core::FormId;
use openfnv_world::World;

use super::ScriptRuntime;
use crate::command::console::{ConsoleArgument, ConsoleCommandOutput};
use crate::host::ScriptView;

impl ScriptRuntime {
    /// Executes one canonical script command from console arguments.
    ///
    /// Returns `None` when no canonical script definition exists for the name.
    pub fn execute_console_command(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        name: &str,
        args: &[ConsoleArgument],
        owner: Option<FormId>,
    ) -> Option<Result<ConsoleCommandOutput, crate::error::ScriptError>> {
        let mut host = self.host_adapter(world, view);

        ConsoleCommandOutput::execute_console_command(name, args, owner, &mut host)
    }
}
