//! Decoding of compiled `SCDA` lines, postfix tokens and argument operands.

use crate::error::ScriptError;

/// Flow opcodes in compiled script bytecode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum FlowOpcode {
    /// `Begin` block opener.
    Begin = 0x10,

    /// `End` block closer.
    End = 0x11,

    /// `Set` variable assignment.
    Set = 0x15,

    /// `If` conditional opener.
    If = 0x16,

    /// `Else` branch.
    Else = 0x17,

    /// `ElseIf` branch.
    ElseIf = 0x18,

    /// `EndIf` conditional closer.
    EndIf = 0x19,

    /// Prefix carrying a reference-table index before a real opcode.
    ReferencePrefix = 0x1c,

    /// `ScriptName` header line.
    ScriptName = 0x1d,

    /// `Return` line that ends the script body.
    ///
    /// The interpreter stops when it encounters this opcode at the top level.
    Return = 0x1e,
}

impl FlowOpcode {
    /// Returns the numeric opcode written in bytecode.
    pub(crate) const fn index(self) -> u16 {
        self as u16
    }

    /// Decodes one flow opcode.
    pub(crate) const fn from_index(code: u16) -> Option<Self> {
        Some(match code {
            0x10 => Self::Begin,
            0x11 => Self::End,
            0x15 => Self::Set,
            0x16 => Self::If,
            0x17 => Self::Else,
            0x18 => Self::ElseIf,
            0x19 => Self::EndIf,
            0x1c => Self::ReferencePrefix,
            0x1d => Self::ScriptName,
            0x1e => Self::Return,
            _ => return None,
        })
    }
}

/// First command opcode in the gameplay function section.
pub(crate) const FIRST_FUNCTION: u16 = 0x1000;

/// One decoded compiled line.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Line<'a> {
    /// Optional referenced-object table index for a reference call.
    pub(crate) owner: Option<u16>,

    /// Flow opcode or command opcode.
    pub(crate) code: u16,

    /// Line payload bytes after the length word.
    pub(crate) data: &'a [u8],

    /// Offset of the next line in the bytecode.
    pub(crate) next: usize,
}

/// A token in a compiled postfix expression.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Token<'a> {
    /// Numeric literal or operator text.
    Text {
        /// Token text as stored.
        text: &'a str,
    },

    /// Local variable read, by variable ID.
    Local {
        /// Local variable ID.
        id: u16,
    },

    /// Global variable read, by referenced-object table index.
    Global {
        /// One-based referenced-object index.
        index: u16,
    },

    /// Reference value encoded as a form ID in double bits.
    Reference {
        /// One-based referenced-object index.
        index: u16,
    },

    /// Variable read from another script's locals.
    RemoteVariable {
        /// One-based referenced-object index.
        index: u16,

        /// Variable kind tag (`f`, `l` or `s`).
        kind: u8,

        /// Variable ID within the referenced script.
        id: u16,
    },

    /// Reference owner that qualifies the following function call.
    Owner {
        /// One-based referenced-object index.
        index: u16,
    },

    /// Function call with its packed parameter region.
    Call {
        /// Command opcode including the function section base.
        code: u16,

        /// Packed parameter count and arguments.
        params: &'a [u8],
    },
}

/// Byte cursor over a line payload or packed command argument region.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cursor<'a> {
    /// Remaining bytes.
    data: &'a [u8],

    /// Byte offset of the next field to read.
    ///
    /// Advances after every successful read and stays unchanged on error.
    at: usize,
}

impl<'a> Cursor<'a> {
    /// Starts at the beginning of `data`.
    pub(crate) const fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    /// Reads one byte or reports malformed arguments.
    pub(crate) fn u8(&mut self) -> Result<u8, ScriptError> {
        let value = *self.data.get(self.at).ok_or(ScriptError::BadArguments)?;
        self.at += 1;

        Ok(value)
    }

    /// Reads a little-endian `u16`.
    pub(crate) fn u16(&mut self) -> Result<u16, ScriptError> {
        let word: [u8; 2] = self
            .bytes(2)?
            .try_into()
            .map_err(|_| ScriptError::BadArguments)?;

        Ok(u16::from_le_bytes(word))
    }

    /// Reads a little-endian `i16`.
    pub(crate) fn i16(&mut self) -> Result<i16, ScriptError> {
        Ok(self.u16()? as i16)
    }

    /// Reads a little-endian `u32`.
    pub(crate) fn u32(&mut self) -> Result<u32, ScriptError> {
        let word: [u8; 4] = self
            .bytes(4)?
            .try_into()
            .map_err(|_| ScriptError::BadArguments)?;

        Ok(u32::from_le_bytes(word))
    }

