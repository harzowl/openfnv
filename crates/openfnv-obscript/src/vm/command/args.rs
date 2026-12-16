//! Argument decoding for the implemented ObScript command subset.

use openfnv_core::{FormId, Offset};
use openfnv_data::Script;

use super::super::bytecode::Cursor;
use super::super::double_to_int;
use super::super::locals::Locals;
use super::super::reference;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Decoded `MoveTo` arguments.
pub(super) struct MoveArgs {
    /// Reference to move.
    pub(super) target: FormId,

    /// X, Y and Z offsets from the destination origin.
    pub(super) offset: Offset,
}

/// Reference transform field written by `SetPos` or `SetAngle`.
#[derive(Clone, Copy)]
pub(super) enum AxisTarget {
    /// World position component.
    Position,

    /// Rotation angle in degrees.
    Angle,
}

/// Starts a cursor whose leading argument count must equal `expected`.
pub(super) fn counted(params: &[u8], expected: u16) -> Result<Cursor<'_>, ScriptError> {
    let mut cursor = Cursor::new(params);

    if cursor.u16()? != expected {
        return Err(ScriptError::BadArguments);
    }

    Ok(cursor)
}

/// Reports malformed arguments when bytes remain unread.
pub(super) fn ensure_empty(cursor: &Cursor<'_>) -> Result<(), ScriptError> {
    if cursor.is_empty() {
        Ok(())
    } else {
        Err(ScriptError::BadArguments)
    }
}

/// Reads one referenced-object operand.
pub(super) fn parse_reference_operand(
    cursor: &mut Cursor<'_>,
    script: &Script,
    locals: &Locals,
) -> Result<FormId, ScriptError> {
    if cursor.u8()? != b'r' {
        return Err(ScriptError::BadArguments);
    }

    let index = cursor.u16()?;

    reference::resolve(script, locals, index)
}

/// Parses a required single axis byte argument.
pub(super) fn parse_axis(params: &[u8]) -> Result<u8, ScriptError> {
    let mut cursor = counted(params, 1)?;
    let value = cursor.u8()?;

    ensure_empty(&cursor)?;

    Ok(value)
}

/// Parses one reference argument.
pub(super) fn parse_reference_arg(
    params: &[u8],
    script: &Script,
    locals: &Locals,
) -> Result<FormId, ScriptError> {
    let mut cursor = counted(params, 1)?;
    let form = parse_reference_operand(&mut cursor, script, locals)?;

    ensure_empty(&cursor)?;

    Ok(form)
}

/// Parses one required numeric command argument.
pub(super) fn parse_number_arg(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let mut cursor = counted(params, 1)?;
    let value = parse_number_operand(&mut cursor, script, locals, host)?;

    ensure_empty(&cursor)?;

    Ok(value)
}

/// Parses an optional single integer argument.
pub(super) fn parse_optional_int(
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

    ensure_empty(&cursor)?;

    Ok(double_to_int(value))
}

/// Parses `MoveTo` parameters.
pub(super) fn parse_move_args(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<MoveArgs, ScriptError> {
    let mut cursor = Cursor::new(params);
    let count = cursor.u16()?;

    if !(1..=4).contains(&count) {
        return Err(ScriptError::BadArguments);
    }

    let target = parse_reference_operand(&mut cursor, script, locals)?;
    let mut values = [0.0f32; 3];

    for slot in values.iter_mut().take(usize::from(count).saturating_sub(1)) {
        *slot = parse_number_operand(&mut cursor, script, locals, host)? as f32;
    }

    ensure_empty(&cursor)?;

    Ok(MoveArgs {
        target,
        offset: Offset::new(values[0], values[1], values[2]),
    })
}

/// Parses one numeric operand accepted by a command parameter.
pub(super) fn parse_number_operand(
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
