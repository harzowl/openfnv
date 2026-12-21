//! Compiled line execution, branch state and local variable writes.

pub(crate) mod bytecode;
pub(crate) mod command;
pub(crate) mod expression;
pub(crate) mod locals;
pub(crate) mod reference;

use openfnv_data::Script;

use self::bytecode::{Cursor, FIRST_FUNCTION, FlowOpcode, Line};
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
struct RunnerState {
    /// Lines still skipped by the active branch.
    skip_lines: i32,

    /// Per-level conditional active and passed flags in `IF_STACK_DEPTH` slots.
    if_flags: Vec<u8>,

    /// Current conditional nesting level.
    if_nested: usize,
}

impl Default for RunnerState {
    fn default() -> Self {
        Self {
            skip_lines: 0,
            if_flags: vec![0; IF_STACK_DEPTH],
            if_nested: 0,
        }
    }
}

/// Fetches the next bytecode line while advancing skip state.
fn next_line<'a>(
    script: &'a Script,
    state: &mut RunnerState,
    offset: &mut usize,
    end: usize,
) -> Result<Option<Line<'a>>, ScriptError> {
    while *offset < end && *offset < script.bytecode.len() {
        let line = Line::at(&script.bytecode, *offset)?;
        *offset = line.next;

        if state.skip_lines > 0 {
            state.skip_lines -= 1;
            continue;
        }

        return Ok(Some(line));
    }

    Ok(None)
}

/// Runs one compiled script body from the first bytecode line.
pub(crate) fn run_script(
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
) -> Result<(), ScriptError> {
    let mut state = RunnerState::default();
    let mut offset = 0usize;
    let end = script.bytecode.len();

    while let Some(line) = next_line(script, &mut state, &mut offset, end)? {
        if line.code == FlowOpcode::Return.index() {
            break;
        }

        if line.code == FlowOpcode::Begin.index() {
            offset = begin_offset(line, offset, end)?;
            continue;
        }

        execute_line(line, script, locals, host, &mut state, None)?;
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
    default_owner: Option<openfnv_core::FormId>,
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
        _ if line.code >= FIRST_FUNCTION => execute_call(line, script, locals, host, default_owner),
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
        let value = read_operand(&mut cursor, script, locals, host)?;

        host.set_global(form, value.to_f64() as f32)
    } else if kind == b'r' {
        let index = cursor.u16()?;
        let form = reference::resolve(script, locals, index)?;
        let target_kind = cursor.u8()?;
        let id = cursor.u16()?;
        let value = read_operand(&mut cursor, script, locals, host)?;
        let stored = stored_value(target_kind, value);

        host.set_remote_variable(form, target_kind, id, stored)
    } else if matches!(kind, b'f' | b'l' | b's') {
        let id = cursor.u16()?;
        let value = read_operand(&mut cursor, script, locals, host)?;

        locals.set(u32::from(id), stored_value(kind, value));

        Ok(())
    } else {
        Err(ScriptError::UnsupportedOperand)
    }
}

/// Reads and evaluates one postfix expression from the line cursor.
fn read_operand(
    cursor: &mut Cursor<'_>,
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
) -> Result<expression::Value, ScriptError> {
    let expression = expression_bytes(cursor)?;

    expression::Value::evaluate(script, locals, host, expression)
}

/// Converts an evaluated operand into the stored float or integer representation.
fn stored_value(kind: u8, value: expression::Value) -> f64 {
    if kind == b'f' {
        value.to_f64()
    } else {
        f64::from(double_to_int(value.to_f64()))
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
    let parts = condition_parts(data)?;

    if opens_nesting && state.if_flags[state.if_nested] != 0 {
        state.if_nested += 1;

        if state.if_nested >= IF_STACK_DEPTH {
            return Err(ScriptError::StackOverflow);
        }
    }

    if opens_nesting {
        state.if_flags[state.if_nested] = IF_ACTIVE;
    } else if state.if_flags[state.if_nested] & IF_PASSED != 0 {
        state.skip_lines += i32::from(parts.skip);

        return Ok(());
    }

    let passed = expression::Value::evaluate(script, locals, host, parts.expression)?.truthy();
    update_branch(state, passed, parts.skip);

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

/// Skip count and postfix expression bytes read from an `If` or `ElseIf` line.
struct ConditionParts<'a> {
    /// Relative line skip count applied when the branch is not taken.
    skip: i16,

    /// Compiled postfix expression bytes deciding the branch result.
    expression: &'a [u8],
}

/// Reads an `If` or `ElseIf` skip count and condition expression.
fn condition_parts(data: &[u8]) -> Result<ConditionParts<'_>, ScriptError> {
    let mut cursor = Cursor::new(data);
    let skip = cursor.i16()?;
    let length = usize::from(cursor.u16()?);
    let expression = cursor.bytes(length)?;

    Ok(ConditionParts { skip, expression })
}

