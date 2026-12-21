//! Plugin filenames used in load-order checks and diagnostics.

use std::fmt;

/// A plugin filename used for load-order checks and diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PluginName {
    /// Filename text as supplied by the caller or directory scan.
    name: String,
}

impl PluginName {
    /// Builds a plugin name from its filename text.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Returns the plugin filename.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for PluginName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.name)
    }
}
