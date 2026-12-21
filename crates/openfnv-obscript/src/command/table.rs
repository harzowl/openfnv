//! Declarative console, ObScript and parser command metadata registry.
//!
//! Every command and parser keyword owns one Rust declaration. This module
//! collects those declarations into deterministic lookup tables ordered by
//! scope and retail opcode.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::definition::CommandDefinition;
use super::parameter::CommandParameter;
use super::status::{CommandBlocker, CommandStatus};

/// Which retail command family owns one command entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandScope {
    /// Console-only command entry.
    Console,

    /// Gameplay and script function table entry.
    Script,

    /// Compiler parser keyword table entry.
    Parser,
}

/// Names, opcode, documentation and ownership text of one command entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandInfoHeader {
    /// Command opcode in the retail opcode space.
    pub opcode: u16,

    /// Canonical command name.
    pub name: String,

    /// Retail short alias, or an empty string when the command has none.
    pub alias: String,

    /// Retail help description, possibly empty when the command has none.
    pub description: String,

    /// Whether script execution requires a reference prefix.
    pub requires_reference: bool,

    /// Public documentation link for the command's expected behaviour.
    pub documentation: String,

    /// Owning handler and test paths separated by `;` when implemented.
    pub owner: String,
}

/// One command definition from the console, script or parser tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandInfo {
    /// Table that owns this entry.
    pub scope: CommandScope,

    /// Names, opcode, documentation and ownership text.
    pub header: CommandInfoHeader,

    /// Audit status of the entry.
    pub status: CommandStatus,

    /// Prerequisite subsystem when the entry is blocked.
    pub blocker: Option<CommandBlocker>,

    /// Positional parameters in argument order.
    pub parameters: Vec<CommandParameter>,
}

impl std::ops::Deref for CommandInfo {
    type Target = CommandInfoHeader;

    fn deref(&self) -> &Self::Target {
        &self.header
    }
}

impl CommandInfo {
    /// Builds one public command record from its code declaration.
    fn from_definition(definition: &CommandDefinition) -> Self {
        let parameters = if definition.ownership.unimplemented {
            definition
                .schema
                .parameters
                .iter()
                .map(|parameter| CommandParameter {
                    kind: parameter.kind,
                    optional: parameter.optional,
                    label: parameter.label.to_string(),
                })
                .collect()
        } else {
            definition
                .schema
                .arguments
                .iter()
                .map(|argument| CommandParameter {
                    kind: argument.kind,
                    optional: argument.optional,
                    label: argument.name.to_string(),
                })
                .collect()
        };

        Self {
            scope: definition.scope,
            header: CommandInfoHeader {
                opcode: definition.opcode,
                name: definition.name.to_string(),
                alias: definition.alias.to_string(),
                description: definition.description.to_string(),
                requires_reference: definition.ownership.owner,
                documentation: definition.documentation.to_string(),
                owner: definition.ownership.audit.to_string(),
            },
            status: definition.status,
            blocker: definition.blocker,
            parameters,
        }
    }

    /// Returns whether `token` matches the canonical name or short alias.
    #[must_use]
    pub fn matches(&self, token: &str) -> bool {
        self.name.eq_ignore_ascii_case(token)
            || (!self.alias.is_empty() && self.alias.eq_ignore_ascii_case(token))
    }

    /// Generates a usage string from the metadata and parameter descriptors.
    #[must_use]
    pub fn syntax(&self) -> String {
        let mut text = self.name.clone();

        for parameter in &self.parameters {
            let label = if parameter.label.is_empty() {
                "Value"
            } else {
                parameter.label.as_str()
            };

            if parameter.optional {
                text.push_str(&format!(" [<{label}>]"));
            } else {
                text.push_str(&format!(" <{label}>"));
            }
        }

        text
    }

    /// Formats the command as one retail `help` output line.
    ///
    /// The line omits absent aliases and descriptions and keeps the retail
    /// parenthesis and arrow separators for present fields.
    #[must_use]
    pub fn help_line(&self) -> String {
        let mut line = self.name.clone();

        if !self.alias.is_empty() {
            line.push_str(&format!(" ({})", self.alias));
        }

        if !self.description.is_empty() {
            line.push_str(&format!(" -> {}", self.description));
        }

        line
    }

    /// Returns whether a `help` search matches name, alias or description.
    #[must_use]
    pub fn matches_search(&self, query: &str) -> bool {
        query.is_empty()
            || contains_ignore_ascii_case(&self.name, query)
            || contains_ignore_ascii_case(&self.alias, query)
            || contains_ignore_ascii_case(&self.description, query)
    }
}

/// Returns whether `haystack` contains `needle` ignoring ASCII case.
fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    haystack
        .to_ascii_lowercase()
        .contains(&needle.to_ascii_lowercase())
}

/// Declarative command registry and case-insensitive lookup indexes.
pub struct CommandTable {
    /// Entries in deterministic scope and opcode order.
    commands: Vec<CommandInfo>,

    /// Declarations matching `commands` by index.
    definitions: Vec<CommandDefinition>,

    /// Script function lookup by canonical name or alias.
    script_names: HashMap<String, usize>,

    /// Console command lookup by canonical name or alias.
    console_names: HashMap<String, usize>,

    /// Parser keyword lookup by canonical name or alias.
    parser_names: HashMap<String, usize>,
}

impl CommandTable {
    /// Returns every table entry in deterministic order.
    #[must_use]
    pub fn commands(&self) -> &[CommandInfo] {
        &self.commands
    }

    /// Returns every declaration in deterministic order.
    #[must_use]
    pub fn definitions(&self) -> &[CommandDefinition] {
        &self.definitions
    }

