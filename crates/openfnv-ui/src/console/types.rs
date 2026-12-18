//! Console argument types shared by parsing, completion, help and handlers.

/// One world axis accepted by position and angle commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// World X axis.
    X,

    /// World Y axis.
    Y,

    /// World Z axis.
    Z,
}

impl Axis {
    /// All axis variants in display order.
    pub const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// Returns every accepted axis label in display order.
    pub fn labels() -> Vec<String> {
        Self::ALL
            .into_iter()
            .map(|axis| axis.label().to_string())
            .collect()
    }

    /// Parses one axis token case-insensitively.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|axis| axis.label().eq_ignore_ascii_case(text))
    }

    /// Returns the canonical lowercase axis label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }

    /// Returns the component index in X, Y, Z order.
    pub const fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }
}

/// Supported session globals accepted by `set` statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalName {
    /// Session clock hour in fractional hours.
    GameHour,
}

impl GlobalName {
    /// Returns the literal separator between the global name and value.
    #[must_use]
    pub const fn separator() -> &'static str {
        "to"
    }

    /// All supported globals in completion order.
    pub const ALL: [Self; 1] = [Self::GameHour];

    /// Returns every accepted global name in completion order.
    pub fn labels() -> Vec<String> {
        Self::ALL
            .into_iter()
            .map(|global| global.label().to_string())
            .collect()
    }

    /// Parses a global editor ID case-insensitively.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|global| global.label().eq_ignore_ascii_case(text))
    }

    /// Returns the canonical editor ID used in console input.
    pub const fn label(self) -> &'static str {
        match self {
            Self::GameHour => "gamehour",
        }
    }
}

/// Supported actor values accepted by `getav` and `setav`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorValueName {
    /// Ground speed multiplier actor value.
    SpeedMult,
}

impl ActorValueName {
    /// All supported actor values in completion order.
    pub const ALL: [Self; 1] = [Self::SpeedMult];

    /// Returns every accepted actor-value label in completion order.
    pub fn labels() -> Vec<String> {
        Self::ALL
            .into_iter()
            .map(|actor_value| actor_value.label().to_string())
            .collect()
    }

    /// Parses an actor-value label case-insensitively.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|actor_value| actor_value.label().eq_ignore_ascii_case(text))
    }

    /// Returns the canonical lowercase actor-value label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::SpeedMult => "speedmult",
        }
    }
}

/// Returns the usage form of a `set` assignment statement.
pub fn set_syntax() -> String {
    format!(
        "set {} {} <value>",
        GlobalName::labels().join("|"),
        GlobalName::separator()
    )
}

/// One parsed argument value from a console command line.
#[derive(Debug, Clone, PartialEq)]
pub enum ArgumentValue {
    /// Free-form or identifier token preserving its original spelling.
    Text {
        /// Original argument text after quote and comma tokenization.
        text: String,
    },

    /// Finite numeric literal decoded from an integer or float slot.
    Number {
        /// Numeric argument parsed from the token.
        value: f64,
    },

    /// Validated axis selector derived from its type.
    Axis {
        /// World axis selected by the argument token.
        axis: Axis,
    },

    /// Validated actor-value selector derived from its type.
    ActorValue {
        /// Actor value selected by the argument token.
        actor_value: ActorValueName,
    },
}

impl ArgumentValue {
    /// Returns the text token when this argument holds text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text { text } => Some(text),
            Self::Number { .. } | Self::Axis { .. } | Self::ActorValue { .. } => None,
        }
    }

    /// Returns the numeric value when this argument holds a number.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number { value } => Some(*value),
            Self::Text { .. } | Self::Axis { .. } | Self::ActorValue { .. } => None,
        }
    }

    /// Returns the axis when this argument holds an axis selector.
    pub fn axis(&self) -> Option<Axis> {
        match self {
            Self::Axis { axis } => Some(*axis),
            Self::Text { .. } | Self::Number { .. } | Self::ActorValue { .. } => None,
        }
    }

    /// Returns the actor value when this argument holds an actor-value selector.
    pub fn actor_value(&self) -> Option<ActorValueName> {
        match self {
            Self::ActorValue { actor_value } => Some(*actor_value),
            Self::Text { .. } | Self::Number { .. } | Self::Axis { .. } => None,
        }
    }
}