/// Executes a function call line, resolving its optional reference owner.
fn execute_call(
    line: Line<'_>,
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    default_owner: Option<openfnv_core::FormId>,
) -> Result<(), ScriptError> {
    let owner = match line.owner {
        Some(index) => Some(reference::resolve(script, locals, index)?),
        None => default_owner,
    };

    command::call_function(line.code, owner, line.data, script, locals, host)?;

    Ok(())
}

/// Runs one event block selected by block id, returning whether a block existed.
///
/// Event blocks keep a filter argument list after the skip size. Integer
/// filters (MenuMode) are compared with `int_filter` when supplied; reference
/// filters are accepted by the caller's event dispatch.
pub(crate) fn run_event_block(
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
    block_id: i16,
    int_filter: Option<i32>,
) -> Result<bool, ScriptError> {
    run_event_block_owned(script, locals, host, block_id, int_filter, None)
}

/// Runs one event block with an implicit default owner for unprefixed commands.
pub(crate) fn run_event_block_owned(
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
    block_id: i16,
    int_filter: Option<i32>,
    default_owner: Option<openfnv_core::FormId>,
) -> Result<bool, ScriptError> {
    let mut offset = 0usize;
    let mut found = false;

    while offset < script.bytecode.len() {
        let line = Line::at(&script.bytecode, offset)?;
        offset = line.next;

        if line.code != FlowOpcode::Begin.index() {
            continue;
        }

        let block = begin_block(line.data)?;

        if block.block_id != block_id
            || (block_id == 1 && int_filter.is_some() && block.filter != int_filter)
        {
            offset = offset
                .checked_add(block.skip as usize)
                .ok_or(ScriptError::BadBytecode)?;
            continue;
        }

        found = true;

        let end = offset
            .checked_add(block.skip as usize)
            .ok_or(ScriptError::BadBytecode)?;

        if end > script.bytecode.len() {
            return Err(ScriptError::BadBytecode);
        }

        run_lines_with_owner(script, locals, host, offset, end, default_owner)?;
        offset = end;
    }

    Ok(found)
}

/// Decoded `Begin` block header and its optional integer filter argument.
struct BeginBlock {
    /// Event block identifier compared against the requested block id.
    block_id: i16,

    /// Body byte length skipped for non-matching blocks or after execution.
    skip: u32,

    /// Integer event filter from the argument list, when one is present.
    filter: Option<i32>,
}

/// Decodes a `Begin` block header and its optional integer filter argument.
fn begin_block(data: &[u8]) -> Result<BeginBlock, ScriptError> {
    let mut cursor = Cursor::new(data);
    let block_id = cursor.i16()?;
    let skip = cursor.u32()?;
    let filter = if cursor.is_empty() {
        None
    } else {
        let count = cursor.u16()?;

        if count == 0 {
            None
        } else {
            let kind = cursor.u8()?;

            if kind == b'n' {
                Some(cursor.i32()?)
            } else {
                None
            }
        }
    };

    Ok(BeginBlock {
        block_id,
        skip,
        filter,
    })
}

/// Executes compiled lines with an implicit owner for unprefixed command calls.
fn run_lines_with_owner(
    script: &Script,
    locals: &mut Locals,
    host: &mut dyn ScriptHost,
    mut offset: usize,
    end: usize,
    default_owner: Option<openfnv_core::FormId>,
) -> Result<(), ScriptError> {
    let mut state = RunnerState::default();

    while let Some(line) = next_line(script, &mut state, &mut offset, end)? {
        if matches!(
            FlowOpcode::from_index(line.code),
            Some(FlowOpcode::End | FlowOpcode::Return)
        ) {
            break;
        }

        execute_line(line, script, locals, host, &mut state, default_owner)?;
    }

    Ok(())
}
