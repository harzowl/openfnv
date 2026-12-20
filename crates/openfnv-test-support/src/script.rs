//! Builders for synthetic compiled ObScript lines in tests.

/// Encodes one compiled script line with an optional reference-owner prefix.
#[must_use]
pub fn line(on: Option<u16>, code: u16, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();

    if let Some(index) = on {
        out.extend_from_slice(&0x1cu16.to_le_bytes());
        out.extend_from_slice(&index.to_le_bytes());
    }

    out.extend_from_slice(&code.to_le_bytes());
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(data);

    out
}

/// Encodes an `If` or `ElseIf` payload with its line skip and expression.
#[must_use]
pub fn condition(skip: i16, expression: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&skip.to_le_bytes());
    out.extend_from_slice(&(expression.len() as u16).to_le_bytes());
    out.extend_from_slice(expression);

    out
}

/// Encodes a packed command argument list with its leading count word.
#[must_use]
pub fn arguments(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(parts.len() as u16).to_le_bytes());

    for part in parts {
        out.extend_from_slice(part);
    }

    out
}

/// Encodes one integer command operand.
#[must_use]
pub fn integer_arg(value: i32) -> Vec<u8> {
    let mut out = vec![b'n'];
    out.extend_from_slice(&value.to_le_bytes());

    out
}

/// Encodes one floating-point command operand.
#[must_use]
pub fn z_number(value: f64) -> Vec<u8> {
    let mut out = vec![b'z'];
    out.extend_from_slice(&value.to_le_bytes());

    out
}

/// Encodes one referenced-object command operand.
#[must_use]
pub fn ref_arg(index: u16) -> Vec<u8> {
    let mut out = vec![b'r'];
    out.extend_from_slice(&index.to_le_bytes());

    out
}

/// Encodes one length-prefixed string command operand.
#[must_use]
pub fn string_arg(value: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(value.len() as u16).to_le_bytes());
    out.extend_from_slice(value.as_bytes());

    out
}

/// Encodes one actor-value index command operand.
#[must_use]
pub fn actor_value_arg(value: u16) -> Vec<u8> {
    value.to_le_bytes().to_vec()
}

/// Wraps compiled statements in a quest-script Begin/End bytecode body.
#[must_use]
pub fn begin_end_bytecode(statements: &[Vec<u8>]) -> Vec<u8> {
    let mut body = Vec::new();

    for statement in statements {
        body.extend_from_slice(statement);
    }

    body.extend_from_slice(&line(None, 0x11, &[]));

    let body_len = u32::try_from(body.len()).expect("bytecode size");

    let mut begin_bytes = 0i16.to_le_bytes().to_vec();
    begin_bytes.extend_from_slice(&body_len.to_le_bytes());

    let mut bytecode = line(None, 0x1d, &[]);
    bytecode.extend_from_slice(&line(None, 0x10, &begin_bytes));
    bytecode.extend_from_slice(&body);

    bytecode
}
