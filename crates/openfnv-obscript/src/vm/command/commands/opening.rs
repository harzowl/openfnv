//! Opening-scene quest, UI, dialogue, progression and set-dressing commands.

mod actor;
mod misc;
mod objectives;
mod quest;
mod ui;

/// Seven non-zero control arguments decoded from a player-control command.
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