    /// Reads a little-endian `i32`.
    pub(crate) fn i32(&mut self) -> Result<i32, ScriptError> {
        Ok(self.u32()? as i32)
    }

    /// Reads a little-endian `f64`.
    pub(crate) fn f64(&mut self) -> Result<f64, ScriptError> {
        let word: [u8; 8] = self
            .bytes(8)?
            .try_into()
            .map_err(|_| ScriptError::BadArguments)?;

        Ok(f64::from_le_bytes(word))
    }

    /// Reads exactly `count` bytes.
    pub(crate) fn bytes(&mut self, count: usize) -> Result<&'a [u8], ScriptError> {
        let (_, rest) = self
            .data
            .split_at_checked(self.at)
            .ok_or(ScriptError::BadArguments)?;
        let (slice, _) = rest
            .split_at_checked(count)
            .ok_or(ScriptError::BadArguments)?;
        self.at += count;

        Ok(slice)
    }

    /// Returns the number of bytes consumed from the cursor.
    pub(crate) const fn position(&self) -> usize {
        self.at
    }

    /// Returns whether every packed byte has been consumed.
    pub(crate) fn is_empty(&self) -> bool {
        self.at >= self.data.len()
    }
}

impl<'a> Line<'a> {
    /// Decodes one compiled line starting at `offset`.
    pub(crate) fn at(bytes: &'a [u8], offset: usize) -> Result<Self, ScriptError> {
        let start_slice = bytes.get(offset..).ok_or(ScriptError::BadBytecode)?;
        let mut cursor = Cursor::new(start_slice);
        let mut code = cursor.u16()?;
        let mut owner = None;

        if code == FlowOpcode::ReferencePrefix.index() {
            owner = Some(cursor.u16()?);
            code = cursor.u16()?;
        }

        let length = usize::from(cursor.u16()?);
        let data = cursor.bytes(length)?;
        let next = offset
            .checked_add(cursor.position())
            .ok_or(ScriptError::BadBytecode)?;

        Ok(Self {
            owner,
            code,
            data,
            next,
        })
    }
}

impl<'a> Token<'a> {
    /// Splits a compiled expression into postfix tokens.
    pub(crate) fn tokenize(bytes: &'a [u8]) -> Result<Vec<Self>, ScriptError> {
        let mut tokens = Vec::new();
        let mut at = 0usize;
        let mut joined = false;

        while at < bytes.len() {
            if bytes[at] == b' ' {
                at += 1;
            } else if !joined {
                return Err(ScriptError::BadExpression);
            }

            joined = false;

            let token = token_at(bytes, &mut at, &mut joined)?;
            tokens.push(token);
        }

        Ok(tokens)
    }
}

/// Decodes one token from the expression bytes.
fn token_at<'a>(
    bytes: &'a [u8],
    at: &mut usize,
    joined: &mut bool,
) -> Result<Token<'a>, ScriptError> {
    let rest = bytes.get(*at..).ok_or(ScriptError::BadExpression)?;
    let tag = *rest.first().ok_or(ScriptError::BadExpression)?;

    match tag {
        b'X' => read_call(rest, at),
        b'r' => read_reference_prefix(rest, at, joined),
        b'G' => read_indexed(rest, at, TokenKind::Global),
        b'Z' => read_indexed(rest, at, TokenKind::Reference),
        b's' | b'f' | b'l' => read_indexed(rest, at, TokenKind::Local),
        _ => read_text(rest, at),
    }
}

/// Kind of indexed postfix token.
enum TokenKind {
    /// Global variable read.
    Global,

    /// Encoded form reference value.
    ///
    /// The index addresses a `SCRO`/`SCRV` reference-table slot whose value is
    /// encoded as double bits.
    Reference,

    /// Local variable read.
    Local,
}

/// Reads one indexed token and advances the expression cursor.
fn read_indexed<'a>(
    rest: &'a [u8],
    at: &mut usize,
    kind: TokenKind,
) -> Result<Token<'a>, ScriptError> {
    let index = read_index(rest)?;
    *at += 3;

    Ok(match kind {
        TokenKind::Global => Token::Global { index },
        TokenKind::Reference => Token::Reference { index },
        TokenKind::Local => Token::Local { id: index },
    })
}

