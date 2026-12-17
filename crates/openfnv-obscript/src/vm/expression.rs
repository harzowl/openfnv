//! Typed postfix expression evaluation for compiled ObScript lines.

use openfnv_data::Script;
use std::cmp::Ordering;

use super::{
    bytecode::{FIRST_FUNCTION, Token, function_supported, tokenize_expression},
    command::call_function,
    double_to_int,
    locals::Locals,
    reference,
};
use crate::{ScriptHost, error::ScriptError};

/// Maximum operands held by one expression stack.
const OPERAND_STACK_LIMIT: usize = 32;

/// One evaluated operand, kept as an integer or double like the original.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Value {
    /// 32-bit integer operand.
    Int {
        /// Stored integer value.
        value: i32,
    },

    /// Double-precision operand.
    Float {
        /// Stored double value.
        value: f64,
    },
}

impl Value {
    /// Returns the numeric value as a double.
    pub(crate) fn to_f64(self) -> f64 {
        match self {
            Self::Int { value } => f64::from(value),
            Self::Float { value } => value,
        }
    }

    /// Returns whether the operand is nonzero in a condition.
    pub(crate) fn truthy(self) -> bool {
        match self {
            Self::Int { value } => value != 0,
            Self::Float { value } => value != 0.0,
        }
    }
}

/// One binary operator token in a compiled expression.
#[derive(Debug, Clone, Copy)]
enum BinaryOp {
    /// Logical conjunction (`&&`).
    ///
    /// Produces true only when both operands are truthy.
    And,

    /// Logical disjunction (`||`).
    ///
    /// Produces true when either operand is truthy.
    Or,

    /// Equality comparison (`==`).
    ///
    /// Compares numeric operands and produces a truth flag.
    Equal,

    /// Inequality comparison (`!=`).
    ///
    /// Compares numeric operands and negates the equality result.
    NotEqual,

    /// Less-than comparison (`<`).
    ///
    /// Produces true when the left operand is numerically smaller.
    Less,

    /// Less-than-or-equal comparison (`<=`).
    ///
    /// Produces true when the left operand is not greater than the right.
    LessEqual,

    /// Greater-than comparison (`>`).
    ///
    /// Produces true when the left operand is numerically larger.
    Greater,

    /// Greater-than-or-equal comparison (`>=`).
    ///
    /// Produces true when the left operand is not smaller than the right.
    GreaterEqual,

    /// Addition (`+`).
    ///
    /// Adds two numeric operands using the runtime's integer or float rule.
    Add,

    /// Subtraction (`-`).
    ///
    /// Subtracts the right operand from the left operand.
    Sub,

    /// Multiplication (`*`).
    ///
    /// Multiplies two numeric operands using the runtime's integer or float
    /// rule.
    Mul,

    /// Division (`/`).
    ///
    /// Divides the left operand by the right operand.
    Divide,

    /// Remainder (`%`) using wrapping integer remainder or the float fallback.
    Modulus,
}

impl BinaryOp {
    /// Parses one operator spelling from a compiled expression.
    fn from_text(text: &str) -> Option<Self> {
        match text {
            "&&" => Some(Self::And),
            "||" => Some(Self::Or),
            "==" => Some(Self::Equal),
            "!=" => Some(Self::NotEqual),
            "<" => Some(Self::Less),
            "<=" => Some(Self::LessEqual),
            ">" => Some(Self::Greater),
            ">=" => Some(Self::GreaterEqual),
            "+" => Some(Self::Add),
            "-" => Some(Self::Sub),
            "*" => Some(Self::Mul),
            "/" => Some(Self::Divide),
            "%" => Some(Self::Modulus),
            _ => None,
        }
    }

    /// Returns whether the operator is arithmetic rather than logic.
    fn is_arithmetic(self) -> bool {
        matches!(
            self,
            Self::Add | Self::Sub | Self::Mul | Self::Divide | Self::Modulus
        )
    }

    /// Applies a comparison to an optional ordering; NaN is unequal only.
    fn matches(self, ordering: Option<Ordering>) -> bool {
        match (self, ordering) {
            (Self::Equal, Some(Ordering::Equal)) => true,
            (Self::NotEqual, Some(Ordering::Equal)) => false,
            (Self::NotEqual, _) => true,
            (Self::Less, Some(Ordering::Less)) => true,
            (Self::LessEqual, Some(Ordering::Less | Ordering::Equal)) => true,
            (Self::Greater, Some(Ordering::Greater)) => true,
            (Self::GreaterEqual, Some(Ordering::Greater | Ordering::Equal)) => true,
            _ => false,
        }
    }
}

