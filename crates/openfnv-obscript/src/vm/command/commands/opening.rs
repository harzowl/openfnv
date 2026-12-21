//! Opening-scene quest, UI, dialogue, progression and set-dressing commands.

use super::composite_args;

mod actor;
mod misc;
mod objectives;
mod quest;
mod ui;

/// Seven non-zero control arguments decoded from a player-control command.
#[derive(Debug)]
struct PlayerControlBits {
    /// Non-zero requests toggling forward and strafing input state.
    movement: i32,

    /// Non-zero requests toggling Pip-Boy interface access.
    pipboy: i32,

    /// Non-zero requests toggling combat input handling.
    fighting: i32,

    /// Non-zero requests toggling first-person view switching.
    pov: i32,

    /// Non-zero requests toggling mouse look control.
    looking: i32,

    /// Non-zero requests toggling item and actor rollover labels.
    rollover: i32,

    /// Non-zero requests toggling crouch and sneak input.
    sneaking: i32,
}

composite_args!(
    PlayerControlBits,
    0,
    7,
    [
        crate::command::parameter::CommandArgument::integer("Movement", true),
        crate::command::parameter::CommandArgument::integer("Pipboy", true),
        crate::command::parameter::CommandArgument::integer("Fighting", true),
        crate::command::parameter::CommandArgument::integer("Pov", true),
        crate::command::parameter::CommandArgument::integer("Looking", true),
        crate::command::parameter::CommandArgument::integer("Rollover", true),
        crate::command::parameter::CommandArgument::integer("Sneaking", true),
    ],
    |args, script, locals, host| {
        Ok(Self {
            movement: args.next_optional_integer(script, locals, host, 0)?,
            pipboy: args.next_optional_integer(script, locals, host, 0)?,
            fighting: args.next_optional_integer(script, locals, host, 0)?,
            pov: args.next_optional_integer(script, locals, host, 0)?,
            looking: args.next_optional_integer(script, locals, host, 0)?,
            rollover: args.next_optional_integer(script, locals, host, 0)?,
            sneaking: args.next_optional_integer(script, locals, host, 0)?,
        })
    },
    |args| {
        if args.len() > 7 {
            return Err(crate::error::ScriptError::BadArguments);
        }

        Ok(Self {
            movement: crate::command::console::optional_integer_argument(args, 0, 0)?,
            pipboy: crate::command::console::optional_integer_argument(args, 1, 0)?,
            fighting: crate::command::console::optional_integer_argument(args, 2, 0)?,
            pov: crate::command::console::optional_integer_argument(args, 3, 0)?,
            looking: crate::command::console::optional_integer_argument(args, 4, 0)?,
            rollover: crate::command::console::optional_integer_argument(args, 5, 0)?,
            sneaking: crate::command::console::optional_integer_argument(args, 6, 0)?,
        })
    }
);
