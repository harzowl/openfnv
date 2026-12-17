//! Compiled line execution, branch state and local variable writes.

pub(crate) mod bytecode;
pub(crate) mod command;
pub(crate) mod expression;
pub(crate) mod functions;
pub(crate) mod locals;
pub(crate) mod reference;

use openfnv_data::Script;

use self::bytecode::{Cursor, FIRST_FUNCTION, FlowOpcode, Line, line_at};
use self::locals::Locals;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Number of nested conditional levels the interpreter supports.
const IF_STACK_DEPTH: usize = 10;

/// Flag bit marking a conditional level active.
const IF_ACTIVE: u8 = 1;

/// Flag bit marking a conditional branch already taken.
const IF_PASSED: u8 = 2;

/// Runner state carried while one script body executes.
#[derive(Default)]
struct RunnerState {
    /// Lines still skipped by the active branch.
    skip_lines: i32,

    /// Per-level conditional active and passed flags.
    if_flags: [u8; IF_STACK_DEPTH],

    /// Current conditional nesting level.
    if_nested: usize,
}

/// Runs one compiled script body from the first bytecode line.
pub(crate) fn run_script(
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
) -> Result<(), ScriptError> {
    let mut state = RunnerState::default();
    let mut offset = 0usize;

    while offset < script.bytecode.len() {
        let line = line_at(&script.bytecode, offset)?;
        offset = line.next;

        if state.skip_lines > 0 {
            state.skip_lines -= 1;
            continue;
        }

        if line.code == FlowOpcode::Return.index() {
            break;
        }

        if line.code == FlowOpcode::Begin.index() {
            offset = begin_offset(line, offset, script.bytecode.len())?;
            continue;
        }

        execute_line(line, script, locals, host, &mut state)?;
    }

    Ok(())
}

/// Returns the body offset after a `Begin` line, skipping non-GameMode blocks.
fn begin_offset(
    line: Line<'_>,
    after_line: usize,
    bytecode_len: usize,
) -> Result<usize, ScriptError> {
    let mut cursor = Cursor::new(line.data);
    let block_id = cursor.i16()?;
    let skip_size = usize::try_from(cursor.u32()?).map_err(|_| ScriptError::BadBytecode)?;

    if block_id == 0 {
        return Ok(after_line);
    }

    after_line
        .checked_add(skip_size)
        .filter(|end| *end <= bytecode_len)
        .ok_or(ScriptError::BadBytecode)
}

/// Executes one line that is not `Begin`, `End` or `Return`.
fn execute_line(
    line: Line<'_>,
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
    state: &mut RunnerState,
) -> Result<(), ScriptError> {
    match FlowOpcode::from_index(line.code) {
        Some(FlowOpcode::End | FlowOpcode::ScriptName) => Ok(()),
        Some(FlowOpcode::Set) => execute_set(line.data, script, locals, host),
        Some(FlowOpcode::If) => execute_conditional(true, line.data, script, locals, host, state),
        Some(FlowOpcode::ElseIf) => {
            execute_conditional(false, line.data, script, locals, host, state)
        }
        Some(FlowOpcode::Else) => execute_else(line.data, state),
        Some(FlowOpcode::EndIf) => execute_end_if(state),
        _ if line.code >= FIRST_FUNCTION => execute_call(line, script, locals, host),
        _ => Err(ScriptError::UnsupportedCommand { code: line.code }),
    }
}

/// Executes a `Set` line into a local or global variable.
fn execute_set(
    data: &[u8],
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
) -> Result<(), ScriptError> {
    let mut cursor = Cursor::new(data);
    let kind = cursor.u8()?;

    if kind == b'G' {
        let index = cursor.u16()?;
        let form = reference::resolve(script, locals, index)?;
        let expression = expression_bytes(&mut cursor)?;
        let value = expression::evaluate(script, locals, host, expression)?;

        host.set_global(form, value.to_f64() as f32)
    } else if matches!(kind, b'f' | b'l' | b's') {
        let id = cursor.u16()?;
        let expression = expression_bytes(&mut cursor)?;
        let value = expression::evaluate(script, locals, host, expression)?;

        let stored = if kind == b'f' {
            value.to_f64()
        } else {
            f64::from(double_to_int(value.to_f64()))
        };
        locals.set(u32::from(id), stored);

        Ok(())
    } else {
        Err(ScriptError::UnsupportedOperand)
    }
}