/// Returns whether an expression uses only supported operators and calls.
pub(crate) fn supported(bytes: &[u8]) -> bool {
    let Ok(tokens) = tokenize_expression(bytes) else {
        return false;
    };
    let mut depth = 0usize;
    let mut index = 0usize;

    while index < tokens.len() {
        if !apply_supported_token(&tokens, &mut index, &mut depth) {
            return false;
        }
    }

    depth == 1
}

/// Validates one token and advances to the next token or call pair.
fn apply_supported_token(tokens: &[Token<'_>], index: &mut usize, depth: &mut usize) -> bool {
    match tokens[*index] {
        Token::Owner { .. } => {
            let Some(Token::Call { code, .. }) = tokens.get(*index + 1) else {
                return false;
            };

            if !call_supported(*code) || !push_operand(depth) {
                return false;
            }

            *index += 2;

            true
        }
        Token::Call { code, .. } => {
            if !call_supported(code) || !push_operand(depth) {
                return false;
            }

            *index += 1;

            true
        }
        Token::Local { .. } | Token::Global { .. } | Token::Reference { .. } => {
            if !push_operand(depth) {
                return false;
            }

            *index += 1;

            true
        }
        Token::RemoteVariable { kind, .. } => {
            if !matches!(kind, b'f' | b'l' | b's') || !push_operand(depth) {
                return false;
            }

            *index += 1;

            true
        }
        Token::Text { text } => {
            if !text_supported(text, depth) {
                return false;
            }

            *index += 1;

            true
        }
    }
}

/// Validates one literal or operator token.
fn text_supported(text: &str, depth: &mut usize) -> bool {
    if text.parse::<i32>().is_ok() || text.parse::<f64>().is_ok() {
        return push_operand(depth);
    }

    if text == "~" || text == "!" {
        return *depth >= 1;
    }

    if BinaryOp::from_text(text).is_some() {
        if *depth < 2 {
            return false;
        }

        *depth -= 1;

        return true;
    }

    false
}

/// Pushes one operand while enforcing the stack limit.
fn push_operand(depth: &mut usize) -> bool {
    if *depth >= OPERAND_STACK_LIMIT {
        return false;
    }

    *depth += 1;

    true
}

/// Returns whether a command opcode is implemented by this runtime.
fn call_supported(code: u16) -> bool {
    code >= FIRST_FUNCTION && function_supported(code - FIRST_FUNCTION)
}

/// Evaluates one compiled postfix expression.
pub(crate) fn evaluate(
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    bytes: &[u8],
) -> Result<Value, ScriptError> {
    if bytes.is_empty() {
        return Ok(Value::Float { value: 0.0 });
    }

    let tokens = tokenize_expression(bytes)?;
    let mut stack: Vec<Value> = Vec::new();
    let mut owner: Option<u16> = None;

    for token in tokens {
        evaluate_token(token, script, locals, host, &mut stack, &mut owner)?;
    }

    if owner.is_some() || stack.len() != 1 {
        return Err(ScriptError::BadExpression);
    }

    stack.pop().ok_or(ScriptError::BadExpression)
}

/// Evaluates one postfix token into the operand stack.
fn evaluate_token(
    token: Token<'_>,
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    stack: &mut Vec<Value>,
    owner: &mut Option<u16>,
) -> Result<(), ScriptError> {
    match token {
        Token::Text { text } => evaluate_text(text, stack),
        Token::Local { id } => push(
            stack,
            Value::Float {
                value: locals.get(u32::from(id)),
            },
        ),
        Token::Global { index } => {
            let form = reference::resolve(script, locals, index)?;
            let value = host.global_value(form)?;

            push(stack, Value::Float { value })
        }
        Token::Reference { index } => {
            let form = reference::resolve(script, locals, index)?;

            push(
                stack,
                Value::Float {
                    value: reference::encode_form(form),
                },
            )
        }
        Token::RemoteVariable { index, kind, id } => {
            let form = reference::resolve(script, locals, index)?;
            let value = host.remote_variable(form, kind, id)?;

            push(stack, Value::Float { value })
        }
        Token::Owner { index } => {
            *owner = Some(index);

            Ok(())
        }
        Token::Call { code, params } => {
            let resolved = match *owner {
                Some(index) => Some(reference::resolve(script, locals, index)?),
                None => None,
            };
            *owner = None;

            let value = call_function(code, resolved, params, script, locals, host)?;

            push(stack, Value::Float { value })
        }
    }
}

/// Applies one numeric literal or operator token.
fn evaluate_text(text: &str, stack: &mut Vec<Value>) -> Result<(), ScriptError> {
    if let Ok(value) = text.parse::<i32>() {
        return push(stack, Value::Int { value });
    }

    if let Ok(value) = text.parse::<f64>() {
        return push(stack, Value::Float { value });
    }

    apply_operator(text, stack)
}

/// Pushes an operand while enforcing the expression stack limit.
fn push(stack: &mut Vec<Value>, value: Value) -> Result<(), ScriptError> {
    if stack.len() >= OPERAND_STACK_LIMIT {
        return Err(ScriptError::StackOverflow);
    }

    stack.push(value);

    Ok(())
}

/// Pops two operands, or returns an expression error.
fn pop_binary(stack: &mut Vec<Value>) -> Result<(Value, Value), ScriptError> {
    let right = stack.pop().ok_or(ScriptError::BadExpression)?;
    let left = stack.pop().ok_or(ScriptError::BadExpression)?;

    Ok((left, right))
}

/// Applies one postfix operator to the operand stack.
fn apply_operator(text: &str, stack: &mut Vec<Value>) -> Result<(), ScriptError> {
    if text == "~" || text == "!" {
        let operand = stack.pop().ok_or(ScriptError::BadExpression)?;
        let value = if text == "~" {
            negate(operand)
        } else {
            Value::Int {
                value: i32::from(!operand.truthy()),
            }
        };

        return push(stack, value);
    }

    let operator = BinaryOp::from_text(text).ok_or(ScriptError::BadExpression)?;
    let (left, right) = pop_binary(stack)?;
    let result = apply_binary(operator, left, right)?;

    push(stack, result)
}

/// Negates one operand while preserving its integer or float type.
fn negate(operand: Value) -> Value {
    match operand {
        Value::Int { value } => Value::Int {
            value: value.wrapping_neg(),
        },
        Value::Float { value } => Value::Float { value: -value },
    }
}

/// Applies one parsed binary operator to two operands.
fn apply_binary(operator: BinaryOp, left: Value, right: Value) -> Result<Value, ScriptError> {
    if operator.is_arithmetic() {
        return arithmetic(operator, left, right);
    }

    let value = match operator {
        BinaryOp::And => i32::from(left.truthy() && right.truthy()),
        BinaryOp::Or => i32::from(left.truthy() || right.truthy()),
        _ => i32::from(operator.matches(ordering(left, right))),
    };

    Ok(Value::Int { value })
}

/// Returns the comparison ordering for integer or float operands.
fn ordering(left: Value, right: Value) -> Option<Ordering> {
    match (left, right) {
        (Value::Int { value: a }, Value::Int { value: b }) => Some(a.cmp(&b)),
        _ => left.to_f64().partial_cmp(&right.to_f64()),
    }
}

/// Applies arithmetic with integer preservation and float fallback.
fn arithmetic(operator: BinaryOp, left: Value, right: Value) -> Result<Value, ScriptError> {
    let divisor = right.to_f64();

    if matches!(operator, BinaryOp::Divide | BinaryOp::Modulus) && divisor == 0.0 {
        return Err(ScriptError::DivisionByZero);
    }

    if let (Value::Int { value: a }, Value::Int { value: b }) = (left, right) {
        let value = match operator {
            BinaryOp::Add => a.wrapping_add(b),
            BinaryOp::Sub => a.wrapping_sub(b),
            BinaryOp::Mul => a.wrapping_mul(b),
            BinaryOp::Divide => a.wrapping_div(b),
            BinaryOp::Modulus => a.wrapping_rem(b),
            _ => return Err(ScriptError::BadExpression),
        };

        return Ok(Value::Int { value });
    }

    let (a, b) = (left.to_f64(), right.to_f64());
    let value = match operator {
        BinaryOp::Add => a + b,
        BinaryOp::Sub => a - b,
        BinaryOp::Mul => a * b,
        BinaryOp::Divide => a / b,
        BinaryOp::Modulus => float_modulus(a, b),
        _ => return Err(ScriptError::BadExpression),
    };

    Ok(Value::Float { value })
}

/// Applies integer remainder to mixed float operands as the original does.
fn float_modulus(left: f64, right: f64) -> f64 {
    f64::from(double_to_int(left).wrapping_rem(double_to_int(right)))
}
