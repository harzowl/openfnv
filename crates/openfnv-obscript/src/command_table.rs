//! Retail console and ObScript command metadata extracted from the retail tables.
//!
//! The table records observable command metadata only: scope, opcode, canonical
//! name, short alias, description and parameter descriptors. Expected behavior
//! for each entry is indexed with public documentation links in issue #405.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Embedded tab-separated metadata for every command table entry.
const TABLE_TEXT: &str = include_str!("../data/commands.tsv");

/// Which retail table owns one command entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandScope {
    /// Console-only command table entry.
    Console,

    /// Gameplay and script function table entry.
    Script,

    /// Compiler parser keyword table entry.
    Parser,
}

/// Coarse parameter category derived from a retail parameter type ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandParameterKind {
    /// Free-form string argument.
    String,

    /// Integer argument.
    Integer,

    /// Floating-point argument.
    Float,

    /// Reference or form identifier argument.
    Reference,

    /// Actor-value identifier argument.
    ActorValue,

    /// Single X, Y or Z axis selector.
    Axis,

    /// Weather identifier argument.
    Weather,

    /// Unclassified retail parameter type retained by raw ID.
    Other {
        /// Raw retail parameter type identifier.
        type_id: u16,
    },
}

impl CommandParameterKind {
    /// Maps a retail parameter type ID to its parser category.
    #[must_use]
    pub const fn from_type_id(type_id: u16) -> Self {
        match type_id {
            0 => Self::String,
            1 => Self::Integer,
            2 => Self::Float,
            4 => Self::Reference,
            5 => Self::ActorValue,
            8 => Self::Axis,
            33 => Self::Weather,
            type_id => Self::Other { type_id },
        }
    }
}

/// One positional parameter descriptor from a retail command entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandParameter {
    /// Parameter category used by the console argument decoder.
    pub kind: CommandParameterKind,

    /// Whether the parameter may be omitted.
    pub optional: bool,

    /// Human-readable parameter label from the command metadata.
    pub label: String,
}

/// One command definition from the retail console or script tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandInfo {
    /// Table that owns this entry.
    pub scope: CommandScope,

    /// Command opcode in the retail opcode space.
    pub opcode: u16,

    /// Canonical command name.
    pub name: String,

    /// Retail short alias, or an empty string when the command has none.
    pub alias: String,

    /// Retail help description, possibly empty.
    pub description: String,

    /// Whether script execution requires a reference prefix.
    pub requires_reference: bool,

    /// Positional parameters in argument order.
    pub parameters: Vec<CommandParameter>,
}

impl CommandInfo {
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

/// Parsed command table and case-insensitive lookup indexes.
pub struct CommandTable {
    /// Entries in source table order.
    commands: Vec<CommandInfo>,

    /// Script function lookup by canonical name or alias.
    script_names: HashMap<String, usize>,

    /// Console command lookup by canonical name or alias.
    console_names: HashMap<String, usize>,

    /// Parser keyword lookup by canonical name or alias.
    parser_names: HashMap<String, usize>,
}

impl CommandTable {
    /// Returns every table entry in source order.
    #[must_use]
    pub fn commands(&self) -> &[CommandInfo] {
        &self.commands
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

    /// Iterates console commands in source table order.
    pub fn console_commands(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Console)
    }

    /// Iterates script functions in source table order.
    pub fn script_commands(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Script)
    }

    /// Iterates parser keywords in source table order.
    pub fn parser_keywords(&self) -> impl Iterator<Item = &CommandInfo> {
        self.commands
            .iter()
            .filter(|command| command.scope == CommandScope::Parser)
    }
}

/// Returns the process-wide parsed retail command table.
#[must_use]
pub fn command_table() -> &'static CommandTable {
    static TABLE: OnceLock<CommandTable> = OnceLock::new();

    TABLE.get_or_init(parse_table)
}

/// Looks up a lowercase name or alias in one precomputed index.
fn find_named<'a>(
    commands: &'a [CommandInfo],
    index: &HashMap<String, usize>,
    name: &str,
) -> Option<&'a CommandInfo> {
    let key = name.to_ascii_lowercase();

    index.get(&key).and_then(|position| commands.get(*position))
}

/// Parses the embedded metadata table into lookup indexes.
fn parse_table() -> CommandTable {
    let mut table = CommandTable {
        commands: Vec::new(),
        script_names: HashMap::new(),
        console_names: HashMap::new(),
        parser_names: HashMap::new(),
    };

    for line in TABLE_TEXT.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Ok(command) = parse_command(line) {
            let position = table.commands.len();
            index_command(&mut table, position, &command);
            table.commands.push(command);
        }
    }

    table
}

/// Inserts canonical and alias keys for one parsed command.
fn index_command(table: &mut CommandTable, position: usize, command: &CommandInfo) {
    let names = match command.scope {
        CommandScope::Console => &mut table.console_names,
        CommandScope::Script => &mut table.script_names,
        CommandScope::Parser => &mut table.parser_names,
    };

    insert_name(names, &command.name, position);

    if !command.alias.is_empty() {
        insert_name(names, &command.alias, position);
    }
}

/// Inserts one lowercase name into a lookup index unless already registered.
fn insert_name(index: &mut HashMap<String, usize>, name: &str, position: usize) {
    index.entry(name.to_ascii_lowercase()).or_insert(position);
}

/// Parses one tab-separated command row.
fn parse_command(line: &str) -> Result<CommandInfo, ()> {
    let fields: Vec<&str> = line.split('\t').collect();

    if fields.len() < 6 {
        return Err(());
    }

    let scope = parse_scope(fields[0])?;
    let opcode = fields[1].parse().map_err(|_| ())?;
    let name = unescape(fields[2]);
    let alias = unescape(fields[3]);
    let description = unescape(fields[4]);
    let requires_reference = fields[5] == "1";
    let parameters = parse_parameters(&fields[6..])?;

    Ok(CommandInfo {
        scope,
        opcode,
        name,
        alias,
        description,
        requires_reference,
        parameters,
    })
}

/// Parses a table scope letter.
fn parse_scope(value: &str) -> Result<CommandScope, ()> {
    match value {
        "C" => Ok(CommandScope::Console),
        "S" => Ok(CommandScope::Script),
        "K" => Ok(CommandScope::Parser),
        _ => Err(()),
    }
}

/// Parses variable trailing parameter triples into descriptors.
fn parse_parameters(fields: &[&str]) -> Result<Vec<CommandParameter>, ()> {
    if !fields.len().is_multiple_of(3) {
        return Err(());
    }

    let mut parameters = Vec::with_capacity(fields.len() / 3);

    for chunk in fields.as_chunks::<3>().0 {
        let type_id = chunk[0].parse().map_err(|_| ())?;
        let optional = chunk[1] == "1";
        let label = unescape(chunk[2]);

        parameters.push(CommandParameter {
            kind: CommandParameterKind::from_type_id(type_id),
            optional,
            label,
        });
    }

    Ok(parameters)
}

/// Unescapes a metadata field containing tabs and newlines.
fn unescape(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut chars = value.chars();

    while let Some(character) = chars.next() {
        if character != '\\' {
            result.push(character);

            continue;
        }

        match chars.next() {
            Some('n') => result.push('\n'),
            Some('r') => result.push('\r'),
            Some('t') => result.push('\t'),
            Some('\\') => result.push('\\'),
            Some(other) => {
                result.push('\\');
                result.push(other);
            }
            None => result.push('\\'),
        }
    }

    result
}
