//! Registered console command handlers and table-name dispatch.

mod action;
mod actor;
mod ownership;
mod query;
mod script;
mod settings;
mod world;

use std::collections::HashMap;
use std::sync::OnceLock;

use openfnv_core::FormId;
use openfnv_render::RenderSettings;
use openfnv_world::World;

use super::CommandResult;
use super::parser::Invocation;
use crate::{DataDirectory, SessionHost};

pub(crate) use action::run_set;

/// Host resources handed to one console handler.
pub(crate) struct ConsoleContext<'a> {
    /// Session receiving command side effects.
    pub(crate) host: &'a mut SessionHost,

    /// Data directory for save commands.
    pub(crate) data: Option<&'a DataDirectory>,

    /// Live settings view for original INI-name commands.
    pub(crate) settings: Option<&'a mut RenderSettings>,
}

/// Handler entry point receiving parsed invocation data and host resources.
type HandlerFn = fn(Invocation, ConsoleContext<'_>) -> CommandResult;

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
    settings: Option<&mut RenderSettings>,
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
        Some(registration) => (registration.run)(
            invocation,
            ConsoleContext {
                host,
                data,
                settings,
            },
        ),
        // TODO(#405): add handlers for the remaining retail command table entries.
        None => CommandResult::error(format!("Command \"{name}\" is not implemented.")),
    }
}

/// Builds the standard usage failure for one parsed invocation.
pub(super) fn usage_error(invocation: &super::parser::Invocation) -> CommandResult {
    CommandResult::failed(invocation.usage())
}

/// Resolves a console form query by hexadecimal FormID or editor-ID lookup.
pub(super) fn resolve_form_query(
    session: &openfnv_game::Session,
    query: &str,
    known: impl Fn(&World, FormId) -> bool,
    by_name: impl Fn(&World, &str) -> Option<FormId>,
) -> Option<FormId> {
    let hex = query
        .strip_prefix("0x")
        .or_else(|| query.strip_prefix("0X"))
        .unwrap_or(query);

    session.with_world(|world| {
        if let Ok(raw) = u32::from_str_radix(hex, 16) {
            let id = FormId::from_raw(raw);

            if known(world, id) {
                return Some(id);
            }
        }

        by_name(world, query)
    })
}

/// Returns every registered handler name for registry tests.
#[cfg(test)]
pub(crate) fn registered_names() -> Vec<&'static str> {
    inventory::iter::<HandlerRegistration>
        .into_iter()
        .map(|registration| registration.name)
        .collect()
}
