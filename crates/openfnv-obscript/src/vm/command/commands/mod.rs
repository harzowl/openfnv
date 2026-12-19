//! Typed ObScript command definitions grouped by behavior.

mod action;
mod actor;
mod console;
mod inventory;
mod math;
mod opening;
mod query;
mod transform;
mod world;

use crate::ScriptAngles;

/// Converts a condition boolean into a script result double.
pub(super) fn flag(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

/// Picks one axis component, leaving unknown axes at zero.
pub(super) fn axis_value(axis: u8, values: ScriptAngles) -> f64 {
    match axis {
        b'X' => values.x,
        b'Y' => values.y,
        b'Z' => values.z,
        _ => 0.0,
    }
}

/// Shared imports for command definition modules.
pub(super) mod prelude {
    pub(super) use openfnv_core::FormId;
    pub(super) use openfnv_data::ActorValue;

    pub(super) use crate::ObscriptCommand;
    pub(super) use crate::error::ScriptError;
    pub(super) use crate::vm::command::{CommandContext, ExecuteCommand};
}
