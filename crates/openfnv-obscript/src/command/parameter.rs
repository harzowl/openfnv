//! Parameter descriptors for declarative command entries.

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

/// One positional parameter descriptor from a declared command entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandParameter {
    /// Parameter category used by the console argument decoder.
    pub kind: CommandParameterKind,

    /// Whether the parameter may be omitted.
    pub optional: bool,

    /// Human-readable parameter label from the command metadata.
    pub label: String,
}

/// One const-friendly fallback parameter descriptor from a declaration attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandParameterDescriptor {
    /// Parameter category used by the console argument decoder.
    pub kind: CommandParameterKind,

    /// Whether the parameter may be omitted.
    pub optional: bool,

    /// Human-readable parameter label from the declaration.
    pub label: &'static str,
}

/// One derived script-command argument descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandArgument {
    /// Automatically derived PascalCase argument name.
    pub name: &'static str,

    /// Argument category derived from the field's `#[arg(...)]` attribute.
    pub kind: CommandParameterKind,

    /// Whether the argument may be omitted.
    pub optional: bool,
}

impl CommandArgument {
    /// Builds an integer argument descriptor.
    #[must_use]
    pub const fn integer(name: &'static str, optional: bool) -> Self {
        Self {
            name,
            kind: CommandParameterKind::Integer,
            optional,
        }
    }

    /// Builds a reference argument descriptor.
    #[must_use]
    pub const fn reference(name: &'static str, optional: bool) -> Self {
        Self {
            name,
            kind: CommandParameterKind::Reference,
            optional,
        }
    }
}