    /// Returns the process-wide declarative command registry.
    #[must_use]
    pub fn global() -> &'static Self {
        static TABLE: OnceLock<CommandTable> = OnceLock::new();

        TABLE.get_or_init(build_table)
    }

    /// Finds a script function by case-insensitive canonical name or alias.
    #[must_use]
    pub fn find_script(&self, name: &str) -> Option<&CommandInfo> {
        find_named(&self.commands, &self.script_names, name)
    }

    /// Finds a console command by case-insensitive canonical name or alias.
    #[must_use]
    pub fn find_console(&self, name: &str) -> Option<&CommandInfo> {
        find_named(&self.commands, &self.console_names, name)
    }

    /// Finds a parser keyword by case-insensitive canonical name or alias.
    #[must_use]
    pub fn find_parser(&self, name: &str) -> Option<&CommandInfo> {
        find_named(&self.commands, &self.parser_names, name)
    }

    /// Finds a command using retail compiler precedence: script first, then console.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&CommandInfo> {
        self.find_script(name).or_else(|| self.find_console(name))
    }

    /// Finds one script declaration by case-insensitive canonical name or alias.
    pub(crate) fn script_definition(&self, name: &str) -> Option<&CommandDefinition> {
        find_definition(&self.definitions, &self.script_names, name)
    }

    /// Finds one console declaration by case-insensitive canonical name or alias.
    pub(crate) fn console_definition(&self, name: &str) -> Option<&CommandDefinition> {
        find_definition(&self.definitions, &self.console_names, name)
    }

    /// Finds one parser declaration by case-insensitive canonical name or alias.
    pub(crate) fn parser_definition(&self, name: &str) -> Option<&CommandDefinition> {
        find_definition(&self.definitions, &self.parser_names, name)
    }

    /// Iterates console commands in deterministic order.
    pub fn console_commands(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Console)
    }

    /// Iterates script functions in deterministic order.
    pub fn script_commands(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Script)
    }

    /// Iterates parser keywords in deterministic order.
    pub fn parser_keywords(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Parser)
    }
}

/// Looks up a lowercase name or alias in one precomputed index.
fn find_named<'a>(
    commands: &'a [CommandInfo],
    index: &HashMap<String, usize>,
    name: &str,
) -> Option<&'a CommandInfo> {
    find_position(index, name).and_then(|position| commands.get(position))
}

/// Looks up one declaration through its precomputed index.
fn find_definition<'a>(
    definitions: &'a [CommandDefinition],
    index: &HashMap<String, usize>,
    name: &str,
) -> Option<&'a CommandDefinition> {
    find_position(index, name).and_then(|position| definitions.get(position))
}

/// Returns the first sorted position registered under one case-insensitive key.
fn find_position(index: &HashMap<String, usize>, name: &str) -> Option<usize> {
    index.get(&name.to_ascii_lowercase()).copied()
}

/// Builds the deterministic registry from all code declarations.
fn build_table() -> CommandTable {
    let mut definitions = CommandDefinition::script_declarations();

    definitions.extend(CommandDefinition::console_declarations());
    definitions.extend(CommandDefinition::parser_declarations());
    definitions.sort_by_key(|definition| (scope_rank(definition.scope), definition.opcode));

    let mut commands = Vec::with_capacity(definitions.len());
    let mut script_names = HashMap::new();
    let mut console_names = HashMap::new();
    let mut parser_names = HashMap::new();

    for (position, definition) in definitions.iter().enumerate() {
        let command = CommandInfo::from_definition(definition);

        if validate_command(&command).is_err() {
            panic!("invalid command declaration for {}", command.name);
        }

        let names = match command.scope {
            CommandScope::Console => &mut console_names,
            CommandScope::Script => &mut script_names,
            CommandScope::Parser => &mut parser_names,
        };

        insert_command_names(names, position, &command);
        commands.push(command);
    }

    CommandTable {
        commands,
        definitions,
        script_names,
        console_names,
        parser_names,
    }
}

/// Returns the stable ordering rank for one command scope.
const fn scope_rank(scope: CommandScope) -> u8 {
    match scope {
        CommandScope::Console => 0,
        CommandScope::Script => 1,
        CommandScope::Parser => 2,
    }
}

/// Inserts canonical and alias keys for one declaration.
fn insert_command_names(
    names: &mut HashMap<String, usize>,
    position: usize,
    command: &CommandInfo,
) {
    insert_name(names, &command.name, position);

    if !command.alias.is_empty() {
        insert_name(names, &command.alias, position);
    }
}

/// Inserts one lowercase name into a lookup index unless already registered.
fn insert_name(index: &mut HashMap<String, usize>, name: &str, position: usize) {
    index.entry(name.to_ascii_lowercase()).or_insert(position);
}

/// Validates status, blocker and scope consistency for one declaration.
fn validate_command(command: &CommandInfo) -> Result<(), ()> {
    let valid = match command.status {
        CommandStatus::Parser => {
            command.scope == CommandScope::Parser
                && command.blocker.is_none()
                && command.owner.is_empty()
        }
        CommandStatus::Blocked => {
            command.scope != CommandScope::Parser
                && command.blocker.is_some()
                && command.owner.is_empty()
        }
        CommandStatus::Implemented => {
            command.scope != CommandScope::Parser
                && command.blocker.is_none()
                && command.owner.split(';').count() == 2
        }
        CommandStatus::Unused => {
            command.scope != CommandScope::Parser
                && command.blocker.is_none()
                && command.owner.is_empty()
        }
    };
    let documented = command.documentation.starts_with("https://");

    if valid && documented { Ok(()) } else { Err(()) }
}
