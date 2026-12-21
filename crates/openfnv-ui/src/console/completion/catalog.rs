//! Cached command metadata and completion specs for console input.

use std::sync::OnceLock;

use openfnv_obscript::{CommandInfo, CommandScope, CommandTable};

/// Metadata source for one completable console command.
#[derive(Clone, Copy)]
pub(super) enum CommandSource {
    /// Entry from the declarative console or script command registry.
    Table {
        /// Matching retail command metadata.
        command: &'static CommandInfo,
    },

    /// `set <global> to <value>` parser keyword syntax.
    Set,
}

/// Completion metadata for one console command.
pub(super) struct CommandSpec {
    /// Table entry or special syntax that owns the command's metadata.
    pub(super) source: CommandSource,

    /// Canonical name followed by retail aliases accepted on input.
    pub(super) names: Vec<String>,

    /// Popup description, falling back to a readable command name when blank.
    description: String,
}

impl CommandSpec {
    /// Returns the popup description for this command.
    pub(super) fn description(&self) -> &str {
        &self.description
    }

    /// Finds the cached command spec matching a canonical name or alias.
    pub(super) fn find(command: &str) -> Option<&'static Self> {
        catalog().iter().find(|spec| {
            spec.names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(command))
        })
    }
}

/// Cached command metadata extracted once from the declarative registry.
pub(super) fn catalog() -> &'static [CommandSpec] {
    static CATALOG: OnceLock<Vec<CommandSpec>> = OnceLock::new();

    CATALOG.get_or_init(build_catalog)
}

/// Builds completion specs from declarative registry entries.
fn build_catalog() -> Vec<CommandSpec> {
    let table = CommandTable::global();
    let mut specs = Vec::with_capacity(table.commands().len());

    if let Some(keyword) = table.find_parser("Set") {
        specs.push(CommandSpec {
            source: CommandSource::Set,
            names: vec![keyword.name.clone()],
            description: "Set a global or quest variable.".to_string(),
        });
    }

    for command in table.commands() {
        if command.scope == CommandScope::Parser {
            continue;
        }

        let mut names = vec![command.name.clone()];

        if !command.alias.is_empty() {
            names.push(command.alias.clone());
        }

        let description = if command.description.is_empty() {
            humanize_command_name(&command.name)
        } else {
            command.description.clone()
        };

        specs.push(CommandSpec {
            source: CommandSource::Table { command },
            names,
            description,
        });
    }

    specs
}

/// Builds a readable fallback sentence from a command name with no description.
fn humanize_command_name(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words = String::new();

    for (index, character) in chars.iter().copied().enumerate() {
        if character == '_' {
            words.push(' ');

            continue;
        }

        if index > 0 && character.is_uppercase() {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();

            if previous.is_lowercase()
                || previous.is_ascii_digit()
                || next.is_some_and(char::is_lowercase)
            {
                words.push(' ');
            }
        }

        words.push(character.to_ascii_lowercase());
    }

    let mut sentence = String::with_capacity(words.len() + 2);
    let mut chars = words.chars();

    if let Some(first) = chars.next() {
        sentence.extend(first.to_uppercase());
        sentence.extend(chars);
    }

    sentence.push('.');

    sentence
}
