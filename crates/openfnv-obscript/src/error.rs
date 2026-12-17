//! Errors that stop one ObScript run.

/// Why a script line, expression or reference could not be executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptError {
    /// A compiled line extends past the bytecode or has the wrong length.
    BadBytecode,

    /// The line uses a flow opcode or command outside this runtime slice.
    UnsupportedCommand {
        /// Unsupported opcode.
        code: u16,
    },

    /// The postfix expression is malformed or has the wrong operand count.
    BadExpression,

    /// A command's packed argument bytes do not match its parameter list.
    BadArguments,

    /// A referenced-object index or local reference variable does not name a form.
    MissingReference,

    /// A command that needs an owning reference was called without one.
    MissingOwner,

    /// A `Set` target or operand kind is outside this runtime slice.
    UnsupportedOperand,

    /// An if or while nesting level exceeded the fixed runner stacks.
    StackOverflow,

    /// Division or remainder used a zero divisor.
    DivisionByZero,

    /// Two commands registered the same gameplay function index.
    DuplicateCommand {
        /// Function index claimed more than once.
        index: u16,
    },

    /// Two commands registered the same canonical name.
    DuplicateCommandName {
        /// Name claimed more than once.
        name: &'static str,
    },
}
