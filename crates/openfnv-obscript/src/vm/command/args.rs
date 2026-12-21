//! Packed argument reader used by derived ObScript commands.

use openfnv_core::FormId;
use openfnv_data::{ActorValue, Script};

use super::super::bytecode::Cursor;
use super::super::double_to_int;
use super::super::locals::Locals;
use super::super::reference;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Declared and consumed argument counts for one packed parameter stream.
#[derive(Debug, Clone, Copy, Default)]
struct ArgumentProgress {
    /// Declared argument count from the parameter prefix.
    count: u16,

    /// Number of arguments consumed so far.
    parsed: u16,
}

/// Reads a counted sequence of typed script arguments.
pub struct ArgumentReader<'a> {
    /// Cursor over the packed parameter bytes after the count.
    cursor: Cursor<'a>,

    /// Declared and consumed argument counts.
    progress: ArgumentProgress,
}

#[bon::bon]
impl<'a> ArgumentReader<'a> {
    /// Starts a reader and checks the count against the field shape.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn for_command(params: &'a [u8], required: u16, total: u16) -> Result<Self, ScriptError> {
        if params.is_empty() {
            if required == 0 {
                return Ok(Self {
                    cursor: Cursor::new(params),
                    progress: ArgumentProgress::default(),
                });
            }

            return Err(ScriptError::BadArguments);
        }

        let mut cursor = Cursor::new(params);
        let count = cursor.u16()?;

        if count < required || count > total {
            return Err(ScriptError::BadArguments);
        }

        Ok(Self {
            cursor,
            progress: ArgumentProgress { count, parsed: 0 },
        })
    }

    /// Returns whether another declared argument remains.
    pub fn has_next(&self) -> bool {
        self.progress.parsed < self.progress.count
    }

    /// Consumes one declared argument slot.
    fn take_next(&mut self) -> Result<(), ScriptError> {
        if !self.has_next() {
            return Err(ScriptError::BadArguments);
        }

        self.progress.parsed += 1;

        Ok(())
    }

    /// Reads one raw axis selector byte.
    pub fn next_axis(&mut self) -> Result<u8, ScriptError> {
        self.take_next()?;

        self.cursor.u8()
    }

    /// Reads one length-prefixed UTF-8 string operand.
    pub fn next_string(&mut self) -> Result<String, ScriptError> {
        self.take_next()?;

        let length = usize::from(self.cursor.u16()?);
        let bytes = self.cursor.bytes(length)?;

        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Reads one referenced-object operand and resolves it through the script.
    pub fn next_reference(
        &mut self,
        script: &Script,
        locals: &Locals,
    ) -> Result<FormId, ScriptError> {
        self.take_next()?;

        if self.cursor.u8()? != b'r' {
            return Err(ScriptError::BadArguments);
        }

        let index = self.cursor.u16()?;

        reference::resolve(script, locals, index)
    }

    /// Reads one raw two-byte unsigned operand.
    pub fn next_short(&mut self) -> Result<u16, ScriptError> {
        self.take_next()?;

        self.cursor.u16()
    }

    /// Reads one raw two-byte actor-value index operand.
    pub fn next_actor_value(&mut self) -> Result<ActorValue, ScriptError> {
        self.take_next()?;

        let raw = i32::from(self.cursor.i16()?);

        ActorValue::from_index(raw).ok_or(ScriptError::BadArguments)
    }

    /// Reads one numeric operand and evaluates it to `f64`.
    pub fn next_number(
        &mut self,
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<f64, ScriptError> {
        self.take_next()?;

        parse_number_operand(&mut self.cursor, script, locals, host)
    }

    /// Reads one numeric operand and truncates it to an `i32`.
    pub fn next_integer(
        &mut self,
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<i32, ScriptError> {
        let value = self.next_number(script, locals, host)?;

        Ok(double_to_int(value))
    }

    /// Reads an optional trailing integer, returning `default` when absent.
    pub fn next_optional_integer(
        &mut self,
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
        default: i32,
    ) -> Result<i32, ScriptError> {
        if self.has_next() {
            self.next_integer(script, locals, host)
        } else {
            Ok(default)
        }
    }

    /// Rejects unexpected trailing bytes after all declared fields are decoded.
    ///
    /// Message-form operands carry a fixed six-byte secondary-argument trailer
    /// after their reference; other extra bytes remain malformed.
    pub fn finish(mut self) -> Result<(), ScriptError> {
        if self.cursor.is_empty() {
            return Ok(());
        }

        if self.cursor.bytes(6).is_ok() && self.cursor.is_empty() {
            return Ok(());
        }

        Err(ScriptError::BadArguments)
    }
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
