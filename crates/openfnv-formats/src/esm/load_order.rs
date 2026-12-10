//! Ordered plugins and file-local to load-order FormID resolution.

use std::collections::HashMap;

use crate::FormId;

use super::error::{FormatError, Result};
use super::plugin::Plugin;
use super::signature::Signature;

/// The largest load order the high byte of a FormID can address.
const MAX_PLUGINS: usize = 255;

/// A FormID whose high byte is a load-order index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedFormId {
    form_id: FormId,
}

impl ResolvedFormId {
    /// Wraps a raw load-order-local value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            form_id: FormId::from_raw(raw),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.form_id.raw()
    }

    /// Returns the load-order index in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        self.form_id.plugin_index()
    }

    /// Returns the object ID in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.form_id.object_id()
    }
}

/// How to treat a record whose top byte is outside its master list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormIdPolicy {
    /// Reject the record.
    Strict,

    /// Treat an out-of-range top byte as the containing plugin's own space.
    ///
    /// This covers the shipped Gun Runners' Arsenal record; it is a hypothesis
    /// about the original engine until an oracle probe confirms it.
    OfficialContent,
}

/// The winning definition of one load-order FormID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Winner {
    /// Plugin that contains the winning record.
    pub plugin: String,

    /// Load-order position of that plugin.
    pub plugin_index: usize,

    /// Winning record signature.
    pub signature: Signature,

    /// Load-order FormID.
    pub form_id: u32,
}

/// Every record FormID mapped to its last definition in load order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WinnerMap {
    entries: HashMap<u32, Winner>,
}

impl WinnerMap {
    /// Returns the winning definition for a load-order FormID.
    #[must_use]
    pub fn get(&self, form_id: u32) -> Option<&Winner> {
        self.entries.get(&form_id)
    }

    /// Returns the number of distinct FormIDs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the map is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// An ordered set of plugins with validated masters.
#[derive(Debug)]
pub struct LoadOrder {
    plugins: Vec<Plugin>,
    positions: HashMap<String, usize>,
}

impl LoadOrder {
    /// Validates and takes ownership of an ordered plugin list.
    ///
    /// Masters must be present and earlier than the plugins that depend on
    /// them. Names are compared case-insensitively, as the original engine
    /// does. The plugin filenames are the caller's responsibility; this crate
    /// does not scan directories.
    pub fn new(plugins: Vec<Plugin>) -> Result<Self> {
        if plugins.len() > MAX_PLUGINS {
            return Err(FormatError::TooManyPlugins {
                count: plugins.len(),
                limit: MAX_PLUGINS,
            });
        }

        let positions = positions(&plugins)?;
        validate_masters(&plugins, &positions)?;

        Ok(Self { plugins, positions })
    }

    /// Returns the plugins in load order.
    #[must_use]
    pub fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    /// Converts a plugin-local FormID into a load-order-local one.
    ///
    /// The high byte of a stored FormID indexes the plugin's own `MAST` list.
    /// The entry after the masters is the plugin itself. Nothing rewrites IDs
    /// during parsing, so this is the only place the mapping happens.
    pub fn resolve(&self, plugin: &Plugin, form_id: FormId) -> Result<ResolvedFormId> {
        let plugin_position = self
            .positions
            .get(&normalize(plugin.name()))
            .copied()
            .ok_or_else(|| FormatError::PluginNotInLoadOrder {
                name: plugin.name().to_owned(),
            })?;

        let owner = usize::from(form_id.plugin_index());
        let owner_position = if owner < plugin.header().masters.len() {
            self.master_position(plugin, owner)?
        } else if owner == plugin.header().masters.len() {
            plugin_position
        } else {
            return Err(FormatError::UnresolvableFormId {
                form_id,
                plugin: plugin.name().to_owned(),
            });
        };

        let plugin_index =
            u8::try_from(owner_position).map_err(|_| FormatError::UnresolvableFormId {
                form_id,
                plugin: plugin.name().to_owned(),
            })?;
        let resolved = FormId::from_parts(plugin_index, form_id.object_id());

        Ok(ResolvedFormId::from_raw(resolved.raw()))
    }

    /// Builds the winning definition for every record FormID with strict IDs.
    pub fn winners(&self) -> Result<WinnerMap> {
        self.winners_with(FormIdPolicy::Strict)
    }

    /// Builds the winning definition for every record FormID under a policy.
    pub fn winners_with(&self, policy: FormIdPolicy) -> Result<WinnerMap> {
        let mut winners = WinnerMap::default();

        for (plugin_index, plugin) in self.plugins.iter().enumerate() {
            for info in plugin.records() {
                let form_id = match self.resolve(plugin, info.form_id) {
                    Ok(resolved) => resolved.raw(),
                    Err(FormatError::UnresolvableFormId { .. })
                        if policy == FormIdPolicy::OfficialContent =>
                    {
                        let index = u8::try_from(plugin_index).map_err(|_| {
                            FormatError::UnresolvableFormId {
                                form_id: info.form_id,
                                plugin: plugin.name().to_owned(),
                            }
                        })?;
                        FormId::from_parts(index, info.form_id.object_id()).raw()
                    }
                    Err(error) => return Err(error),
                };
                winners.entries.insert(
                    form_id,
                    Winner {
                        plugin: plugin.name().to_owned(),
                        plugin_index,
                        signature: info.signature,
                        form_id,
                    },
                );
            }
        }

        Ok(winners)
    }

    /// Finds the load-order position of one of a plugin's masters.
    fn master_position(&self, plugin: &Plugin, master_index: usize) -> Result<usize> {
        let master = &plugin.header().masters[master_index];
        require_master(master.as_str(), &self.positions)
    }
}

/// Builds the case-insensitive name-to-position map.
fn positions(plugins: &[Plugin]) -> Result<HashMap<String, usize>> {
    let mut positions = HashMap::with_capacity(plugins.len());

    for (index, plugin) in plugins.iter().enumerate() {
        if positions.insert(normalize(plugin.name()), index).is_some() {
            return Err(FormatError::DuplicatePlugin {
                name: plugin.name().to_owned(),
            });
        }
    }

    Ok(positions)
}

/// Checks every master is present and earlier than its dependent.
fn validate_masters(plugins: &[Plugin], positions: &HashMap<String, usize>) -> Result<()> {
    for (index, plugin) in plugins.iter().enumerate() {
        validate_plugin(index, plugin, positions)?;
    }

    Ok(())
}

/// Checks one plugin's master list.
fn validate_plugin(
    index: usize,
    plugin: &Plugin,
    positions: &HashMap<String, usize>,
) -> Result<()> {
    for master in &plugin.header().masters {
        let name = master.as_str();

        if require_master(name, positions)? >= index {
            return Err(FormatError::MasterAfterDependent {
                name: name.to_owned(),
            });
        }
    }

    Ok(())
}

/// Finds a master's load-order position or reports it missing.
fn require_master(name: &str, positions: &HashMap<String, usize>) -> Result<usize> {
    positions
        .get(&normalize(name))
        .copied()
        .ok_or_else(|| FormatError::MissingMaster {
            name: name.to_owned(),
        })
}

/// Folds a filename for case-insensitive comparison.
fn normalize(name: &str) -> String {
    name.to_ascii_lowercase()
}