/// Reads a function call token with its packed parameter bytes.
fn read_call<'a>(rest: &'a [u8], at: &mut usize) -> Result<Token<'a>, ScriptError> {
    let code = read_word(rest, 1)?;
    let length = usize::from(read_word(rest, 3)?);
    let end = 5usize
        .checked_add(length)
        .ok_or(ScriptError::BadExpression)?;
    let params = rest.get(5..end).ok_or(ScriptError::BadExpression)?;
    *at += end;

    Ok(Token::Call { code, params })
}

/// Reads `r` as a call owner before `X`, or a remote script variable.
fn read_reference_prefix<'a>(
    rest: &'a [u8],
    at: &mut usize,
    joined: &mut bool,
) -> Result<Token<'a>, ScriptError> {
    let index = read_index(rest)?;
    let follower = *rest.get(3).ok_or(ScriptError::BadExpression)?;

    match follower {
        b'X' => {
            *at += 3;
            *joined = true;

            Ok(Token::Owner { index })
        }
        kind @ (b'f' | b'l' | b's') => {
            let id = read_word(rest, 4)?;
            *at += 6;

            Ok(Token::RemoteVariable { index, kind, id })
        }
        _ => Err(ScriptError::BadExpression),
    }
}

/// Reads an indexed token's one-based table number.
fn read_index(rest: &[u8]) -> Result<u16, ScriptError> {
    read_word(rest, 1)
}

/// Reads one little-endian word at an offset inside a token slice.
fn read_word(rest: &[u8], offset: usize) -> Result<u16, ScriptError> {
    let pair = rest
        .get(offset..offset + 2)
        .ok_or(ScriptError::BadExpression)?;

    Ok(u16::from_le_bytes([pair[0], pair[1]]))
}

/// Reads a whitespace-delimited number or operator token.
fn read_text<'a>(rest: &'a [u8], at: &mut usize) -> Result<Token<'a>, ScriptError> {
    let length = rest
        .iter()
        .position(|byte| *byte == b' ')
        .unwrap_or(rest.len());
    let text = std::str::from_utf8(&rest[..length]).map_err(|_| ScriptError::BadExpression)?;
    *at += length;

    Ok(Token::Text { text })
}

/// Returns whether every command and expression in the script is implemented.
pub(crate) fn script_supported(script: &openfnv_data::Script) -> bool {
    let mut at = 0usize;

    while at < script.bytecode.len() {
        let Ok(line) = Line::at(&script.bytecode, at) else {
            return false;
        };

        if !line_supported(line) {
            return false;
        }

        at = line.next;
    }

    true
}

/// Returns whether one decoded line only uses implemented opcodes and commands.
fn line_supported(line: Line<'_>) -> bool {
    match FlowOpcode::from_index(line.code) {
        Some(FlowOpcode::Begin) => line.data.len() >= 6,
        Some(FlowOpcode::End | FlowOpcode::EndIf | FlowOpcode::ScriptName | FlowOpcode::Return) => {
            true
        }
        Some(FlowOpcode::Else) => line.data.len() >= 2,
        Some(FlowOpcode::If | FlowOpcode::ElseIf) => condition_supported(line.data),
        Some(FlowOpcode::Set) => set_supported(line.data),
        _ if line.code >= FIRST_FUNCTION => function_supported(line.code - FIRST_FUNCTION),
        _ => false,
    }
}

/// Returns whether an `If` or `ElseIf` payload has a supported expression.
fn condition_supported(data: &[u8]) -> bool {
    let mut cursor = Cursor::new(data);

    if cursor.u16().is_err() {
        return false;
    }

    let Ok(condition_len) = cursor.u16() else {
        return false;
    };
    let Ok(condition) = cursor.bytes(usize::from(condition_len)) else {
        return false;
    };

    super::expression::supported(condition)
}

/// Returns whether a `Set` payload targets a supported variable and expression.
fn set_supported(data: &[u8]) -> bool {
    let mut cursor = Cursor::new(data);

    let Ok(kind) = cursor.u8() else {
        return false;
    };

    if matches!(kind, b'G' | b'f' | b'l' | b's') {
        if cursor.u16().is_err() {
            return false;
        }
    } else if kind == b'r' {
        if cursor.u16().is_err() {
            return false;
        }

        let Ok(target_kind) = cursor.u8() else {
            return false;
        };

        if !matches!(target_kind, b'f' | b'l' | b's') || cursor.u16().is_err() {
            return false;
        }
    } else {
        return false;
    }

    let Ok(expression_len) = cursor.u16() else {
        return false;
    };
    let Ok(expression) = cursor.bytes(usize::from(expression_len)) else {
        return false;
    };

    super::expression::supported(expression)
}

pub(crate) use super::command::function_supported;
