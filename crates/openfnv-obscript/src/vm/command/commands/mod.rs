//! Typed ObScript command definitions grouped by behavior.

mod action;
mod inventory;
mod math;
mod query;
mod transform;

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
