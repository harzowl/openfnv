//! Declarative command definition metadata shared by all command scopes.

use super::parameter::CommandArgument;
use super::status::{CommandBlocker, CommandStatus};
use crate::vm::command::CommandMetadata;

/// One declarative command definition exposed to parsers and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDefinition {
    /// Retail command family that owns the definition.
    pub scope: crate::CommandScope,

    /// Retail opcode in the table's code space.
    pub opcode: u16,

    /// Canonical command name.
    pub name: &'static str,

    /// Retail short alias, or an empty string when absent.
    pub alias: &'static str,

    /// Retail help description, possibly empty for non-runnable entries.
    pub description: &'static str,

    /// Public documentation link for the command.
    pub documentation: &'static str,

    /// Audit status of the declaration.
    pub status: CommandStatus,

    /// Prerequisite subsystem for blocked declarations.
    pub blocker: Option<CommandBlocker>,

    /// Whether execution requires an owning reference.
    pub owner: bool,

    /// Owning and test source paths separated by `;` for runnable commands.
    pub audit: &'static str,

    /// Derived positional argument schema.
    pub arguments: &'static [CommandArgument],

    /// Fallback parameter descriptors for non-runnable declarations.
    pub parameters: &'static [crate::CommandParameterDescriptor],

    /// Whether the definition is explicit non-runnable state.
    pub unimplemented: bool,
}

impl CommandDefinition {
    /// Builds one definition from derive metadata and a resolved scope code.
    pub(crate) const fn from_metadata<T: CommandMetadata>(
        scope: crate::CommandScope,
        opcode: u16,
        unimplemented: bool,
    ) -> Self {
        Self {
            scope,
            opcode,
            name: T::NAME,
            alias: T::ALIAS,
            description: T::DESCRIPTION,
            documentation: T::DOCUMENTATION,
            status: T::STATUS,
            blocker: T::BLOCKER,
            owner: T::OWNER,
            audit: T::AUDIT,
            arguments: T::ARGS,
            parameters: T::PARAMETERS,
            unimplemented,
        }
    }

    /// Returns one declared command definition by canonical name or alias.
    #[must_use]
    pub fn find(name: &str) -> Option<Self> {
        let table = super::table::CommandTable::global();

        table
            .script_definition(name)
            .or_else(|| table.console_definition(name))
            .or_else(|| table.parser_definition(name))
            .copied()
    }
}
