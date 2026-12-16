//! A set of plugins in load order with linked masters.

use std::path::Path;

use crate::error::{EsmError, Result};
use crate::plugin::Plugin;
use crate::plugin::load_order::LoadOrder;
use openfnv_core::{FormId, ResolvedFormId};

/// A set of plugins opened together in load order.
///
/// The set links each plugin's `MAST` list to the loaded files and assigns the
/// load-order index used for FormID resolution. The caller supplies the order;
/// the set does not discover or sort plugins.
pub struct PluginSet {
    /// Plugins in load order.
    plugins: Vec<Plugin>,

    /// Name-to-position map built from the plugin filenames.
    load_order: LoadOrder,
}

impl PluginSet {
    /// Opens plugins in load order.
    ///
    /// Every declared master must be present in the set. Names are matched
    /// case-insensitively, as the original file list does.
    pub fn open<I, P>(paths: I) -> Result<Self>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let plugins = paths
            .into_iter()
            .map(|path| Plugin::open(path))
            .collect::<Result<Vec<_>>>()?;
        let names = plugins
            .iter()
            .map(|plugin| plugin.name().to_string())
            .collect();
        let load_order = LoadOrder::new(names)?;

        for plugin in &plugins {
            for master in &plugin.header().masters {
                if load_order.index_of(master.name()).is_none() {
                    return Err(EsmError::MissingMaster {
                        name: master.name().to_string(),
                    });
                }
            }
        }

        Ok(Self {
            plugins,
            load_order,
        })
    }

    /// Slice order matches the paths the caller passed.
    #[must_use]
    pub fn plugins(&self) -> &[Plugin] {
        &self.plugins
    }

    /// Mapping used to resolve FormID plugin bytes to filenames.
    #[must_use]
    pub const fn load_order(&self) -> &LoadOrder {
        &self.load_order
    }

    /// Returns one plugin by filename.
    #[must_use]
    pub fn plugin(&self, name: &str) -> Option<&Plugin> {
        self.load_order
            .index_of(name)
            .and_then(|index| self.plugins.get(index))
    }

    /// Maps a file-local FormID from one plugin into the set's load order.
    pub fn resolve(&self, plugin: &str, form_id: FormId) -> Result<ResolvedFormId> {
        let plugin = self
            .plugin(plugin)
            .ok_or_else(|| EsmError::PluginNotInLoadOrder {
                name: plugin.to_string(),
            })?;

        plugin.resolve(&self.load_order, form_id)
    }
}
