//! Declarative command definition metadata shared by all command scopes.

use std::ops::Deref;

use super::parameter::CommandArgument;
use super::status::{CommandBlocker, CommandStatus};
use crate::vm::command::CommandMetadata;

/// Opcode, canonical names and help text of one command definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandHeader {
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
}

/// Ownership, audit and runnable-state flags of one command definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandOwnership {
    /// Whether execution requires an owning reference.
    pub owner: bool,

    /// Owning and test source paths separated by `;` for runnable commands.
    pub audit: &'static str,

    /// Whether the definition is explicit non-runnable state.
    pub unimplemented: bool,
}

/// Positional argument and fallback parameter schemas of one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandArgumentSchema {
    /// Derived positional argument schema.
    pub arguments: &'static [CommandArgument],

    /// Fallback parameter descriptors for non-runnable declarations.
    pub parameters: &'static [crate::CommandParameterDescriptor],
}

/// One declarative command definition exposed to parsers and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDefinition {
    /// Retail command family that owns the definition.
    pub scope: crate::CommandScope,

    /// Opcode, names and help text.
    pub header: CommandHeader,

    /// Audit status of the declaration.
    pub status: CommandStatus,

    /// Prerequisite subsystem for blocked declarations.
    pub blocker: Option<CommandBlocker>,

    /// Ownership, audit paths and runnable flag.
    pub ownership: CommandOwnership,

    /// Positional argument and fallback parameter schemas.
    pub schema: CommandArgumentSchema,
}

impl Deref for CommandDefinition {
    type Target = CommandHeader;

    fn deref(&self) -> &Self::Target {
        &self.header
    }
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
            header: CommandHeader {
                opcode,
                name: T::NAME,
                alias: T::ALIAS,
                description: T::DESCRIPTION,
                documentation: T::DOCUMENTATION,
            },
            status: T::STATUS,
            blocker: T::BLOCKER,
            ownership: CommandOwnership {
                owner: T::OWNER,
                audit: T::AUDIT,
                unimplemented,
            },
            schema: CommandArgumentSchema {
                arguments: T::ARGS,
                parameters: T::PARAMETERS,
            },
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
