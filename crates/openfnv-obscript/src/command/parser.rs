//! Declarative parser-keyword declarations.

use super::definition::CommandDefinition;
use crate::vm::command::CommandMetadata;

/// Metadata decoded by one parser keyword declaration.
pub trait ParserCommand: CommandMetadata + Sized {
    /// Retail parser opcode.
    const OPCODE: u16;
}

/// One parser keyword declaration collected from its definition.
pub struct ParserCommandRegistration {
    /// Declarative command metadata.
    pub(crate) definition: CommandDefinition,
}

impl ParserCommandRegistration {
    /// Builds a non-runnable declaration for one derived parser keyword.
    pub const fn unimplemented<T: ParserCommand>() -> Self {
        Self {
            definition: CommandDefinition::from_metadata::<T>(
                super::table::CommandScope::Parser,
                T::OPCODE,
                true,
            ),
        }
    }
}

inventory::collect!(ParserCommandRegistration);

impl CommandDefinition {
    /// Returns every declared parser-keyword definition.
    pub(crate) fn parser_declarations() -> Vec<Self> {
        inventory::iter::<ParserCommandRegistration>
            .into_iter()
            .map(|registration| registration.definition)
            .collect()
    }
}
