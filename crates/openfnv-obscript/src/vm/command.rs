//! Command argument decoding and execution for the implemented ObScript subset.

use openfnv_core::FormId;
use openfnv_data::Script;

use super::bytecode::{
    Cursor, FIRST_FUNCTION, FUNCTION_DISABLE, FUNCTION_ENABLE, FUNCTION_GET_ANGLE,
    FUNCTION_GET_DISABLED, FUNCTION_GET_POS, FUNCTION_GET_SECONDS_PASSED, FUNCTION_IS_IN_INTERIOR,
    FUNCTION_IS_RAINING, FUNCTION_MOVE_TO,
};
use super::double_to_int;
use super::locals::Locals;
use super::reference;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Decoded `MoveTo` arguments.
struct MoveArgs {
    /// Reference to move.
    target: FormId,

    /// X, Y and Z offsets from the destination origin.
    offset: [f32; 3],
}

/// Executes one command call and returns its numeric result.
pub(crate) fn call_function(
    code: u16,
    owner: Option<FormId>,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let index = code
        .checked_sub(FIRST_FUNCTION)
        .ok_or(ScriptError::UnsupportedCommand { code })?;

    match index {
        FUNCTION_GET_SECONDS_PASSED => Ok(host.seconds_passed()),
        FUNCTION_IS_RAINING => Ok(flag(host.is_raining())),
        FUNCTION_GET_POS => axis_command(require_owner(owner)?, params, |form| {
            let position = host.reference_position(form)?;

            Ok([
                f64::from(position[0]),
                f64::from(position[1]),
                f64::from(position[2]),
            ])
        }),
        FUNCTION_GET_ANGLE => axis_command(require_owner(owner)?, params, |form| {
            host.reference_angles(form)
        }),
        FUNCTION_ENABLE => set_enabled(owner, true, params, script, locals, host),
        FUNCTION_DISABLE => set_enabled(owner, false, params, script, locals, host),
        FUNCTION_GET_DISABLED => get_disabled(require_owner(owner)?, host),
        FUNCTION_MOVE_TO => move_to(require_owner(owner)?, params, script, locals, host),
        FUNCTION_IS_IN_INTERIOR => {
            let owner = require_owner(owner)?;
            Ok(flag(host.is_in_interior(owner)?))
        }
        _ => Err(ScriptError::UnsupportedCommand { code }),
    }
}

/// Returns the owning reference or reports a missing owner error.
fn require_owner(owner: Option<FormId>) -> Result<FormId, ScriptError> {
    owner.ok_or(ScriptError::MissingOwner)
}

/// Converts a condition boolean into a script double.
fn flag(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

/// Executes one axis-parameter command with a reference reader.
fn axis_command(
    owner: FormId,
    params: &[u8],
    read: impl FnOnce(FormId) -> Result<[f64; 3], ScriptError>,
) -> Result<f64, ScriptError> {
    let axis = parse_axis(params)?;
    let values = read(owner)?;

    Ok(axis_value(axis, values))
}

/// Picks one axis component, leaving unknown axes at zero.
fn axis_value(axis: u8, values: [f64; 3]) -> f64 {
    match axis {
        b'X' => values[0],
        b'Y' => values[1],
        b'Z' => values[2],
        _ => 0.0,
    }
}

/// Executes `Enable` or `Disable` and discards the fade argument.
///
/// The shared enabled override is visible to `GetDisabled` in the same run,
/// matching the pending-state view of the original's post-frame action queue.
/// The fade argument does not delay visibility in this runtime yet.
// TODO(#371): implement faded enable/disable timing once fade nodes exist.
fn set_enabled(
    owner: Option<FormId>,
    enabled: bool,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let owner = require_owner(owner)?;
    let _fade = parse_optional_int(params, script, locals, host)?;
    host.set_reference_enabled(owner, enabled)?;

    Ok(0.0)
}

/// Executes `GetDisabled` for one reference.
fn get_disabled(owner: FormId, host: &mut dyn ScriptHost) -> Result<f64, ScriptError> {
    Ok(flag(host.reference_disabled(owner)?))
}

/// Executes `MoveTo` with an optional X, Y, Z offset.
///
/// The original's debug move setting defaults to one, which takes the
/// immediate move path; only higher settings queue the move through the task
/// queue.
// TODO(#371): queue moves when the debug move setting above one is exposed.
fn move_to(
    owner: FormId,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let args = parse_move_args(params, script, locals, host)?;
    host.move_reference(owner, args.target, args.offset)?;

    Ok(0.0)
}

/// Parses a required single axis byte argument.
fn parse_axis(params: &[u8]) -> Result<u8, ScriptError> {
    let mut cursor = Cursor::new(params);

    if cursor.u16()? != 1 {
        return Err(ScriptError::BadArguments);
    }

    let value = cursor.u8()?;

    if cursor.is_empty() {
        Ok(value)
    } else {
        Err(ScriptError::BadArguments)
    }
}

/// Parses an optional single integer argument.
fn parse_optional_int(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<i32, ScriptError> {
    if params.is_empty() {
        return Ok(0);
    }

    let mut cursor = Cursor::new(params);
    let count = cursor.u16()?;

    if count == 0 {
        return Ok(0);
    }

    if count != 1 {
        return Err(ScriptError::BadArguments);
    }

    let value = parse_number_operand(&mut cursor, script, locals, host)?;

    if cursor.is_empty() {
        Ok(double_to_int(value))
    } else {
        Err(ScriptError::BadArguments)
    }
}

/// Parses `MoveTo` parameters.
fn parse_move_args(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<MoveArgs, ScriptError> {
    let mut cursor = Cursor::new(params);
    let count = cursor.u16()?;

    if !(1..=4).contains(&count) || cursor.u8()? != b'r' {
        return Err(ScriptError::BadArguments);
    }

    let index = cursor.u16()?;
    let target = reference::resolve(script, locals, index)?;
    let mut offset = [0.0f32; 3];

    for slot in offset.iter_mut().take(usize::from(count).saturating_sub(1)) {
        *slot = parse_number_operand(&mut cursor, script, locals, host)? as f32;
    }

    if !cursor.is_empty() {
        return Err(ScriptError::BadArguments);
    }

    Ok(MoveArgs { target, offset })
}

/// Parses one numeric operand accepted by a command parameter.
fn parse_number_operand(
    cursor: &mut Cursor<'_>,
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    match cursor.u8()? {
        b'n' => Ok(f64::from(cursor.i32()?)),
        b'z' => cursor.f64(),
        b'G' => {
            let index = cursor.u16()?;
            let form = reference::resolve(script, locals, index)?;

            host.global_value(form)
        }
        b'f' | b'l' | b's' => {
            let id = cursor.u16()?;

            Ok(locals.get(u32::from(id)))
        }
        _ => Err(ScriptError::BadArguments),
    }
}
