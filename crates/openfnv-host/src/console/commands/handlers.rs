//! Registered console command handlers and table-name dispatch.

mod action;
mod query;

use std::collections::HashMap;
use std::sync::OnceLock;

use super::CommandResult;
use super::parser::Invocation;
use crate::{DataDirectory, SessionHost};

pub(crate) use action::run_set;

/// Handler entry point receiving parsed invocation data.
type HandlerFn = fn(Invocation, &mut SessionHost, Option<&DataDirectory>) -> CommandResult;

/// One command handler registration collected from its definition.
pub(crate) struct HandlerRegistration {
    /// Canonical command name matched against table entries.
    name: &'static str,

    /// Handler entry point receiving parsed invocation data.
    run: HandlerFn,
}

impl HandlerRegistration {
    /// Builds a registration for one named handler function.
    pub(crate) const fn new(name: &'static str, run: HandlerFn) -> Self {
        Self { name, run }
    }
}

inventory::collect!(HandlerRegistration);

/// Handlers indexed by canonical command name.
struct HandlerRegistry {
    /// Registered handlers keyed by their table name.
    handlers: HashMap<&'static str, &'static HandlerRegistration>,
}

impl HandlerRegistry {
    /// Collects handlers and rejects duplicate command names.
    fn collect() -> Result<Self, &'static str> {
        let mut handlers = HashMap::new();

        for registration in inventory::iter::<HandlerRegistration> {
            if handlers.insert(registration.name, registration).is_some() {
                return Err(registration.name);
            }
        }

        Ok(Self { handlers })
    }
}

/// Lazily collected handler registry shared by all console runs.
static REGISTRY: OnceLock<Result<HandlerRegistry, &'static str>> = OnceLock::new();

/// Returns the collected registry or the first duplicate command name.
fn registry() -> Result<&'static HandlerRegistry, &'static str> {
    let result = REGISTRY.get_or_init(HandlerRegistry::collect);

    result.as_ref().map_err(|name| *name)
}

/// Dispatches one parsed invocation to its registered handler.
pub(super) fn execute(
    invocation: Invocation,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> CommandResult {
    let name = invocation.command.name.as_str();
    let registration = match registry() {
        Ok(registry) => registry.handlers.get(name).copied(),
        Err(duplicate) => {
            return CommandResult::error(format!(
                "Console handler registry error: duplicate {duplicate}."
            ));
        }
    };

    match registration {
        Some(registration) => (registration.run)(invocation, host, data),
        // TODO(#405): add handlers for the remaining retail command table entries.
        None => CommandResult::error(format!("Command \"{name}\" is not implemented.")),
    }
}

/// Returns every registered handler name for registry tests.
#[cfg(test)]
pub(crate) fn registered_names() -> Vec<&'static str> {
    inventory::iter::<HandlerRegistration>
        .into_iter()
        .map(|registration| registration.name)
        .collect()
}
