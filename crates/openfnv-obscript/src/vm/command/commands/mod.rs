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
    pub(super) use crate::host::PLAYER_REFERENCE;
    pub(super) use crate::state::ScriptAction;
    pub(super) use crate::vm::command::arguments::*;
    pub(super) use crate::vm::command::{CommandContext, ExecuteCommand};

    pub(super) use super::flag;
}

/// Implements composite command argument metadata and decoding for one record.
macro_rules! composite_args {
    (
        $record:ty,
        $required:expr,
        $total:expr,
        [$($argument:expr),* $(,)?],
        |$args:ident, $script:ident, $locals:ident, $host:ident| $decode:block,
        |$console_args:ident| $console_decode:block
    ) => {
        impl crate::vm::command::CompositeCommandArgs for $record {
            const REQUIRED: u16 = $required;
            const TOTAL: u16 = $total;
            const ARGS: &'static [crate::command::parameter::CommandArgument] = &[$($argument),*];

            fn decode_fields(
                $args: &mut crate::vm::command::args::ArgumentReader<'_>,
                $script: &openfnv_data::Script,
                $locals: &crate::vm::locals::Locals,
                $host: &mut dyn crate::ScriptHost,
            ) -> Result<Self, crate::error::ScriptError> $decode

            fn decode_console_fields(
                $console_args: &[crate::command::console::ConsoleArgument],
            ) -> Result<Self, crate::error::ScriptError> $console_decode
        }
    };
}

pub(super) use composite_args;
