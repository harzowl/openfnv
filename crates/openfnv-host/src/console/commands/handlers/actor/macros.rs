//! Shared shorthand for actor console handlers.

/// Unwraps a parsed argument or returns the command failure result.
macro_rules! required {
    ($expr:expr) => {
        match $expr {
            Ok(value) => value,
            Err(result) => return result,
        }
    };
}

/// Registers one console handler under its canonical table name.
macro_rules! register {
    ($name:literal, $handler:ident) => {
        inventory::submit! {
            crate::console::commands::handlers::HandlerRegistration::new($name, $handler)
        }
    };
}

/// Defines and registers one console actor handler.
macro_rules! handler {
    ($name:ident, $command:literal, |$invocation:ident, $context:ident| $body:block) => {
        fn $name($invocation: Invocation, mut $context: ConsoleContext<'_>) -> CommandResult $body

        register!($command, $name);
    };
}