/// Truncates a double to a 32-bit integer like the original x86 cast.
///
/// NaN and values whose truncation lies outside the signed 32-bit range yield
/// the x86 indefinite integer value.
pub(crate) fn double_to_int(value: f64) -> i32 {
    const MIN_VALID_EXCLUSIVE: f64 = -2_147_483_649.0;
    const MAX_VALID_EXCLUSIVE: f64 = 2_147_483_648.0;

    if !value.is_finite() || value <= MIN_VALID_EXCLUSIVE || value >= MAX_VALID_EXCLUSIVE {
        i32::MIN
    } else {
        value as i32
    }
}

/// Reads the expression-size word followed by its bytes.
fn expression_bytes<'a>(cursor: &mut Cursor<'a>) -> Result<&'a [u8], ScriptError> {
    let length = usize::from(cursor.u16()?);

    cursor.bytes(length)
}

/// Executes an `If` or `ElseIf` line inside the conditional stack.
fn execute_conditional(
    opens_nesting: bool,
    data: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    state: &mut RunnerState,
) -> Result<(), ScriptError> {
    let (skip, expression) = condition_parts(data)?;

    if opens_nesting && state.if_flags[state.if_nested] != 0 {
        state.if_nested += 1;

        if state.if_nested >= IF_STACK_DEPTH {
            return Err(ScriptError::StackOverflow);
        }
    }

    if opens_nesting {
        state.if_flags[state.if_nested] = IF_ACTIVE;
    } else if state.if_flags[state.if_nested] & IF_PASSED != 0 {
        state.skip_lines += i32::from(skip);

        return Ok(());
    }

    let passed = expression::evaluate(script, locals, host, expression)?.truthy();
    update_branch(state, passed, skip);

    Ok(())
}

/// Executes an `Else` line and flips the active branch state.
fn execute_else(data: &[u8], state: &mut RunnerState) -> Result<(), ScriptError> {
    let mut cursor = Cursor::new(data);
    let skip = cursor.i16()?;
    let nested = state.if_nested;

    if state.if_flags[nested] & IF_PASSED == 0 {
        state.if_flags[nested] |= IF_PASSED;
    } else {
        state.skip_lines += i32::from(skip);
    }

    Ok(())
}

/// Executes an `EndIf` line and pops one conditional level.
fn execute_end_if(state: &mut RunnerState) -> Result<(), ScriptError> {
    state.if_flags[state.if_nested] = 0;

    if state.if_nested > 0 {
        state.if_nested -= 1;
    }

    Ok(())
}

/// Updates the current conditional level from a branch result.
fn update_branch(state: &mut RunnerState, passed: bool, skip: i16) {
    let nested = state.if_nested;

    if passed {
        state.if_flags[nested] |= IF_PASSED;
    } else {
        state.skip_lines += i32::from(skip);
    }
}

/// Reads an `If` or `ElseIf` skip count and condition expression.
fn condition_parts(data: &[u8]) -> Result<(i16, &[u8]), ScriptError> {
    let mut cursor = Cursor::new(data);
    let skip = cursor.i16()?;
    let length = usize::from(cursor.u16()?);
    let expression = cursor.bytes(length)?;

    Ok((skip, expression))
}

/// Executes a function call line, resolving its optional reference owner.
fn execute_call(
    line: Line<'_>,
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<(), ScriptError> {
    let owner = line
        .owner
        .map(|index| reference::resolve(script, locals, index))
        .transpose()?;

    command::call_function(line.code, owner, line.data, script, locals, host)?;

    Ok(())
}
